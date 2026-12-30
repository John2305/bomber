//! Small workshop stamps, drawn once and shared by the palette and the grid.
use super::{TOOLS, Tool};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const INK: u32 = 0x302436;
const CREAM: u32 = 0xfff8da;
const BRASS: u32 = 0xa6541d;
const GOLD: u32 = 0xffc343;

pub(super) const REWARD: usize = TOOLS.len();
pub(super) const NEAR_START: usize = REWARD + 1;
pub(super) const FAR_START: usize = REWARD + 2;

// Local coordinates in a 128 px square, y increasing down. Distances are
// negative inside a shape, so offsets give matching outlines and inlays.
fn panel(p: Vec2, w: f32, h: f32, radius: f32) -> f32 {
    let q = p.abs() - Vec2::new(w, h) + Vec2::splat(radius);
    q.max(Vec2::ZERO).length() + q.max_element().min(0.) - radius
}

fn line(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let v = b - a;
    (p - a - v * ((p - a).dot(v) / v.length_squared()).clamp(0., 1.)).length()
}

fn rgb(c: u32) -> Vec3 {
    Vec3::new((c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32)
}

#[derive(Default)]
struct Ink {
    color: Vec3,
    alpha: f32,
}

impl Ink {
    // Blend coverage in premultiplied form until the final straight-alpha texel.
    fn shade(&mut self, d: f32, t: f32, light: u32, dark: u32) {
        if d >= 1. {
            return;
        }
        let a = (0.5 - d * 0.5).min(1.);
        let pigment = rgb(light).lerp(rgb(dark), t.clamp(0., 1.));
        self.color = self.color.lerp(pigment, a);
        self.alpha += (1. - self.alpha) * a;
    }

    fn fill(&mut self, d: f32, color: u32) {
        self.shade(d, 0., color, color);
    }

    fn bead(&mut self, p: Vec2, r: f32, light: u32, dark: u32) {
        let d = p.length() - r;
        let q = p / r + Vec2::splat(0.32);
        self.fill(d - 2.5, INK);
        self.shade(d, q.length_squared() * 0.63, light, dark);
        self.fill((q.length() - 0.22) * r, CREAM);
    }

    fn bytes(self) -> [u8; 4] {
        let c = self.color / self.alpha.max(f32::EPSILON);
        [c.x as u8, c.y as u8, c.z as u8, (self.alpha * 255.) as u8]
    }
}

fn eraser(s: &mut Ink, p: Vec2) {
    let q = Vec2::new(p.x - p.y, p.x + p.y) * std::f32::consts::FRAC_1_SQRT_2;
    let face = panel(q, 51., 27., 10.);
    s.fill(face - 5., INK);
    s.shade(face, (q.y + 17.) / 39., 0xff9d99, 0xbd3663);
    s.shade(face.max(q.x + 10.), (q.y + 14.) / 33., CREAM, 0xdcb9a9);
    s.fill(face.max((q.x + 8.).abs() - 2.), 0x803550);
    s.fill(panel(q - Vec2::new(19., -17.), 21., 3., 3.), 0xffddd0);
    for (x, y, r) in [(20., 42., 5.), (38., 29., 7.)] {
        s.bead(p - Vec2::new(x, y), r, CREAM, 0xd79675);
    }
}

fn die(s: &mut Ink, p: Vec2) {
    let base = panel(p - Vec2::Y * 6., 47., 46., 12.);
    s.fill(base - 4., INK);
    s.shade(base, 0.45 + p.y / 98., 0x9899a5, 0x424353);
    let studs = Vec2::new(p.x, p.y - 6.).abs() - Vec2::splat(37.);
    s.bead(studs, 5., 0xe8e5d4, 0x737584);
    let q = p + Vec2::Y * 5.;
    let d = q.length() - 47.;
    s.fill((p.length() - 51.).min(d - 3.), INK);
    s.shade(d, 0.5 + (q.y + q.x * 0.5) / 80., 0xfffbe7, 0x777c91);
    s.fill(d + 6., 0x717789);
    s.shade(d + 9., 0.5 + (q.y + q.x * 0.4) / 72., 0xe6e7e2, 0x999dab);
    s.fill(panel(q - Vec2::Y * 3., 33., 8., 5.), 0xf5efda);
    s.fill(panel(q, 33., 8., 5.), INK);
}

fn chest(s: &mut Ink, p: Vec2) {
    let case = panel(p - Vec2::Y * 5., 49., 47., 11.);
    s.fill(case - 4., INK);
    s.shade(case, (p.y - 33.) / 19., 0xc98047, 0x643224);
    s.fill(panel(p - Vec2::Y * 42., 10., 9., 3.), BRASS);
    s.fill(panel(p - Vec2::Y * 42., 6., 5., 2.), GOLD);
    let q = p + Vec2::Y * 7.;
    let lid = panel(q, 50., 43., 11.);
    s.fill(lid - 4., INK);
    s.shade(lid, (q.y + 40.) / 76., 0xffdc9c, 0xb66e37);
    s.shade(lid + 7., (q.y + 36.) / 72., 0xe9a866, 0xffdc94);
    s.fill((q.abs() - Vec2::new(39., 32.)).length() - 3., 0x9c582c);

    let v = Vec2::new(q.x * 0.8 - q.y * 0.6, q.x * 0.6 + q.y * 0.8) + Vec2::new(6., -6.);
    let tab = (v - Vec2::X * 23.)
        .length()
        .min((v + Vec2::Y * 23.).length());
    let cut = (v + Vec2::X * 21.)
        .length()
        .min((v - Vec2::Y * 21.).length());
    let piece = panel(v, 21., 21., 5.).min(tab - 11.).max(10. - cut);
    s.fill(piece - 3., 0x24413e);
    s.shade(piece, 0.5 + q.y / 48., 0x35c8a9, 0x075956);
}

fn pool(s: &mut Ink, p: Vec2) {
    let rim = panel(p, 51., 51., 10.);
    s.fill(rim - 4., INK);
    s.shade(rim, 0.5 + (p.y + p.x * 0.35) / 105., 0xffe6a5, 0xb57343);
    s.fill(rim + 7., 0x283f62);
    s.shade(rim + 10., 0.5 + p.y / 78., 0x326caf, 0x68c9ea);
    let y = p.y - (p.x / 8.).sin() * 4.;
    s.fill(panel(Vec2::new(p.x + 5., y + 9.), 27., 4., 4.), 0xd9ffff);
    s.fill(panel(Vec2::new(p.x - 8., y - 13.), 20., 3., 3.), 0x9eeaff);
}

fn sorting(s: &mut Ink, p: Vec2) {
    // Two hops over the counters meet on a sealed envelope.
    let q = Vec2::new(p.x.abs(), p.y);
    let arc = ((q - Vec2::new(27., -14.)).length() - 27.)
        .abs()
        .max(q.y + 13.);
    s.fill(arc - 7., INK);
    s.fill(arc - 4., GOLD);
    let post = q - Vec2::new(44., 14.);
    let body = panel(post, 12., 25., 7.);
    s.fill(body - 4., INK);
    s.shade(body, 0.5 + post.x / 24., 0xdfe6e9, 0x707383);
    s.bead(post + Vec2::Y * 17., 12., 0xe6e7e0, 0x757a8f);
    s.fill(panel(post + Vec2::Y * 17., 8., 3., 2.), INK);
    let mail = panel(p - Vec2::Y * 14., 23., 21., 5.);
    s.fill(mail - 4., INK);
    s.shade(mail, 0.25 + p.y / 42., CREAM, 0xffce7b);
    s.fill(line(q, Vec2::new(0., 15.), Vec2::new(21., 0.)) - 3., BRASS);
    s.bead(p - Vec2::Y * 16., 7., 0xff8152, 0xad263a);
}

fn bend(s: &mut Ink, p: Vec2) {
    // The lane meets the north and east edges at their midpoints.
    let q = p - Vec2::new(43., -43.);
    let arc = (q.length() - 43.).abs();
    let track = if q.x > 0. {
        p.y.abs()
    } else if q.y < 0. {
        p.x.abs()
    } else {
        arc
    };
    s.fill(track - 24., INK);
    s.shade(track - 20., 0.45 + p.y / 72., CREAM, 0xd9913e);
    s.fill(track - 14., 0x153944);
    s.fill(track - 10., 0x198779);
    s.fill(track - 4., CREAM);
    s.bead(p - Vec2::new(13., -13.), 10., CREAM, GOLD);
}

fn curtain(s: &mut Ink, p: Vec2) {
    let q = Vec2::new(p.x.abs(), p.y);
    for (x, height) in [(0., -36.), (22., -21.), (44., -29.)] {
        let a = Vec2::new(x, height);
        let jet = line(q, a, Vec2::new(x, 26.));
        s.fill(jet - 9., 0x193a58);
        s.shade(jet - 6., (p.y - height) / 45., 0xc2fffc, 0x22b7e1);
        s.bead(q - a + Vec2::Y * 16., 5., 0xd0ffff, 0x36b8ea);
    }
    let pipe = panel(p - Vec2::Y * 24., 50., 10., 10.);
    s.fill(pipe - 4., INK);
    s.shade(pipe, (p.y - 18.) / 13., 0x8bfafa, 0x1979ab);
    let nozzle = q - Vec2::new(45., 23.);
    s.bead(nozzle, 13., GOLD, BRASS);
    s.bead(nozzle + Vec2::Y * 4., 9., 0x9dffff, 0x12a2ce);
}

fn grid(s: &mut Ink, p: Vec2) {
    let base = panel(p, 48., 48., 14.);
    s.fill(base - 4., INK);
    s.shade(base, 0.5 + p.y / 92., 0x805354, 0x4d2c42);
    let q = p.abs() - Vec2::splat(18.);
    let bars = panel(q, 6., 34., 5.).min(panel(q, 34., 6., 5.));
    s.fill(bars - 3., INK);
    s.shade(bars, 0.5 + p.y / 88., 0xffec89, 0xf5a225);
    s.fill(bars + 4., 0xfff1ae);
}

fn screen(s: &mut Ink, p: Vec2) {
    let q = p + Vec2::X * 6.;
    let silk = panel(q, 45., 30., 5.);
    s.fill(silk - 5., INK);
    s.shade(silk, 0.5 + p.y / 56., 0xff9a59, 0xc83932);
    let lattice = ((q.x.abs() - 20.).abs() + q.y.abs() - 18.).abs();
    s.fill((lattice - 4.).max(silk + 3.), 0x8f2929);
    let rail = panel(Vec2::new(q.x, q.y.abs() - 29.), 45., 5., 4.);
    s.fill(rail - 3., INK);
    s.shade(rail, (q.y.abs() - 24.) / 10., 0xffef99, 0xe38b21);
    let pivot = p - Vec2::X * 38.;
    let pin = panel(pivot, 11., 43., 9.);
    s.fill(pin - 4., INK);
    s.shade(pin, 0.55 + pivot.x / 22., 0xffed88, 0xd87916);
    s.bead(
        Vec2::new(pivot.x, pivot.y.abs() - 36.),
        14.,
        0xfff289,
        0xe39119,
    );
}

fn kite(s: &mut Ink, p: Vec2) {
    let cord = panel(p, 57., 5., 5.);
    s.fill(cord - 4., INK);
    s.fill(cord, 0xffffff);
    let q = p + Vec2::X * 20.;
    let paper = q.x.abs() * 0.84 + q.y.abs() * 0.56 - 24.;
    s.fill(paper - 4., INK);
    let face = if q.x * q.y > 0. { 0xf45543 } else { 0x36649a };
    s.shade(paper, 0.3 + q.y / 85., face, INK);
    s.fill(paper.max(q.abs().min_element() - 3.), CREAM);
    let bow = p - Vec2::X * 31.;
    let ribbon = (bow.x.abs() - 3. - bow.y.abs() * 0.52).max(bow.y.abs() - 18.);
    s.fill(ribbon - 3., INK);
    s.shade(ribbon, 0.5 + bow.y / 35., CREAM, 0xff8b39);
    s.bead(bow, 6., GOLD, BRASS);
}

fn cheese(s: &mut Ink, p: Vec2) {
    let notch = (p - Vec2::new(47., -12.)).length();
    let rim = panel(p - Vec2::Y * 6., 49., 44., 10.).max(13. - notch);
    s.fill(rim - 4., INK);
    s.shade(rim, 0.5 + p.y / 90., 0xffaa21, 0xb05116);
    let q = p + Vec2::Y * 6.;
    let face = panel(q, 49., 43., 10.).max(16. - notch);
    s.fill(face - 3., INK);
    s.shade(face, 0.5 + (q.x * 0.25 + q.y) / 85., 0xffef86, 0xffb82e);
    for (x, y, r) in [
        (-22., -14., 13.),
        (12., -24., 8.),
        (15., 14., 15.),
        (-25., 21., 7.),
    ] {
        let v = q - Vec2::new(x, y);
        s.fill((v - Vec2::Y * 2.5).length() - r, 0xffef96);
        s.shade(v.length() - r, 0.5 + v.y / (r * 1.7), 0x93421c, 0xee8716);
    }
}

fn shutter(s: &mut Ink, p: Vec2) {
    let rim = panel(p, 47., 49., 10.);
    s.fill(rim - 4., INK);
    s.shade(rim, 0.5 + p.y / 96., 0xe1baff, 0x67478e);
    s.fill(rim + 7., INK);
    for y in [-19., 3., 25.] {
        let q = p - Vec2::Y * y;
        s.shade(panel(q, 37., 9., 3.), 0.5 + q.y / 17., 0xaf80ce, 0x583e79);
    }
    // Highlight the face that admits the flame.
    s.fill(panel(p + Vec2::Y * 44., 40., 6., 5.), GOLD);
    let q = Vec2::new(p.x.abs(), p.y);
    let arrow = line(q, Vec2::new(0., -24.), Vec2::new(22., -2.)).min(line(
        p,
        Vec2::new(0., -23.),
        Vec2::new(0., 23.),
    ));
    s.fill(arrow - 12., INK);
    s.shade(arrow - 8., 0.5 + p.y / 58., CREAM, GOLD);
}

fn breeze(s: &mut Ink, p: Vec2) {
    // The two wisps trail a single downwind arrow.
    let q = Vec2::new(p.x.abs(), p.y);
    let head = line(q, Vec2::new(0., -45.), Vec2::new(25., -20.));
    let shaft = line(p, Vec2::new(0., -44.), Vec2::new(0., 44.));
    let y = if p.x < 0. { 17. } else { 32. };
    let curl = ((q - Vec2::new(37., y)).length() - 13.)
        .abs()
        .max((y - q.y).min(37. - q.x));
    let wisp = line(q, Vec2::new(24., -1.), Vec2::new(24., y)).min(curl);
    s.fill(wisp - 9., INK);
    s.shade(wisp - 5., 0.4 + p.y / 62., 0xdcffff, 0x36d4ca);
    let arrow = head.min(shaft);
    s.fill(arrow - 13., INK);
    s.shade(arrow - 9., 0.5 + p.y / 90., 0xe0ffff, 0x39bede);
    s.fill(arrow - 3., 0xf2ffff);
}

fn spike(s: &mut Ink, p: Vec2) {
    let base = panel(p, 48., 48., 13.);
    s.fill(base - 4., INK);
    s.shade(base, 0.5 + p.y / 93., 0xff8f4f, 0xb32738);
    s.fill(base + 8., INK);
    s.shade(base + 12., 0.5 + p.y / 75., 0x817f9b, 0x4f506b);
    // A row of steel points over a red collar.
    for (x, top) in [(-31., -20.), (31., -20.), (0., -45.)] {
        let q = Vec2::new(p.x - x, p.y);
        let height = 24. - top;
        let d = (q.x.abs() - 16. * (q.y - top) / height)
            .max(q.y - 24.)
            .max(top - q.y);
        s.fill(d - 3., INK);
        s.shade(d, 0.5 + q.x / 25., 0xf2ffff, 0x697893);
        s.fill(d.max(q.x), CREAM);
    }
    let bar = panel(p - Vec2::Y * 28., 48., 8., 6.);
    s.fill(bar - 4., INK);
    s.shade(bar, (p.y - 22.) / 13., 0xff8965, 0xcd3442);
}

fn reward(s: &mut Ink, p: Vec2) {
    let tin = (p - Vec2::Y * 7.).length() - 48.;
    s.fill(tin - 4., INK);
    s.shade(tin, 0.5 + p.x / 92., 0xffb32d, 0xb54e18);
    let q = p + Vec2::Y * 6.;
    let lid = q.length() - 48.;
    s.fill(lid - 3., INK);
    s.shade(lid, 0.5 + q.y / 92., 0xffef83, 0xffab17);
    s.fill(lid + 6., BRASS);
    // Mirror one axial petal and one off-axis petal to get all six.
    let v = q.abs();
    let a = v - Vec2::new(0., 26.);
    let b = v - Vec2::new(22.5, 13.);
    let petal = a.length().min(b.length()) - 13.;
    s.fill(petal - 1.5, 0xf6ad27);
    s.shade(petal, 1. + petal / 9., 0xffffff, 0xffeb91);
    s.bead(q, 15., 0xfffd93, 0xfb9410);
}

fn start(s: &mut Ink, p: Vec2, orange: bool) {
    let (light, dark) = if orange {
        (0xffae44, 0xdc4312)
    } else {
        (0x78eeff, 0x1666ce)
    };
    let d = p.length() - 49.;
    s.fill(d - 5., INK);
    s.fill(d, CREAM);
    s.shade(d + 5., 0.5 + (p.y + p.x * 0.25) / 78., light, dark);
    let mark = if orange {
        (p.x.abs() * 0.86 - p.y * 0.5 - 14.).max(p.y - 15.)
    } else {
        (p.x.abs() + p.y.abs() - 28.) * std::f32::consts::FRAC_1_SQRT_2
    };
    s.fill(mark - 5., INK);
    s.fill(mark, CREAM);
}

pub(super) fn image(index: usize) -> Image {
    let draw: fn(&mut Ink, Vec2) = match TOOLS.get(index) {
        Some(Tool::Erase) => eraser,
        Some(Tool::Pillar) => die,
        Some(Tool::Crate) => chest,
        Some(Tool::Pool) => pool,
        Some(Tool::Sort) => sorting,
        Some(Tool::Groove) => bend,
        Some(Tool::Curtain) => curtain,
        Some(Tool::Press) => grid,
        Some(Tool::Screen) => screen,
        Some(Tool::Line) => kite,
        Some(Tool::Cheese) => cheese,
        Some(Tool::Shutter) => shutter,
        Some(Tool::Breeze) => breeze,
        Some(Tool::Spike) => spike,
        None if index == NEAR_START => |s, p| start(s, p, true),
        None if index == FAR_START => |s, p| start(s, p, false),
        None => reward,
    };
    let mut pixels = Vec::with_capacity(128 * 128 * 4);
    for y in 0..128 {
        for x in 0..128 {
            let p = Vec2::new(x as f32 - 63.5, y as f32 - 63.5);
            let mut s = Ink::default();
            draw(&mut s, p);
            pixels.extend_from_slice(&s.bytes());
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: 128,
            height: 128,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}
