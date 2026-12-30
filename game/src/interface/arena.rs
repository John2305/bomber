//! Tournament desk and a small live table beside the field.
use super::*;
use crate::session::league::{Season, Stage};

fn bot<'a>(s: &'a Session, name: &'a str) -> &'a str {
    if name == "Basic" {
        &s.language["basic"]
    } else {
        name
    }
}
fn entry(s: &Session, season: &Season, n: usize) -> String {
    format!("{}  {}", n + 1, bot(s, &season.album.entrants[n]))
}
fn best(s: &Session, target: u32) -> String {
    s.language["cup_best"]
        .replacen("{}", &(2 * target - 1).to_string(), 1)
        .replacen("{}", &target.to_string(), 1)
}
fn length(s: &Session, season: &Season) -> String {
    if let Some(m) = season.album.duel_minutes {
        format!("{}  {m} {}", s.language["duel"], s.language["minutes"])
    } else {
        best(s, season.album.target)
    }
}

fn tie_rule(duel: bool, knockout: bool) -> &'static str {
    match (duel, knockout) {
        (true, true) => "cup_seed",
        (true, false) => "cup_points",
        (false, true) => "cup_byes",
        (false, false) => "cup_tiebreak",
    }
}
fn format_name(s: &Session, knockout: bool) -> &str {
    &s.language[if knockout { "cup_knock" } else { "cup_robin" }]
}

#[allow(clippy::too_many_arguments)]
fn line(d: &mut Draw, h: Sheet, title: &str, x: f32, y: f32, width: f32, em: f32, ink: Ink) {
    d.text(
        h,
        title,
        x,
        y,
        d.letters.fit(title, em, width),
        ink,
        Side::Middle,
    );
}

#[allow(clippy::too_many_arguments)]
fn choice(d: &mut Draw, h: Sheet, label: &str, text: &str, x: f32, y: f32, w: f32, on: bool) {
    let ink = if on { DARK } else { IVORY };
    if on {
        d.board(h, Board::Bar, x - w / 2., y - 8.5, w, 17.);
        d.sign(h, Sign::Arrow(false), x - w * 0.086, y - 3.5, 1.);
        d.sign(h, Sign::Arrow(true), x + w / 2. - 11., y - 3.5, 1.);
    }
    d.text(
        h,
        label,
        x - w / 2. + 8.,
        y,
        d.letters.fit(label, 8.8, w * 0.35),
        ink,
        Side::Left,
    );
    let word = d.letters.shorten(text, 18.);
    line(
        d,
        h,
        &word,
        x + w * 0.198,
        y,
        w * 0.53 - 19.,
        9.,
        if on { DARK } else { GOLD },
    );
}

pub(super) fn menu(d: &mut Draw, h: Sheet, s: &Session) {
    let l = &s.league;
    let t = &s.language;
    let at = l.cursor;
    let key = match l.stage {
        Stage::Setup => "cup",
        Stage::Maps => "cup_pick",
        Stage::Archive => "cup_archive",
        Stage::Table => {
            let season = l.season.as_ref().unwrap();
            if season.bracket.next().is_none() {
                "cup_final"
            } else if season.archive {
                "cup_show"
            } else {
                "cup_table"
            }
        }
    };
    d.board(h, Board::Gauge, -224., -117., 448., 235.);
    d.board(h, Board::Wood, -86., -135., 172., 29.);
    line(d, h, &t[key], 0., -120., 154., 13.5, CREAM);
    let hint = s.pad_hint("cup_hint", "pad_hint");
    if s.error.is_none() {
        let w = (d.letters.width(hint) * 7.6 + 24.).min(437.);
        d.board(h, Board::Note, -w / 2., 122., w, 18.);
        line(d, h, hint, 0., 131., w - 14., 7.6, IVORY);
    }
    match l.stage {
        Stage::Setup => {
            let f = &l.draft;
            d.board(h, Board::Note, -212., -99., 206., 20.);
            line(
                d,
                h,
                &t[if f.duel {
                    tie_rule(true, f.knockout)
                } else {
                    "cup_guide"
                }],
                -109.,
                -89.,
                192.,
                8.,
                CREAM,
            );
            for (i, (label, val)) in [
                ("cup_count", f.count.to_string()),
                ("cup_format", format_name(s, f.knockout).to_owned()),
                ("mode", t[if f.duel { "duel" } else { "classic" }].clone()),
                if f.duel {
                    ("time", format!("{} {}", f.minutes, t["minutes"]))
                } else {
                    ("cup_wins", best(s, f.target))
                },
                (
                    "cup_maps",
                    format!("{} / {}", f.selected.len(), s.maps.len()),
                ),
            ]
            .into_iter()
            .enumerate()
            {
                choice(
                    d,
                    h,
                    &t[label],
                    &val,
                    -109.,
                    -66. + 20. * i as f32,
                    204.,
                    at == i + 1,
                )
            }
            d.row(h, &t["cup_start"], None, -109., 38., 197., at == 0);
            d.row(
                h,
                &t["cup_archive"],
                None,
                -109.,
                62.,
                197.,
                at == 6 + f.count,
            );
            d.row(h, &t["back"], None, -109., 86., 197., at == 7 + f.count);
            d.board(h, Board::Note, 4., -99., 207., 20.);
            line(d, h, &t["cup_lineup"], 107., -89., 193., 10., GOLD);
            for (i, &num) in f.entries[..f.count].iter().enumerate() {
                let y = -65. + 20.2 * i as f32;
                let name = s
                    .bots
                    .get(num)
                    .map(|b| bot(s, &b.name))
                    .unwrap_or(&t["cup_no_bots"]);
                let on = at == 6 + i;
                let ink = if on { DARK } else { IVORY };
                if on {
                    d.board(h, Board::Bar, 6., y - 8.5, 203., 17.);
                    d.sign(h, Sign::Arrow(false), 40., y - 3.5, 1.);
                    d.sign(h, Sign::Arrow(true), 195., y - 3.5, 1.);
                }
                d.sign(h, Sign::Coin(true), 12., y - 4.5, 1.2);
                d.text(
                    h,
                    &(i + 1).to_string(),
                    26.,
                    y,
                    9.,
                    if on { DARK } else { GOLD },
                    Side::Left,
                );
                line(d, h, &d.letters.shorten(name, 23.), 120., y, 135., 9.3, ink);
            }
            line(d, h, &t["cup_repeat"], 107., 101., 204., 7., CREAM);
        }
        Stage::Maps => {
            let f = &l.draft;
            let head = if at >= 3 { at - 3 } else { 0 };
            let start = head.saturating_sub(4).min(s.maps.len().saturating_sub(8));
            for (j, id) in s.maps.iter().enumerate().skip(start).take(8) {
                let y = -89. + 20. * (j - start) as f32;
                let on = at == j + 3;
                let color = if on { DARK } else { IVORY };
                if on {
                    d.board(h, Board::Bar, -211., y - 8.5, 220., 17.)
                }
                d.sign(h, Sign::Coin(f.selected.contains(id)), -202., y - 4.5, 1.2);
                let name = d.letters.shorten(map_name(s, id), 26.);
                d.text(
                    h,
                    &name,
                    -183.,
                    y,
                    d.letters.fit(&name, 9.2, 180.),
                    color,
                    Side::Left,
                );
            }
            if s.maps.len() > 8 {
                let page = format!("{} – {} / {}", start + 1, start + 8, s.maps.len());
                line(d, h, &page, -101., 66., 190., 8., CREAM);
            }
            let status = format!(
                "{}   {} / {}",
                t["cup_maps"],
                f.selected.len(),
                s.maps.len()
            );
            line(d, h, &status, 112., -92., 122., 10.5, GOLD);
            if let Some(id) = s.maps.get(head) {
                map_picture(d, h, s, id, 112., -33., 128.);
                line(d, h, map_name(s, id), 112., 24., 183., 10., CREAM);
                map_blurb(d, h, s, id, Vec2::new(112., 49.), 185., 7.7);
            }
            for (j, key) in ["cup_ready", "cup_all", "cup_none"].into_iter().enumerate() {
                d.row(h, &t[key], None, [-141., 0., 141.][j], 85., 127., j == at);
            }
            line(d, h, &t["cup_cycle"], 0., 104., 422., 7.8, CREAM);
        }
        Stage::Archive => {
            let shelves = &l.shelves;
            if shelves.is_empty() {
                line(d, h, &t["cup_empty"], 0., -7., 391., 10., CREAM)
            } else {
                line(d, h, &t["cup_time"], 0., -92., 380., 10., GOLD);
                let start = at.saturating_sub(4).min(shelves.len().saturating_sub(8));
                for (j, shelf) in shelves.iter().enumerate().skip(start).take(8) {
                    let info = if let Some(Some(info)) = l.titles.get(&j) {
                        let result = if info.played < info.total {
                            format!("{} / {}", info.played, info.total)
                        } else if let [(n, name)] = info.leaders.as_slice() {
                            format!(
                                "{} #{} {}",
                                t["cup_champion"],
                                n + 1,
                                d.letters.shorten(bot(s, name), 10.)
                            )
                        } else {
                            format!(
                                "{} {}",
                                t["cup_champion"],
                                info.leaders
                                    .iter()
                                    .map(|(n, _)| format!("#{}", n + 1))
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            )
                        };
                        format!(
                            "{}  {}   ·   {}",
                            t[if info.duel { "duel" } else { "classic" }],
                            format_name(s, info.knockout),
                            result
                        )
                    } else {
                        t["cup_damaged"].to_string()
                    };
                    let title = format!("{}    ·    {}", archive_time(&shelf.id), info);
                    d.row(
                        h,
                        &title,
                        None,
                        0.,
                        -70. + 20. * (j - start) as f32,
                        410.,
                        j == at,
                    );
                }
            }
            d.row(h, &t["back"], None, 0., 96., 152., at == shelves.len());
        }
        Stage::Table => table(d, h, s, l.season.as_ref().unwrap(), at),
    }
}

// Keep the archive key in Unix milliseconds. Only the displayed date is local.
fn archive_time(id: &str) -> String {
    let Some(utc) = ArchiveTime::utc(id) else {
        return String::new();
    };
    #[cfg(windows)]
    if let Some(local) = utc.local() {
        return local.text();
    }
    format!("{} UTC", utc.text())
}

// Field order and widths match Win32 SYSTEMTIME.
#[repr(C)]
#[derive(Default)]
struct ArchiveTime {
    year: u16,
    month: u16,
    weekday: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    millis: u16,
}

impl ArchiveTime {
    fn utc(id: &str) -> Option<Self> {
        let millis = id.parse::<u64>().ok()?;
        let seconds = millis / 1000;
        let days = seconds / 86400;
        // March is the first month in each 400-year era.
        let day = days + 719468;
        let era = day / 146097;
        let d = day % 146097;
        let y = (d - d / 1460 + d / 36524 - d / 146096) / 365;
        let q = d - (365 * y + y / 4 - y / 100);
        let p = (5 * q + 2) / 153;
        let month = (p + 2) % 12 + 1;
        let year = y + era * 400 + u64::from(month <= 2);
        if year > 9999 {
            return None;
        }
        Some(Self {
            year: year as u16,
            month: month as u16,
            weekday: ((days + 4) % 7) as u16,
            day: (q - (153 * p + 2) / 5 + 1) as u16,
            hour: (seconds / 3600 % 24) as u16,
            minute: (seconds / 60 % 60) as u16,
            second: (seconds % 60) as u16,
            millis: (millis % 1000) as u16,
        })
    }

    #[cfg(windows)]
    fn local(&self) -> Option<Self> {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn SystemTimeToTzSpecificLocalTimeEx(
                zone: *const std::ffi::c_void,
                utc: *const ArchiveTime,
                local: *mut ArchiveTime,
            ) -> i32;
        }
        let mut local = Self::default();
        // SAFETY: A null zone selects the machine's dynamic rules for the
        // saved instant. Both SYSTEMTIME buffers are valid and distinct.
        let ok = unsafe { SystemTimeToTzSpecificLocalTimeEx(std::ptr::null(), self, &mut local) };
        (ok != 0).then_some(local)
    }

    fn text(&self) -> String {
        format!(
            "{:04}-{:02}-{:02}   {:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

fn table(d: &mut Draw, h: Sheet, s: &Session, season: &Season, at: usize) {
    let t = &s.language;
    let a = &season.album;
    let duel = a.duel_minutes.is_some();
    let next = season.next();
    let complete = season.bracket.next().is_none();
    let headline = format!(
        "{}    ·    {}    ·    {} / {}",
        format_name(s, a.knockout),
        length(s, season),
        season.bracket.played(),
        season.bracket.total()
    );
    line(d, h, &headline, 0., -94., 414., 9.5, GOLD);
    d.board(h, Board::Note, -213., -81., 221., 18.);
    d.text(h, &t["cup_stats"], -204., -72., 8.3, CREAM, Side::Left);
    line(
        d,
        h,
        &t[if duel { "cup_wdl" } else { "cup_wl" }],
        -63.,
        -72.,
        38.,
        8.,
        CREAM,
    );
    line(
        d,
        h,
        &t[if duel { "cup_score" } else { "cup_rounds" }],
        -19.,
        -72.,
        42.,
        8.,
        CREAM,
    );
    let highlight = season.bout().map(|v| v.players);
    for (i, r) in season.bracket.standings().iter().enumerate() {
        let y = -51. + 17.2 * i as f32;
        let top = complete && r.rank == 1;
        let color = if top { GOLD } else { IVORY };
        if top {
            d.sign(h, Sign::Coin(true), -210., y - 4., 1.1);
        }
        d.text(h, &r.rank.to_string(), -197., y, 9., color, Side::Left);
        let label = d.letters.shorten(&entry(s, season, r.player), 16.);
        let tint = highlight
            .and_then(|p| p.iter().position(|&k| k == r.player))
            .map(|n| ROLES[n])
            .unwrap_or(color);
        d.text(
            h,
            &label,
            -180.,
            y,
            d.letters.fit(&label, 8.2, 92.),
            tint,
            Side::Left,
        );
        line(
            d,
            h,
            &if duel {
                format!("{} {} {}", r.wins, r.draws, r.losses)
            } else {
                format!("{}   {}", r.wins, r.losses)
            },
            -63.,
            y,
            36.,
            8.5,
            color,
        );
        line(
            d,
            h,
            &format!("{} : {}", r.won, r.lost),
            -19.,
            y,
            38.,
            8.1,
            color,
        );
    }
    line(
        d,
        h,
        &t[tie_rule(duel, a.knockout)],
        -103.,
        94.,
        213.,
        7.,
        CREAM,
    );
    let first = if let Some(pair) = next {
        let text = format!(
            "#{}    {}   vs   #{}    {}",
            pair[0] + 1,
            d.letters.shorten(bot(s, &a.entrants[pair[0]]), 9.),
            pair[1] + 1,
            d.letters.shorten(bot(s, &a.entrants[pair[1]]), 9.)
        );
        line(d, h, &text, 113., -72., 190., 9.5, CREAM);
        line(
            d,
            h,
            map_name(s, season.next_map()),
            113.,
            -55.,
            190.,
            8.5,
            GOLD,
        );
        if a.knockout && season.bracket.played() + 1 == season.bracket.total() {
            "cup_showdown"
        } else if a.bouts.is_empty() {
            "cup_first"
        } else {
            "cup_next"
        }
    } else {
        if complete {
            let leaders: Vec<_> = season
                .bracket
                .standings()
                .into_iter()
                .take_while(|r| r.rank == 1)
                .collect();
            let first = if let [one] = leaders.as_slice() {
                entry(s, season, one.player)
            } else {
                leaders
                    .iter()
                    .map(|r| format!("#{}", r.player + 1))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            d.sign(h, Sign::Coin(true), 29., -77., 2.);
            line(d, h, &first, 125., -68., 148., 12., GOLD);
        } else {
            line(d, h, &t["cup_part"], 113., -68., 174., 10., CREAM);
        }
        if season.archive {
            "cup_earlier"
        } else {
            "cup_new"
        }
    };
    d.row(h, &t[first], None, 113., -34., 191., at == 0);
    let n = a.bouts.len();
    choice(
        d,
        h,
        &t["cup_match"],
        &format!("{} / {n}", (season.index + 1).min(n)),
        113.,
        -9.,
        192.,
        at == 1,
    );
    if let Some(b) = season.bout() {
        let info = format!(
            "#{}    {} : {}    #{}     {}",
            b.players[0] + 1,
            b.score[0],
            b.score[1],
            b.players[1] + 1,
            if b.forfeit {
                &t["cup_forfeit"]
            } else {
                map_name(s, &b.map)
            }
        );
        line(d, h, &info, 113., 9., 183., 8.4, CREAM);
    }
    let rounds = season.bout().map_or(0, |v| v.rounds.len());
    choice(
        d,
        h,
        &t["cup_round"],
        &format!("{} / {rounds}", (season.round + 1).min(rounds)),
        113.,
        29.,
        192.,
        at == 2,
    );
    d.row(h, &t["cup_watch"], None, 113., 50., 191., at == 3);
    d.row(
        h,
        &t[if season.archive { "back" } else { "cup_stop" }],
        None,
        113.,
        72.,
        191.,
        at == 4,
    );
    let note = if season.archive {
        if complete {
            "cup_saved_game"
        } else {
            "cup_part"
        }
    } else if !season.stored {
        "cup_save_fail"
    } else if n == 0 {
        "cup_rec"
    } else {
        "cup_auto"
    };
    line(
        d,
        h,
        &t[note],
        113.,
        95.,
        189.,
        7.4,
        if season.stored { CREAM } else { GOLD },
    );
}

pub(super) fn sides(
    d: &mut Draw,
    s: &Session,
    layer: &mut Layer,
    dots: f32,
    aspect: f32,
    columns: i32,
) {
    let l = &s.league;
    let progress = if l.active() && s.world.duel.is_some() {
        Some([0, 1].map(|seat| bag(s, seat).duel.unwrap()))
    } else {
        None
    };
    let wanted = if l.active() {
        format!(
            "{}{:?}{:?}{:?}{:?}{:?}{:?}{}{}{}{}",
            l.revision,
            l.pair,
            (&s.score, progress, s.phase == Phase::Play),
            s.settings.language,
            s.using_pad(),
            s.playback,
            l.skipping,
            s.speed,
            s.serial,
            dots,
            aspect
        )
    } else {
        String::new()
    };
    if !layer.stale(d, wanted) {
        return;
    }
    let h = d.sheet(100. / dots, 1);
    layer.root = Some(h.root);
    let (Some(season), Some(pair)) = (&l.season, l.pair) else {
        return;
    };
    let t = &s.language;
    let left = side_center(columns, dots * aspect * 0.5);
    let speed = if l.skipping {
        &t["cup_fast"]
    } else {
        s.pad_hint("cup_slow", "cup_padspeed")
    };
    let jump = if l.skipping {
        s.pad_hint("cup_cancel", "cup_cancel_pad")
    } else {
        s.pad_hint("cup_jump", "cup_jump_pad")
    };
    let counter = if s.playback {
        season.index + 1
    } else {
        (season.bracket.played() + usize::from(s.phase != Phase::Over)).min(season.bracket.total())
    };
    let info = format!("{}  {} / {}", t["cup"], counter, season.bracket.total());
    let rows = season.bracket.standings();
    if !beside(aspect) {
        // The narrow layout reserves two compact strips above the field.
        let y = -dots / 2. + 32.;
        let x = dots * aspect * 0.25 + 20.;
        let w = (x * 2. - 89.).clamp(122., 200.);
        d.board(h, Board::Slate, -x - w / 2., y - 29., w, 55.);
        d.board(h, Board::Slate, x - w / 2., y - 29., w, 55.);
        for (i, n) in pair.into_iter().enumerate() {
            line(
                d,
                h,
                &if let Some(p) = progress {
                    format!(
                        "{}   {}  {}",
                        entry(s, season, n),
                        p[i].score,
                        p[i].status(s).unwrap_or_default()
                    )
                } else {
                    format!("{}   {}", entry(s, season, n), s.score[i])
                },
                -x,
                y - 21. + 12. * i as f32,
                w - 10.,
                8.,
                ROLES[i],
            );
        }
        line(d, h, speed, -x, y + 4., w - 10., 7.3, CREAM);
        line(d, h, jump, -x, y + 16., w - 10., 7.3, GOLD);
        for (i, r) in rows.iter().enumerate() {
            let label = if progress.is_some() {
                format!("#{}  {}-{}-{}", r.player + 1, r.wins, r.draws, r.losses)
            } else {
                format!("#{}  {}-{}", r.player + 1, r.wins, r.losses)
            };
            let color = pair
                .iter()
                .position(|&n| n == r.player)
                .map_or(IVORY, |p| ROLES[p]);
            line(
                d,
                h,
                &label,
                x + (i / 4) as f32 * w * 0.48 - w * 0.24,
                y - 20. + (i % 4) as f32 * 12.,
                w * 0.44,
                8.,
                color,
            );
        }
        return;
    }
    let x = left;
    d.board(h, Board::Gauge, -x - 34., -114., 68., 228.);
    line(d, h, &info, -x, -102., 60., 8., GOLD);
    for (i, n) in pair.into_iter().enumerate() {
        let y = -90. + 69. * i as f32;
        let name = d.letters.shorten(&entry(s, season, n), 10.);
        if let Some(p) = progress {
            face(d, h, i, -x - 26., y + 2., 24., true);
            line(
                d,
                h,
                &p[i].score.to_string(),
                -x + 13.,
                y + 15.,
                29.,
                20.,
                ROLES[i],
            );
            line(d, h, &name, -x, y + 35., 59., 8., ROLES[i]);
            if let Some(status) = p[i].status(s) {
                line(d, h, &status, -x, y + 50., 60., 9., GOLD);
            }
            continue;
        }
        face(d, h, i, -x - 17., y, 34., true);
        line(d, h, &name, -x, y + 42., 60., 8.5, ROLES[i]);
        coins(
            d,
            h,
            -x,
            y + 51.,
            s.score[i],
            season.album.target,
            Side::Middle,
        );
    }
    line(d, h, &length(s, season), -x, 51., 59., 7.4, CREAM);
    line(
        d,
        h,
        &if l.skipping {
            ">>>".into()
        } else {
            format!("{}×", s.speed)
        },
        -x,
        68.,
        59.,
        10.,
        GOLD,
    );
    line(d, h, speed, -x, 83., 60., 7.4, IVORY);
    line(d, h, jump, -x, 99., 60., 7.4, GOLD);
    let y = -(rows.len() as f32 * 12. + 18.);
    d.board(h, Board::Gauge, x - 34., y, 68., -2. * y);
    line(d, h, &t["cup_table"], x, y + 12., 60., 9., GOLD);
    line(
        d,
        h,
        &t[if progress.is_some() {
            "cup_wdl"
        } else {
            "cup_wl"
        }],
        x,
        y + 25.,
        60.,
        7.2,
        CREAM,
    );
    for (i, row) in rows.iter().enumerate() {
        let at = y + 37. + 24. * i as f32;
        let color = pair
            .iter()
            .position(|&n| n == row.player)
            .map_or(IVORY, |i| ROLES[i]);
        let name = d.letters.shorten(&entry(s, season, row.player), 10.);
        line(d, h, &name, x, at, 60., 8., color);
        line(
            d,
            h,
            &if progress.is_some() {
                format!("{}  {}  {}", row.wins, row.draws, row.losses)
            } else {
                format!("{}  -  {}", row.wins, row.losses)
            },
            x,
            at + 10.,
            59.,
            7.4,
            CREAM,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{ArchiveTime, archive_time};

    #[test]
    fn archive_clock_reads_unix_milliseconds() {
        let epoch = ArchiveTime::utc("0").unwrap();
        assert_eq!(epoch.text(), "1970-01-01   00:00:00");
        assert_eq!(epoch.weekday, 4);
        let leap = ArchiveTime::utc("951782400789").unwrap();
        assert_eq!(leap.text(), "2000-02-29   00:00:00");
        assert_eq!(leap.millis, 789);
        assert_eq!(archive_time("invalid"), "");
        assert_eq!(archive_time(&u64::MAX.to_string()), "");
    }

    #[test]
    fn archive_clock_distinguishes_local_time_from_utc_fallback() {
        let stamp = archive_time("951827696789");
        #[cfg(windows)]
        {
            // The date may cross midnight in either direction.
            assert!(stamp.starts_with("2000-"));
            assert!(stamp.ends_with(":56"));
            assert_eq!(stamp.len(), "2000-02-29   12:34:56".len());
        }
        #[cfg(not(windows))]
        assert_eq!(stamp, "2000-02-29   12:34:56 UTC");
    }
}
