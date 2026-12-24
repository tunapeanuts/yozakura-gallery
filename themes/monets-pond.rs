//! Monet's Pond in Gifu on a summer day, koi swimming through water as
//! clear as glass. Water lilies in red, violet and yellow lie on a
//! turquoise pond, dark water plants stand under them, and a bridge of logs
//! crosses the far end beneath the maples.
//!
//! See it with `yozakura-gallery monets-pond`, and take it into notrium
//! with `notrium --add-theme monets-pond`.
//!
//! The panorama looks down over the small pond by Nemichi Shrine in Seki,
//! which people call Monet's Pond after the painter's water lilies. Along
//! the top the green maples hang in tiers over the bank, with the wood dark
//! behind them, and a bridge of logs stands over the water a little to the
//! right. The rest of the view is the pond: spring water so clear that the
//! pale bed shows through it, turquoise in the light and deep blue-green in
//! the shade, with the trees and the bridge mirrored along the far side.
//! Water plants stand in dark clumps, lily leaves lie over them, and in
//! front are a few broad green leaves. Koi swim between them, white with
//! orange, white with orange and ink, gold, and a blue near to black, each
//! with its shadow on the bed. The lines behind the page are the bridge,
//! the lily leaves and the koi.
//!
//! The view is as tall as the screen, whatever horizon it is given, so the
//! bridge keeps to the top of any screen and the koi have the rest. Across,
//! it is laid out from the middle of the screen, and a wider screen shows
//! more of the pond on either side. The bank, the bed and the plants hold
//! still, so they are worked out once for each size of the screen, and each
//! frame only the koi, the light on the water and what the water mirrors
//! are drawn afresh. Nothing blinks: each koi follows a slow round of its
//! own, its body bending along the way it has come.

use std::cell::RefCell;
use std::f64::consts::TAU;

use ratatui::style::Color;
use yozakura_gallery::{
    Braille, Pixels,
    color::{mix, rgb},
    noise::{hash, noise, noise2},
    shape::smoothstep,
};

/// What the gallery finds it by.
pub const TAGS: [&str; 6] = ["japan", "gifu", "day", "summer", "pond", "koi"];

/// Who made it, by their name on GitHub.
pub const AUTHOR: &str = "tunapeanuts";

/// The mark beside the name in notrium's header: four rows of Braille dots,
/// `#` for a dot, two dots to a character. A koi.
pub const MARK: [&str; 4] = [
    "...####....#",
    ".########.##",
    ".########.##",
    "...####....#",
];

/// What each of the stone colours notrium draws its screens in becomes, in
/// the order shadow, nave, apse, mortar, granite, ivory, tawny, gold,
/// slate, sea, sand, rust and rubric: the stone as the pond has it, a dark
/// blue-green ground, the white of the koi for the light stone, their
/// orange for the accents, the yellow leaves for gold, the blue and the
/// turquoise of the water, and the red of the lilies.
pub const PALETTE: [Color; 13] = [
    rgb(4, 18, 24),
    rgb(7, 27, 34),
    rgb(14, 45, 54),
    rgb(48, 92, 98),
    rgb(142, 178, 176),
    rgb(238, 246, 240),
    rgb(255, 142, 76),
    rgb(242, 210, 96),
    rgb(106, 164, 234),
    rgb(74, 212, 196),
    rgb(212, 216, 184),
    rgb(208, 62, 52),
    rgb(242, 122, 126),
];

/// The ui notrium draws its Graph with: the name of a file in `ui/`, such
/// as `"european"` or `"japanese"`.
pub const ARCHITECTURE: &str = "japanese";

/// The water over the bed: in the shade, in the open, and where the light
/// falls on pale sand.
const WATER: [Color; 3] = [rgb(6, 74, 92), rgb(16, 142, 156), rgb(126, 224, 210)];
/// The light that slides over the water.
const LIGHT: Color = rgb(206, 255, 244);
/// The water plants, in the shade and near the surface.
const WEED: (Color, Color) = (rgb(6, 46, 46), rgb(54, 112, 54));
/// The wood behind the bank, and the leaves in the shade and in the sun.
const WOOD: Color = rgb(8, 24, 18);
const LEAF: [Color; 3] = [rgb(18, 54, 28), rgb(62, 122, 44), rgb(186, 214, 92)];
const TRUNK: Color = rgb(44, 38, 30);
/// The logs of the bridge, in the shade and in the sun.
const LOG: (Color, Color) = (rgb(66, 54, 44), rgb(188, 170, 140));
/// The lily leaves: red, wine, violet, orange, yellow and two greens.
const PADS: [Color; 7] = [
    rgb(206, 62, 62),
    rgb(142, 46, 82),
    rgb(156, 106, 184),
    rgb(232, 142, 62),
    rgb(240, 208, 84),
    rgb(142, 192, 78),
    rgb(74, 156, 82),
];
/// The koi: white, orange, gold, ink, and the blue near to black.
const WHITE: Color = rgb(250, 248, 240);
const ORANGE: Color = rgb(246, 98, 36);
const GOLD: Color = rgb(240, 186, 58);
const INK: Color = rgb(28, 32, 74);
const DEEP: Color = rgb(34, 38, 112);

/// How far down the view the pond meets the far bank.
const SHORE: f64 = 0.22;
/// How flat the pond looks from where the viewer stands: how far down the
/// view a length lying away from them reaches, against one lying across.
const FLAT: f64 = 0.62;

/// The first row of pixels that is water, on a screen `tall` pixels down.
fn waterline(tall: f64) -> f64 {
    (SHORE * tall - 0.5).ceil()
}

/// How large things on the pond are `b` down the view, those near the
/// viewer larger.
fn scale(b: f64) -> f64 {
    0.6 + 0.6 * ((b - SHORE) / (1.0 - SHORE)).clamp(0.0, 1.0)
}

/// How far across the bridge runs, from the middle of the screen in the
/// view's heights, and how far down its rail and its deck lie.
const BRIDGE: (f64, f64) = (0.02, 0.66);
const RAIL: f64 = 0.122;
const DECK: f64 = 0.186;

/// The bridge of logs at `u` across and `b` down, with `pixel` one pixel in
/// the view's heights: a thick rail on posts, a deck of planks, and the
/// dark under it with the piles it stands on.
fn bridge(u: f64, b: f64, pixel: f64) -> Option<Color> {
    let (from, to) = BRIDGE;
    if u < from || u > to {
        return None;
    }
    let grain = 0.25 * noise(u * 60.0, 31);
    let rail = RAIL + 0.003 * (noise(u * 9.0, 32) - 0.5);
    let thick = (0.009_f64).max(0.6 * pixel);
    if (b - rail).abs() < thick {
        let lit = if b < rail { 0.95 } else { 0.55 };
        return Some(mix(LOG.0, LOG.1, (lit - grain) as f32));
    }
    // The posts, evenly along it, each on the middle of a pixel.
    let posts = 4.0;
    let gap = (to - from - 0.03) / posts;
    let near = ((u - from - 0.015) / gap).round().clamp(0.0, posts);
    let post = from + 0.015 + near * gap;
    let half = (0.009_f64).max(0.55 * pixel);
    if (u - post).abs() < half && b > rail && b < DECK {
        let lit = if u < post { 0.7 } else { 0.35 };
        return Some(mix(LOG.0, LOG.1, (lit - 0.5 * grain) as f32));
    }
    if (DECK..DECK + (0.014_f64).max(pixel)).contains(&b) {
        return Some(mix(LOG.0, LOG.1, (0.85 - grain) as f32));
    }
    if b > DECK {
        let pile = (u - post).abs() < half && near as i64 % 2 == 0;
        return Some(if pile { LOG.0 } else { mix(WOOD, LOG.0, 0.12) });
    }
    None
}

/// A tier of maple leaves or a shrub: its middle, and half how wide and
/// how tall it is, and how much sun it has.
#[derive(Clone, Copy)]
struct Tier {
    u: f64,
    b: f64,
    wide: f64,
    high: f64,
    sun: f64,
}

/// The leaves over the bank out to `reach` either side of the middle,
/// nearest first: shrubs along the water's edge, but for where the bridge
/// is, and the tiers of the maples above them, thick on the left and the
/// right and thin over the bridge.
fn leaves(reach: f64) -> Vec<Tier> {
    let mut tiers = Vec::new();
    let steps = (reach / 0.07).ceil() as i64 + 1;
    for i in -steps..=steps {
        let roll = |k: i64| hash(i, k, 51);
        let u = 0.07 * (i as f64 + 0.6 * roll(0));
        if u < BRIDGE.0 - 0.02 || u > BRIDGE.1 + 0.02 {
            tiers.push(Tier {
                u,
                b: SHORE - 0.018 - 0.022 * roll(1),
                wide: 0.05 + 0.03 * roll(2),
                high: 0.024 + 0.016 * roll(3),
                sun: 0.25 + 0.4 * roll(4),
            });
        }
    }
    for row in (0..5).rev() {
        for i in -steps..=steps {
            let roll = |k: i64| hash(i, 10 * (row + 1) + k, 52);
            let u = 0.1 * (i as f64 + roll(0));
            let b = 0.005 + 0.034 * row as f64 + 0.02 * roll(1);
            // Over the bridge the maples stop short of its rail.
            let middle = smoothstep(-0.12, 0.08, u) * smoothstep(0.86, 0.6, u);
            if b > 0.16 - 0.1 * middle || roll(2) < 0.18 + 0.25 * middle {
                continue;
            }
            tiers.push(Tier {
                u,
                b,
                wide: 0.07 + 0.07 * roll(3),
                high: 0.016 + 0.014 * roll(4),
                sun: 0.45 + 0.55 * roll(5) - 0.25 * middle,
            });
        }
    }
    tiers
}

/// The leaves at `u` across and `b` down, if any hang there, ragged at
/// their edges; `(x, y)` is the pixel.
fn foliage(tiers: &[Tier], u: f64, b: f64, (x, y): (f64, f64)) -> Option<Color> {
    let ragged = noise2(x / 1.7, y / 1.3, 53) - 0.5;
    for tier in tiers {
        let (du, db) = ((u - tier.u) / tier.wide, (b - tier.b) / tier.high);
        // The leaves droop toward the ends of the bough.
        let db = db - 0.5 * du * du;
        if du * du + db * db < 1.0 + 0.9 * ragged {
            let light = tier.sun * (0.62 - 0.45 * db) + 0.35 * ragged;
            return Some(if light < 0.35 {
                mix(LEAF[0], LEAF[1], (light / 0.35) as f32)
            } else {
                mix(LEAF[1], LEAF[2], ((light - 0.35) / 0.5) as f32)
            });
        }
    }
    None
}

/// The far bank at `u` across and `b` down, nearest first: the bridge, the
/// leaves, and the trunks and the dark of the wood behind them. `(x, y)` is
/// the pixel, for the leaves' own light and shade.
fn bank(tiers: &[Tier], u: f64, b: f64, (x, y): (f64, f64), pixel: f64) -> Color {
    if let Some(color) = bridge(u, b, pixel) {
        return color;
    }
    if let Some(leaf) = foliage(tiers, u, b, (x, y)) {
        return leaf;
    }
    let step = (u / 0.13).floor();
    let trunk = 0.13 * (step + 0.2 + 0.6 * hash(step as i64, 0, 54));
    if (u - trunk - 0.05 * (b - 0.1)).abs() < (0.005_f64).max(0.5 * pixel) {
        return TRUNK;
    }
    mix(WOOD, LEAF[0], (0.9 * noise2(x / 3.0, y / 2.0, 55)) as f32)
}

/// A clump of water plants and the lily leaves over it: its middle, how
/// large it is, how many leaves lie on it, and which of `PADS` they are,
/// from the first of three on.
#[derive(Clone, Copy)]
struct Clump {
    u: f64,
    b: f64,
    size: f64,
    pads: i64,
    hue: usize,
}

const fn clump(u: f64, b: f64, size: f64, pads: i64, hue: usize) -> Clump {
    Clump {
        u,
        b,
        size,
        pads,
        hue,
    }
}

/// The clumps in the middle of the pond, with open water between them for
/// the koi.
const CLUMPS: [Clump; 18] = [
    clump(-0.74, 0.28, 0.9, 13, 3),
    clump(-0.5, 0.3, 1.0, 17, 0),
    clump(-0.24, 0.29, 0.7, 11, 0),
    clump(0.16, 0.3, 0.5, 6, 4),
    clump(0.76, 0.31, 1.1, 16, 2),
    clump(-0.86, 0.44, 1.2, 15, 0),
    clump(-0.62, 0.42, 0.8, 9, 3),
    clump(0.03, 0.43, 0.5, 6, 2),
    clump(0.62, 0.45, 0.9, 11, 3),
    clump(0.86, 0.53, 1.3, 15, 4),
    clump(-0.31, 0.58, 0.7, 9, 0),
    clump(-0.83, 0.73, 1.2, 12, 1),
    clump(-0.6, 0.79, 0.7, 6, 3),
    clump(0.33, 0.69, 0.7, 8, 3),
    clump(0.78, 0.81, 1.2, 13, 0),
    clump(-0.35, 0.95, 1.0, 7, 2),
    clump(-0.03, 0.96, 1.1, 7, 4),
    clump(0.46, 0.95, 0.8, 6, 2),
];

/// The broad green leaves in front, held over the water: the middle, and
/// half how wide.
const BROAD: [(f64, f64, f64); 6] = [
    (-0.6, 0.9, 0.04),
    (-0.53, 0.945, 0.032),
    (-0.09, 0.885, 0.036),
    (-0.03, 0.93, 0.044),
    (0.05, 0.9, 0.03),
    (0.8, 0.93, 0.042),
];

/// The clumps out to `reach` either side of the middle: those placed by
/// hand, and more like them beyond.
fn clumps(reach: f64) -> Vec<Clump> {
    let mut all = CLUMPS.to_vec();
    for i in 0..(((reach - 1.0) / 0.3).ceil().max(0.0) as i64) {
        for row in 0..3 {
            for (side, salt) in [(-1.0, 56), (1.0, 57)] {
                let roll = |k: i64| hash(i, 10 * row + k, salt);
                all.push(Clump {
                    u: side * (1.08 + 0.3 * (i as f64 + 0.6 * roll(0))),
                    b: 0.31 + 0.25 * row as f64 + 0.12 * roll(1),
                    size: 0.7 + 0.4 * roll(2),
                    pads: 5 + (8.0 * roll(3)) as i64,
                    hue: (5.0 * roll(4)) as usize,
                });
            }
        }
    }
    all.sort_by(|a, b| a.b.total_cmp(&b.b));
    all
}

/// A lily leaf on the water: its middle, half how wide, and its colour.
struct Pad {
    u: f64,
    b: f64,
    half: f64,
    color: Color,
}

impl Clump {
    /// The lily leaves over the clump, thick in its middle.
    fn leaves(&self) -> impl Iterator<Item = Pad> + '_ {
        let place = (self.u * 1000.0) as i64;
        (0..self.pads).map(move |i| {
            let roll = |k: i64| hash(place + i, k, 58);
            let (round, out) = (TAU * roll(0), roll(1).sqrt());
            let size = self.size * scale(self.b);
            let b = self.b + 0.075 * size * out * round.sin() - 0.02 * size;
            Pad {
                u: self.u + 0.21 * size * out * round.cos(),
                b,
                half: (0.011 + 0.011 * roll(2)) * scale(b),
                color: mix(
                    PADS[(self.hue + (3.0 * roll(3)) as usize) % PADS.len()],
                    WHITE,
                    (0.18 * roll(4)) as f32,
                ),
            }
        })
    }

    /// The stems of the water plants, each from its root to its tip, with
    /// how near the surface it comes.
    fn stems(&self) -> impl Iterator<Item = [f64; 5]> + '_ {
        let place = (self.u * 1000.0) as i64;
        let size = self.size * scale(self.b);
        (0..(15.0 * self.size) as i64).map(move |i| {
            let roll = |k: i64| hash(place + i, k, 59);
            let root = self.u + 0.3 * size * (roll(0) - 0.5) * (0.4 + roll(5));
            let foot = self.b + 0.11 * size * (roll(1) - 0.2);
            let tall = size * (0.045 + 0.06 * roll(2));
            let lean = 0.07 * size * (roll(3) - 0.5);
            [root, foot, root + lean, foot - tall, roll(4)]
        })
    }
}

/// How a koi is coloured.
#[derive(Clone, Copy)]
enum Coat {
    /// White with orange over it.
    Kohaku,
    /// White with orange and ink.
    Sanke,
    /// White with ink.
    Utsuri,
    /// One colour all over.
    Plain(Color),
}

/// A koi and the round it swims: the middle of it, how far it goes across
/// and down, where on it the koi is when the clock is at nothing, which way
/// round it goes and how fast, in the view's heights a second, how long the
/// koi is, and its coat.
#[derive(Clone, Copy)]
struct Koi {
    middle: (f64, f64),
    reach: (f64, f64),
    start: f64,
    speed: f64,
    long: f64,
    coat: Coat,
    salt: u64,
}

const fn koi(
    middle: (f64, f64),
    reach: (f64, f64),
    start: f64,
    speed: f64,
    long: f64,
    coat: Coat,
    salt: u64,
) -> Koi {
    Koi {
        middle,
        reach,
        start,
        speed,
        long,
        coat,
        salt,
    }
}

/// The koi, those deepest in the water first.
const KOI: [Koi; 16] = [
    koi(
        (0.05, 0.62),
        (0.5, 0.16),
        0.4,
        0.022,
        0.25,
        Coat::Plain(DEEP),
        1,
    ),
    koi(
        (-0.45, 0.68),
        (0.32, 0.15),
        3.6,
        -0.02,
        0.24,
        Coat::Plain(DEEP),
        2,
    ),
    koi(
        (0.55, 0.64),
        (0.3, 0.18),
        5.2,
        0.019,
        0.23,
        Coat::Plain(INK),
        3,
    ),
    koi(
        (0.1, 0.42),
        (0.24, 0.1),
        2.2,
        0.018,
        0.19,
        Coat::Plain(ORANGE),
        4,
    ),
    koi(
        (-0.05, 0.74),
        (0.36, 0.13),
        1.9,
        -0.021,
        0.23,
        Coat::Plain(GOLD),
        5,
    ),
    koi(
        (-0.1, 0.52),
        (0.32, 0.125),
        5.9,
        0.02,
        0.22,
        Coat::Kohaku,
        6,
    ),
    koi((0.25, 0.6), (0.34, 0.16), 3.3, 0.022, 0.22, Coat::Sanke, 7),
    koi((-0.6, 0.6), (0.24, 0.14), 0.9, 0.018, 0.21, Coat::Kohaku, 8),
    koi((0.1, 0.82), (0.3, 0.115), 4.6, 0.02, 0.23, Coat::Utsuri, 9),
    koi((-0.3, 0.8), (0.3, 0.11), 5.6, 0.019, 0.22, Coat::Sanke, 10),
    koi(
        (0.62, 0.72),
        (0.25, 0.15),
        2.4,
        -0.02,
        0.22,
        Coat::Kohaku,
        11,
    ),
    koi(
        (0.4, 0.42),
        (0.22, 0.1),
        0.2,
        -0.017,
        0.18,
        Coat::Plain(WHITE),
        12,
    ),
    koi((-1.25, 0.6), (0.26, 0.17), 1.0, 0.02, 0.22, Coat::Sanke, 13),
    koi(
        (1.25, 0.62),
        (0.26, 0.17),
        4.0,
        -0.02,
        0.22,
        Coat::Kohaku,
        14,
    ),
    koi(
        (-1.7, 0.7),
        (0.3, 0.14),
        2.0,
        -0.02,
        0.23,
        Coat::Plain(DEEP),
        15,
    ),
    koi((1.75, 0.55), (0.3, 0.15), 3.0, 0.02, 0.22, Coat::Utsuri, 16),
];

/// How many lengths a koi's back is worked out in.
const JOINTS: usize = 14;

/// A koi as it lies at one moment: its back from its nose to the end of its
/// tail, on the pond seen from straight above, and how long it is there.
struct Lying {
    back: [(f64, f64); JOINTS + 1],
    long: f64,
}

impl Koi {
    /// Where on its round the koi is at `turn`, on the pond seen from
    /// straight above.
    fn at(&self, turn: f64) -> (f64, f64) {
        (
            self.middle.0 + self.reach.0 * turn.cos(),
            (self.middle.1 + self.reach.1 * turn.sin()) / FLAT,
        )
    }

    /// How the koi lies at `clock`: its back follows the way it has come,
    /// and its tail sweeps slowly from side to side.
    fn lying(&self, clock: f64) -> Lying {
        // Once round takes as long as its speed makes it, on the whole.
        let round = 0.5 * (self.reach.0 + self.reach.1 / FLAT);
        let mut turn = self.start + (clock * self.speed / round) % TAU;
        let nose = self.at(turn);
        let long = self.long * scale(nose.1 * FLAT);
        let step = long / JOINTS as f64;
        let mut back = [nose; JOINTS + 1];
        for (i, joint) in back.iter_mut().enumerate() {
            let (here, ahead) = (self.at(turn), self.at(turn + 0.001 * self.speed.signum()));
            let (dx, dy) = (ahead.0 - here.0, ahead.1 - here.1);
            let far = dx.hypot(dy).max(1e-9);
            let along = i as f64 / JOINTS as f64;
            let sweep = 0.075
                * long
                * along
                * along
                * (TAU * (0.4 * clock - 0.9 * along) + self.salt as f64).sin();
            *joint = (here.0 - dy / far * sweep, here.1 + dx / far * sweep);
            turn -= 0.001 * self.speed.signum() * step / far;
        }
        Lying { back, long }
    }

    /// The colour of the koi's back `along` of the way from its nose and
    /// `across` it, from -1 at one side to 1 at the other.
    fn color(&self, along: f64, across: f64) -> Color {
        let patch = |salt: u64, often: f64| {
            noise2(
                along * often + 0.4,
                across * 0.9 + 7.0,
                10 * self.salt + salt,
            )
        };
        let color = match self.coat {
            Coat::Plain(color) => color,
            // Their noses are white.
            _ if along < 0.07 => WHITE,
            Coat::Kohaku if patch(1, 5.0) > 0.47 => ORANGE,
            Coat::Sanke if patch(2, 8.0) > 0.62 => INK,
            Coat::Sanke if patch(1, 5.0) > 0.5 => ORANGE,
            Coat::Utsuri if patch(2, 7.0) > 0.58 => INK,
            _ => WHITE,
        };
        // Lighter along the ridge of the back, darker down its sides.
        let color = mix(color, WHITE, (0.14 * (1.0 - across.abs())) as f32);
        mix(color, WATER[0], (0.3 * across * across) as f32)
    }
}

/// Half how wide a koi is `along` of the way from its nose, against how
/// long it is.
fn girth(along: f64) -> f64 {
    let nose = (1.0 - (1.0 - (along + 0.015) / 0.24).clamp(0.0, 1.0).powi(2)).sqrt();
    let taper = 1.0 - 0.72 * smoothstep(0.38, 0.9, along);
    0.118 * nose * taper
}

impl Lying {
    /// The box the koi lies in on the view, with `edge` to spare: left,
    /// top, right and bottom.
    fn bounds(&self, edge: f64) -> (f64, f64, f64, f64) {
        let edge = edge + 0.2 * self.long;
        self.back.iter().fold(
            (f64::MAX, f64::MAX, f64::MIN, f64::MIN),
            |(l, t, r, b), &(x, y)| {
                (
                    l.min(x - edge),
                    t.min(y * FLAT - edge),
                    r.max(x + edge),
                    b.max(y * FLAT + edge),
                )
            },
        )
    }

    /// Where on the koi the point at `u` across and `b` down lies: how far
    /// along it from its nose, 0 to 1, and how far to the side of its back,
    /// against its length.
    fn on(&self, u: f64, b: f64) -> (f64, f64) {
        let (x, y) = (u, b / FLAT);
        let mut best = (f64::MAX, 0.0, 0.0);
        for (i, pair) in self.back.windows(2).enumerate() {
            let [from, to] = [pair[0], pair[1]];
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let square = (dx * dx + dy * dy).max(1e-12);
            let on = (((x - from.0) * dx + (y - from.1) * dy) / square).clamp(0.0, 1.0);
            let (ox, oy) = (x - from.0 - on * dx, y - from.1 - on * dy);
            let off = ox.hypot(oy);
            if off < best.0 {
                let side = (dx * oy - dy * ox).signum();
                best = (off, (i as f64 + on) / JOINTS as f64, side);
            }
        }
        (best.1, best.0 * best.2 / self.long)
    }

    /// How much of the koi there is at `(along, off)`, as `on` gives them,
    /// with `soft` half a pixel against its length: its body, and its fins
    /// and tail, which the water shows through.
    fn cover(&self, along: f64, off: f64, soft: f64) -> (f64, f64) {
        let off = off.abs();
        let edge = |half: f64| smoothstep(half + soft, half - soft, off);
        let body = if along < 0.86 {
            edge(girth(along).max(soft))
        } else {
            0.0
        };
        // The fins behind its head, swept back.
        let fin = if (0.22..0.42).contains(&along) {
            let out = 0.1 * smoothstep(0.22, 0.36, along) * smoothstep(0.43, 0.38, along);
            edge(girth(along) + out)
        } else {
            0.0
        };
        // The tail opens toward its end, forked.
        let tail = if along >= 0.8 {
            let open = smoothstep(0.8, 1.0, along);
            edge(0.03 + 0.065 * open) * (1.0 - 0.35 * open)
        } else {
            0.0
        };
        (body, 0.75 * fin.max(tail))
    }
}

/// The view laid out for a screen: what holds still, worked out once.
struct Laid {
    width: usize,
    rows: usize,
    /// The bank, and the pond with its bed and its water plants.
    base: Vec<Color>,
    /// What lies on the water over the koi, and how much of it.
    over: Vec<(Color, f32)>,
}

thread_local! {
    /// The view as last laid out.
    static LAID: RefCell<Option<Laid>> = const { RefCell::new(None) };
}

/// The bed of the pond through the water at `u` across and `b` down: pale
/// where the light falls on sand, deep blue-green in the shade, darker at
/// the far side and toward the edges of the view.
fn bed(u: f64, b: f64) -> Color {
    let (x, y) = (u / scale(b), b / FLAT / scale(b));
    let broad = noise2(x * 3.2, y * 4.0, 61);
    let fine = noise2(x * 11.0, y * 15.0, 62);
    let grain = noise2(x * 34.0, y * 50.0, 63);
    let open = 1.0 - 0.3 * smoothstep(0.3, 1.1, u.abs()) - 0.15 * smoothstep(0.75, 1.0, b);
    let light =
        (0.55 * broad + 0.3 * fine + 0.2 * grain) * open + 0.1 * smoothstep(SHORE, SHORE + 0.2, b);
    if light < 0.45 {
        mix(WATER[0], WATER[1], (light / 0.45) as f32)
    } else {
        mix(WATER[1], WATER[2], ((light - 0.45) / 0.45) as f32)
    }
}

/// The pixels from `(left, top)` to `(right, bottom)` in the view that are
/// on the pond, on a screen `width` pixels across and `rows` down: each its
/// place in the lists, and in the view.
fn within(
    (width, rows): (usize, usize),
    (left, top, right, bottom): (f64, f64, f64, f64),
) -> impl Iterator<Item = (usize, f64, f64)> {
    let tall = rows as f64;
    let reach = 0.5 * width as f64 / tall;
    let across = |u: f64| ((u + reach) * tall).clamp(0.0, width as f64);
    let (x0, x1) = (across(left).floor() as usize, across(right).ceil() as usize);
    let down = |b: f64| (b * tall).clamp(waterline(tall), tall);
    let (y0, y1) = (down(top).floor() as usize, down(bottom).ceil() as usize);
    (y0..y1).flat_map(move |row| {
        (x0..x1).map(move |x| {
            let (u, b) = ((x as f64 + 0.5) / tall - reach, (row as f64 + 0.5) / tall);
            (row * width + x, u, b)
        })
    })
}

impl Laid {
    fn new(width: u16, rows: u16) -> Self {
        let (width, rows) = (usize::from(width), usize::from(rows));
        let tall = rows as f64;
        let pixel = 1.0 / tall;
        let reach = 0.5 * width as f64 / tall;
        let tiers = leaves(reach + 0.2);
        let mut laid = Self {
            width,
            rows,
            base: Vec::with_capacity(width * rows),
            over: vec![(WHITE, 0.0); width * rows],
        };
        for row in 0..rows {
            for x in 0..width {
                let (x, y) = (x as f64 + 0.5, row as f64 + 0.5);
                let (u, b) = (x / tall - reach, y / tall);
                // The shrubs hang over the water's edge here and there.
                if (SHORE..SHORE + 0.04).contains(&b)
                    && let Some(leaf) = foliage(&tiers, u, b, (x, y))
                {
                    laid.over[row * width + x as usize] = (mix(leaf, WOOD, 0.25), 1.0);
                }
                laid.base.push(if b < SHORE {
                    bank(&tiers, u, b, (x, y), pixel)
                } else {
                    bed(u, b)
                });
            }
        }
        for clump in clumps(reach + 0.2) {
            laid.plant(&clump, reach);
        }
        for (i, &(u, b, half)) in BROAD.iter().enumerate() {
            let green = PADS[5 + i % 2];
            let foot = (u + 0.03 * (hash(i as i64, 0, 64) - 0.5), b + 0.1);
            laid.stem((u, b), foot, reach, mix(WEED.1, green, 0.3));
            laid.leaf(&Pad {
                u,
                b,
                half,
                color: green,
            });
        }
        laid
    }

    /// Plants a clump: its shade on the bed, its stems with small leaves
    /// along them, and the lily leaves over it.
    fn plant(&mut self, clump: &Clump, reach: f64) {
        let size = clump.size * scale(clump.b);
        let (wide, high) = (0.24 * size, 0.12 * size);
        let around = (
            clump.u - wide,
            clump.b - high,
            clump.u + wide,
            clump.b + high,
        );
        for (i, u, b) in within((self.width, self.rows), around) {
            let far = ((u - clump.u) / wide).hypot((b - clump.b) / high);
            let patchy = noise2(u * 45.0, b * 60.0, 65);
            let shade = smoothstep(1.0, 0.2, far + 0.9 * (patchy - 0.5));
            self.base[i] = mix(self.base[i], WEED.0, (0.72 * shade) as f32);
        }
        for [root, foot, tip, top, near] in clump.stems() {
            let color = mix(WEED.0, WEED.1, (0.15 + 0.85 * near) as f32);
            // Those that reach the surface stand before the koi.
            if near > 0.75 {
                self.stem((tip, top), (root, foot), reach, color);
            } else {
                self.weed((tip, top), (root, foot), reach, color);
            }
        }
        for pad in clump.leaves() {
            self.leaf(&pad);
        }
    }

    /// The pixels down a stem from `tip` to `foot`, with a small leaf to
    /// one side here and there.
    fn along(&self, tip: (f64, f64), foot: (f64, f64), reach: f64) -> Vec<usize> {
        let tall = self.rows as f64;
        let steps = ((foot.1 - tip.1) * tall).ceil().max(1.0) as i64;
        let mut places = Vec::new();
        for i in 0..=steps {
            let down = i as f64 / steps as f64;
            // It stands straight from its foot and bends toward its tip.
            let u = foot.0 + (tip.0 - foot.0) * (1.0 - down).powi(2);
            let b = tip.1 + (foot.1 - tip.1) * down;
            let (x, y) = (((u + reach) * tall).floor(), (b * tall).floor());
            if y < waterline(tall) || y >= tall {
                continue;
            }
            let roll = hash(x as i64, y as i64, 66);
            let side = if roll < 0.2 {
                -1.0
            } else if roll < 0.4 {
                1.0
            } else {
                0.0
            };
            for x in [x, x + side] {
                if x >= 0.0 && x < self.width as f64 {
                    places.push(y as usize * self.width + x as usize);
                }
            }
        }
        places
    }

    /// A stem under the water, behind the koi.
    fn weed(&mut self, tip: (f64, f64), foot: (f64, f64), reach: f64, color: Color) {
        for i in self.along(tip, foot, reach) {
            self.base[i] = mix(self.base[i], color, 0.65);
        }
    }

    /// A stem that reaches the surface, before the koi.
    fn stem(&mut self, tip: (f64, f64), foot: (f64, f64), reach: f64, color: Color) {
        for i in self.along(tip, foot, reach) {
            self.over[i] = (color, 0.7);
        }
    }

    /// A leaf lying on the water, lighter toward the far side, with its
    /// notch where there is room for one, and its shade under it.
    fn leaf(&mut self, pad: &Pad) {
        let pixel = 1.0 / self.rows as f64;
        let half = pad.half.max(0.8 * pixel);
        let high = (0.5 * half).max(0.55 * pixel);
        let around = (
            pad.u - half - pixel,
            pad.b - high - pixel,
            pad.u + half + pixel,
            pad.b + 2.0 * high + 2.0 * pixel,
        );
        for (i, u, b) in within((self.width, self.rows), around) {
            let (du, db) = ((u - pad.u) / half, (b - pad.b) / high);
            let soft = 0.5 * pixel / high;
            let cover = smoothstep(1.0 + soft, 1.0 - soft, du.hypot(db));
            let notch = half > 4.0 * pixel && db > 0.0 && du.abs() < 0.22 * db;
            if cover > 0.3 && !notch {
                let vein = half > 4.0 * pixel && du.abs() < 0.6 * pixel / half;
                let light = if vein { 0.3 } else { 0.12 - 0.14 * db };
                let color = if light > 0.0 {
                    mix(pad.color, WHITE, light as f32)
                } else {
                    mix(pad.color, WATER[0], (-3.0 * light) as f32)
                };
                self.over[i] = (color, cover as f32);
            } else {
                let under = du.hypot((b - pad.b - high) / high);
                let shade = 0.4 * smoothstep(1.2, 0.7, under);
                self.base[i] = mix(self.base[i], WATER[0], shade as f32);
            }
        }
    }

    /// The view at `clock`: the bank and the pond as laid out, the far side
    /// of the pond mirroring the bank, then the koi over their shadows, the
    /// light sliding over the water, and what lies on it.
    fn frame(&self, clock: f64) -> Pixels {
        let tall = self.rows as f64;
        let pixel = 1.0 / tall;
        let reach = 0.5 * self.width as f64 / tall;
        let mut colors = self.base.clone();
        let shore = waterline(tall) as usize;
        for row in shore..self.rows {
            let depth = (row - shore) as f64;
            let fade = 0.62 * (1.0 - smoothstep(0.0, 0.17 * tall, depth));
            if fade <= 0.01 || row >= 2 * shore {
                break;
            }
            let shift = 1.1 * (depth * 1.4 + clock * 0.6).sin() * smoothstep(0.0, 5.0, depth);
            let above = (2 * shore - 1 - row) * self.width;
            for x in 0..self.width {
                let from = (x as f64 + shift)
                    .round()
                    .clamp(0.0, (self.width - 1) as f64);
                let mirrored = mix(self.base[above + from as usize], WATER[0], 0.35);
                let i = row * self.width + x;
                colors[i] = mix(colors[i], mirrored, fade as f32);
            }
        }
        let lying: Vec<(Koi, Lying)> = KOI.iter().map(|koi| (*koi, koi.lying(clock))).collect();
        // Their shadows on the bed first, a little below and to the right.
        let cast = (0.012, 0.03);
        for (_, fish) in &lying {
            let (l, t, r, b) = fish.bounds(pixel);
            let around = (l + cast.0, t + cast.1, r + cast.0, b + cast.1);
            for (i, u, b) in within((self.width, self.rows), around) {
                let (along, off) = fish.on(u - cast.0, b - cast.1);
                let (body, fins) = fish.cover(along, off, 1.4 * pixel / fish.long);
                let shade = 0.45 * body.max(0.5 * fins);
                colors[i] = mix(colors[i], WATER[0], shade as f32);
            }
        }
        for (koi, fish) in &lying {
            for (i, u, b) in within((self.width, self.rows), fish.bounds(pixel)) {
                let (along, off) = fish.on(u, b);
                let (body, fins) = fish.cover(along, off, 0.6 * pixel / fish.long);
                if body.max(fins) < 0.02 {
                    continue;
                }
                let across = (off / girth(along).max(0.02)).clamp(-1.0, 1.0);
                let fin = match koi.coat {
                    Coat::Plain(color) => mix(color, LIGHT, 0.2),
                    _ => WHITE,
                };
                colors[i] = mix(colors[i], fin, (0.75 * fins) as f32);
                // A little of the water lies over each of them.
                let color = mix(koi.color(along, across), WATER[1], 0.08);
                colors[i] = mix(colors[i], color, body as f32);
            }
        }
        for (i, color) in colors.iter_mut().enumerate().skip(shore * self.width) {
            let (x, row) = ((i % self.width) as f64, (i / self.width) as f64);
            let b = (row + 0.5) * pixel;
            let (u, w) = ((x + 0.5) * pixel - reach, b / FLAT);
            let near = scale(b);
            // Thin threads of light where two slow swells meet.
            let swell = noise2(u * 9.0 / near + clock * 0.06, w * 12.0 / near, 67)
                - noise2(
                    u * 9.0 / near - clock * 0.05,
                    w * 12.0 / near + clock * 0.03,
                    68,
                );
            // They come and go along the pond.
            let much = smoothstep(0.45, 0.75, noise2(u * 5.0, w * 9.0 - clock * 0.02, 69));
            let thread = much * (1.0 - swell.abs() / 0.09);
            if thread > 0.0 {
                *color = mix(*color, LIGHT, (0.34 * thread) as f32);
            }
            let (over, much) = self.over[i];
            if much > 0.0 {
                *color = mix(*color, over, much);
            }
        }
        Pixels::from_fn(self.width as u16, self.rows as u16, |x, row| {
            colors[row as usize * self.width + x as usize]
        })
    }
}

/// The view over the pond, `width` pixels across and `rows` down, two to a
/// cell, at `seconds` on the clock. It is laid out to the screen's height,
/// so it takes no notice of where its horizon is asked to be.
pub fn panorama(width: u16, rows: u16, _horizon: u16, seconds: f64) -> Pixels {
    if width < 24 || rows < 12 {
        return Pixels::new(width, rows, PALETTE[1]);
    }
    let size = (usize::from(width), usize::from(rows));
    LAID.with_borrow_mut(|laid| {
        if laid.as_ref().is_some_and(|l| (l.width, l.rows) != size) {
            *laid = None;
        }
        laid.get_or_insert_with(|| Laid::new(width, rows))
            .frame(seconds)
    })
}

/// The lines behind the page, `width` cells across and `height` down: the
/// bridge along the top, the lily leaves, and the koi swimming under them,
/// drawn as their outlines in Braille dots.
pub fn page(width: u16, height: u16, seconds: f64) -> Braille {
    let mut canvas = Braille::new(width, height);
    if width < 24 || height < 8 {
        return canvas;
    }
    let (wide, tall) = (2.0 * f64::from(width), 4.0 * f64::from(height));
    let pixel = 1.0 / tall;
    let reach = 0.5 * wide / tall;
    let place = |x: i32, y: i32| {
        (
            (f64::from(x) + 0.5) / tall - reach,
            (f64::from(y) + 0.5) / tall,
        )
    };
    let dots = |(l, t, r, b): (f64, f64, f64, f64)| {
        (
            ((l + reach) * tall, t * tall),
            ((r + reach) * tall, b * tall),
        )
    };
    let wood = mix(PALETTE[1], LOG.1, 0.2);
    let green = mix(PALETTE[1], PADS[5], 0.2);
    let pale = mix(PALETTE[1], WHITE, 0.22);
    let warm = mix(PALETTE[1], ORANGE, 0.34);
    let (from, to) = dots((BRIDGE.0, RAIL - 0.02, BRIDGE.1, DECK + 0.02));
    canvas.outline(from, to, |x, y| {
        let (u, b) = place(x, y);
        (b < DECK + 0.012 && bridge(u, b, pixel).is_some()).then_some((wood, false))
    });
    for clump in clumps(reach + 0.2) {
        for pad in clump.leaves().step_by(2) {
            let half = 1.3 * pad.half;
            let (from, to) = dots((pad.u - half, pad.b - half, pad.u + half, pad.b + half));
            canvas.outline(from, to, |x, y| {
                let (u, b) = place(x, y);
                let far = ((u - pad.u) / half).hypot((b - pad.b) / (0.5 * half));
                (far < 1.0).then_some((green, false))
            });
        }
    }
    for koi in &KOI {
        let fish = koi.lying(seconds);
        let color = match koi.coat {
            Coat::Kohaku | Coat::Sanke | Coat::Plain(ORANGE | GOLD) => warm,
            _ => pale,
        };
        let (from, to) = dots(fish.bounds(pixel));
        canvas.outline(from, to, |x, y| {
            let (u, b) = place(x, y);
            let (along, off) = fish.on(u, b);
            let (body, fins) = fish.cover(along, off, 0.5 * pixel / fish.long);
            (body.max(fins) > 0.4).then_some((color, false))
        });
    }
    canvas
}
