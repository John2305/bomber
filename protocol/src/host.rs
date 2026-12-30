use super::*;
use serde_json::json;
use std::{
    collections::VecDeque,
    io::{self, BufRead, BufReader, Read, Write},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, Sender, SyncSender},
    thread,
    time::{Duration, Instant},
};

#[cfg(windows)]
struct Group(isize);
#[cfg(windows)]
impl Group {
    fn attach(child: &Child) -> io::Result<Self> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::JobObjects::*;
        // The group owns only the job handle. The child handle remains borrowed.
        unsafe {
            let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if h.is_null() {
                return Err(io::Error::last_os_error());
            }
            let group = Self(h as isize);
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if SetInformationJobObject(
                h,
                JobObjectExtendedLimitInformation,
                (&info as *const _ as *const u8).cast(),
                std::mem::size_of_val(&info) as u32,
            ) == 0
                || AssignProcessToJobObject(h, child.as_raw_handle()) == 0
            {
                return Err(io::Error::last_os_error());
            }
            Ok(group)
        }
    }
}
#[cfg(windows)]
impl Drop for Group {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.0 as _);
        }
    }
}

struct Pipe {
    child: Child,
    #[cfg(windows)]
    _group: Group,
    write: Sender<String>,
    read: Receiver<(Instant, Option<FromBot>)>,
}
/// Longest accepted line and the number of unread lines kept per process.
const LINE: u64 = 1 << 20;
const BACKLOG: usize = 256;

/// Forward every line as soon as it arrives. Blank lines are skipped and
/// unreadable ones are passed on as nothing. A full backlog pauses the peer.
fn listen(output: impl Read, sender: SyncSender<(Instant, Option<FromBot>)>) {
    let mut output = BufReader::new(output);
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        match output.by_ref().take(LINE).read_until(b'\n', &mut bytes) {
            Ok(n) if n > 0 => (),
            _ => return,
        }
        if bytes.trim_ascii().is_empty() {
            continue;
        }
        let message = serde_json::from_slice(&bytes).ok();
        if sender.send((Instant::now(), message)).is_err() {
            return;
        }
    }
}
impl Drop for Pipe {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Pipe {
    fn spawn(b: &Bot, seat: usize, log: &Path) -> io::Result<Self> {
        std::fs::create_dir_all(log)?;
        let stderr = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log.join(format!("seat-{seat}.log")))?;
        let local = b.folder.join(&b.command[0]);
        let mut cmd = Command::new(if local.exists() {
            local
        } else {
            b.command[0].clone().into()
        });
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            use windows_sys::Win32::System::Threading::{
                BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW,
            };
            cmd.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
        }
        let mut child = cmd
            .current_dir(&b.folder)
            .args(&b.command[1..])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(stderr)
            .spawn()?;
        #[cfg(windows)]
        let group = match Group::attach(&child) {
            Ok(g) => g,
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e);
            }
        };
        let mut input = child.stdin.take().unwrap();
        let output = child.stdout.take().unwrap();
        let (tx, requests) = mpsc::channel::<String>();
        let (responses, rx) = mpsc::sync_channel(BACKLOG);
        // A blocked pipe must never block a display frame.
        thread::spawn(move || {
            while let Ok(line) = requests.recv() {
                if writeln!(input, "{line}")
                    .and_then(|_| input.flush())
                    .is_err()
                {
                    break;
                }
            }
        });
        thread::spawn(move || listen(output, responses));
        Ok(Self {
            child,
            #[cfg(windows)]
            _group: group,
            write: tx,
            read: rx,
        })
    }
    fn send(&self, line: String) -> bool {
        self.write.send(line).is_ok()
    }
}

#[derive(Clone, Copy)]
pub enum Mode {
    /// Somebody is playing. The round never waits for an answer.
    Live,
    /// Bots on display. The round waits, the display does not.
    Watch,
    /// No display. Wait for each response even after its acceptance deadline.
    Offline,
    /// No display and the limit of live play.
    Strict,
}
impl Mode {
    fn blocks(self) -> bool {
        matches!(self, Self::Offline | Self::Strict)
    }
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Stats {
    pub late: u32,
    pub invalid: u32,
    pub crashes: u32,
}
enum Wait {
    Hello(Instant),
    Move {
        tick: u32,
        expires: Option<Instant>,
        ignored: bool,
    },
}
pub struct Seat {
    bot: Option<Bot>,
    pipe: Option<Pipe>,
    waiting: Option<Wait>,
    // Decisions whose answer was replaced by something unreadable. The real
    // answer may still follow and must not count as another error.
    skipped: Vec<u32>,
    outbox: VecDeque<Pending>,
    last: Action,
    events: Vec<Event>,
    pub stats: Stats,
    pub note: String,
    failed: bool,
}
impl Seat {
    fn new(bot: Option<Bot>) -> Self {
        Self {
            bot,
            pipe: None,
            waiting: None,
            skipped: vec![],
            outbox: VecDeque::new(),
            last: Action::default(),
            events: vec![],
            stats: Stats::default(),
            note: String::new(),
            failed: false,
        }
    }
    pub fn human(&self) -> bool {
        self.bot.is_none()
    }
    fn fail(&mut self) {
        if !self.failed {
            self.stats.crashes += 1
        }
        self.failed = true;
        self.pipe = None;
        self.waiting = None;
        self.skipped.clear();
    }
    fn starting(&self) -> bool {
        matches!(self.waiting, Some(Wait::Hello(_)))
    }
    fn thinking(&self) -> bool {
        matches!(self.waiting, Some(Wait::Move { ignored: false, .. }))
    }
    fn send(&mut self, line: String) {
        if let Some(p) = &self.pipe {
            if !p.send(line) {
                self.fail()
            }
        }
    }
    fn open(&mut self, r: &Rules, seat: usize, log: &Path) {
        self.failed = false;
        self.last = Action::default();
        self.events.clear();
        self.outbox.clear();
        self.note.clear();
        // The process outlives the round. An answer still on its way belongs to
        // the previous round and is dropped on arrival.
        if let Some(Wait::Move {
            expires, ignored, ..
        }) = &mut self.waiting
        {
            (*expires, *ignored) = (None, true)
        }
        if self.pipe.is_some() {
            return;
        }
        let Some(b) = &self.bot else { return };
        match Pipe::spawn(b, seat, log) {
            Err(e) => {
                report(&format!("Starting {} failed: {e}", b.name));
                self.fail()
            }
            Ok(pipe) => {
                self.pipe = Some(pipe);
                self.waiting = Some(Wait::Hello(
                    Instant::now() + Duration::from_millis(r.ready_ms),
                ));
                let mut public = r.clone();
                public.boxes = r.opening_boxes();
                if !r.eggs {
                    public.egg_timing = None;
                }
                self.send(json!({"type":"hello","protocol":1,"game":"bomber","seat":seat,"rules":public,
                    "timing":{"tick_rate":r.tick_rate,"decide_every":r.decide_every,"act_delay":r.act_delay,"reply_ms":r.reply_ms}}).to_string());
            }
        }
    }
    /// Take in what has arrived. Blocking calls return once nothing is due.
    fn poll(&mut self, r: &Rules, now: u32, block: bool) {
        // One call never handles more than a full backlog.
        for _ in 0..=BACKLOG {
            if !self.receive(r, now, block) {
                return;
            }
        }
    }
    /// Handle one line or one missed deadline. True if there may be more.
    fn receive(&mut self, r: &Rules, now: u32, block: bool) -> bool {
        let Some(p) = &mut self.pipe else {
            return false;
        };
        if !matches!(p.child.try_wait(), Ok(None)) {
            self.fail();
            return false;
        }
        // Without a question every line stays queued, so that the outcome never
        // depends on when a superfluous line happens to arrive.
        let Some(wait) = self.waiting.as_ref() else {
            return false;
        };
        let deadline = match *wait {
            Wait::Hello(t) => Some(t),
            Wait::Move { expires, .. } => expires,
        };
        let reply = if block && let Some(t) = deadline {
            p.read
                .recv_timeout(t.saturating_duration_since(Instant::now()))
        } else {
            p.read.try_recv().map_err(|e| match e {
                mpsc::TryRecvError::Empty => mpsc::RecvTimeoutError::Timeout,
                _ => mpsc::RecvTimeoutError::Disconnected,
            })
        };
        if matches!(reply, Err(mpsc::RecvTimeoutError::Disconnected)) {
            self.fail();
            return false;
        }
        let late =
            deadline.is_some_and(|t| reply.as_ref().map_or_else(|_| Instant::now(), |v| v.0) > t);
        let message = reply.ok().map(|v| v.1);
        match *wait {
            Wait::Hello(_) => {
                if late {
                    self.fail();
                    return false;
                }
                // Some runtimes print a banner first. Anything else is skipped.
                if matches!(message, Some(Some(FromBot::Ready { .. }))) {
                    self.waiting = None;
                    return false;
                }
                message.is_some()
            }
            Wait::Move { tick, ignored, .. } => {
                if let Some(Some(FromBot::Act(a))) = &message
                    && a.tick != tick
                {
                    if let Some(i) = self.skipped.iter().position(|&t| t == a.tick) {
                        self.skipped.swap_remove(i);
                        return true;
                    }
                    if a.tick < tick {
                        return true;
                    }
                }
                let due = tick + r.act_delay;
                let missed = !ignored && (late || now > due || (now == due && message.is_none()));
                if missed {
                    self.stats.late += 1
                }
                let Some(message) = message else {
                    if missed {
                        self.waiting = Some(Wait::Move {
                            tick,
                            expires: None,
                            ignored: true,
                        })
                    }
                    return false;
                };
                self.waiting = None;
                let action = match message {
                    Some(FromBot::Act(a)) if a.tick == tick => {
                        if ignored || missed {
                            return false;
                        }
                        self.note = a.note.chars().take(r.note_limit).collect();
                        Action {
                            dir: a.dir,
                            alt: a.alt,
                            bomb: a.bomb,
                            forfeit: false,
                        }
                    }
                    _ => {
                        self.skipped.push(tick);
                        if ignored || missed {
                            return false;
                        }
                        self.stats.invalid += 1;
                        Action::default()
                    }
                };
                self.outbox.push_back(Pending { tick: due, action });
                false
            }
        }
    }
    fn request(&mut self, w: &World, seat: usize, mode: Mode) {
        if self.human() || self.failed || self.waiting.is_some() {
            return;
        }
        let r = &w.rules;
        let state = State::read(
            w,
            seat,
            self.outbox.iter().cloned().collect(),
            std::mem::take(&mut self.events),
        );
        #[derive(Serialize)]
        struct Request<'a> {
            r#type: &'a str,
            #[serde(flatten)]
            state: State,
        }
        let line = serde_json::to_string(&Request {
            r#type: "state",
            state,
        })
        .unwrap();
        let expires = match mode {
            Mode::Live => None,
            Mode::Watch | Mode::Offline => {
                Some(Instant::now() + Duration::from_millis(r.offline_ms))
            }
            Mode::Strict => Some(Instant::now() + Duration::from_millis(r.reply_ms)),
        };
        self.waiting = Some(Wait::Move {
            tick: w.tick,
            expires,
            ignored: false,
        });
        self.send(line);
    }
    fn input(&mut self, tick: u32, human: Action) -> Action {
        if self.human() {
            return human;
        }
        if self.failed {
            return Action {
                forfeit: true,
                ..Action::default()
            };
        }
        self.last.bomb = false;
        if self.outbox.front().is_some_and(|v| v.tick == tick) {
            self.last = self.outbox.pop_front().unwrap().action
        }
        self.last
    }
}

pub struct Match {
    pub seats: Vec<Seat>,
    pub score: Vec<u32>,
    pub round: u32,
    pub mode: Mode,
    announced: Option<Rules>,
    asked: Option<u32>,
    log: std::path::PathBuf,
}
impl Match {
    pub fn new(bots: Vec<Option<Bot>>, mode: Mode, log: std::path::PathBuf) -> Self {
        Self {
            score: vec![0; bots.len()],
            seats: bots.into_iter().map(Seat::new).collect(),
            round: 0,
            mode,
            announced: None,
            asked: None,
            log,
        }
    }
    pub fn begin(&mut self, r: &Rules) {
        self.round += 1;
        self.asked = None;
        // A protocol 1 process learns the public board only in hello. Keep
        // the match and its scores, but never send a new board to a stale bot.
        if self.announced.as_ref() != Some(r) {
            for s in &mut self.seats {
                s.pipe = None;
                s.waiting = None;
                s.skipped.clear();
            }
            self.announced = Some(r.clone());
        }
        for (i, s) in self.seats.iter_mut().enumerate() {
            s.open(r, i, &self.log);
            s.send(
                json!({"type":"round","round":self.round,"seat":i,"score":self.score}).to_string(),
            );
        }
    }
    /// Exchange messages for the coming tick. True once the tick may run. A
    /// round starts when every bot is ready. This never blocks on a display.
    pub fn ready(&mut self, w: &World) -> bool {
        let r = &w.rules;
        let block = self.mode.blocks();
        for s in &mut self.seats {
            s.poll(r, w.tick, block)
        }
        if self.seats.iter().any(Seat::starting) {
            return false;
        }
        if w.tick.is_multiple_of(r.decide_every) && self.asked != Some(w.tick) {
            self.asked = Some(w.tick);
            for (i, s) in self.seats.iter_mut().enumerate() {
                s.request(w, i, self.mode)
            }
            if block {
                for s in &mut self.seats {
                    s.poll(r, w.tick, true)
                }
            }
        }
        // A late decision has already missed its slot, but the peer still owes
        // a reply. Simulating ticks now would skip observations, potentially
        // for entire rounds on a busy host. Keep polling until it answers or
        // exits. A live game must continue to accept local input immediately.
        match self.mode {
            Mode::Live => true,
            Mode::Watch => !self.seats.iter().any(Seat::thinking),
            Mode::Offline | Mode::Strict => self.seats.iter().all(|s| s.waiting.is_none()),
        }
    }
    pub fn step(&mut self, w: &mut World, human: &[Action]) -> Vec<Action> {
        while !self.ready(w) {
            thread::sleep(Duration::from_millis(1))
        }
        let actions: Vec<_> = self
            .seats
            .iter_mut()
            .enumerate()
            .map(|(i, s)| s.input(w.tick, human.get(i).copied().unwrap_or_default()))
            .collect();
        w.step(&actions);
        for s in &mut self.seats {
            if !s.human() {
                s.events.extend_from_slice(&w.events)
            }
        }
        actions
    }
    pub fn end_round(&mut self, w: &World) -> bool {
        let result = w.result.as_ref().unwrap();
        if let Some(i) = result.winner {
            self.score[i] += 1
        }
        let lost: Vec<_> = self
            .seats
            .iter()
            .map(|s| s.stats.crashes >= w.rules.crash_limit)
            .collect();
        let done = w.rules.duel
            || lost.iter().any(|v| *v)
            || self.score.iter().any(|&v| v >= w.rules.wins);
        for s in &mut self.seats {
            s.send(json!({"type":"round_end","winner":result.winner,"reason":result.reason,"score":self.score}).to_string());
        }
        done
    }
    pub fn winner(&self, r: &Rules) -> Option<usize> {
        let mut valid =
            (0..self.seats.len()).filter(|&i| self.seats[i].stats.crashes < r.crash_limit);
        if let Some(i) = valid.next()
            && valid.next().is_none()
        {
            return Some(i);
        }
        self.score.iter().position(|&v| v >= r.wins)
    }
    pub fn close(&mut self, r: &Rules) {
        let winner = self.winner(r);
        for s in &mut self.seats {
            s.send(json!({"type":"match_end","score":self.score,"winner":winner}).to_string());
        }
        let until = Instant::now() + Duration::from_millis(r.reply_ms);
        for s in &mut self.seats {
            if let Some(p) = &mut s.pipe {
                while Instant::now() < until && matches!(p.child.try_wait(), Ok(None)) {
                    thread::sleep(Duration::from_millis(1))
                }
            }
            s.pipe = None;
        }
    }
}

#[cfg(test)]
mod tests;
