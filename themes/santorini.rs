//! The blue domes of Oia on Santorini over the Aegean at noon. White
//! houses climb the edge of the caldera under a deep blue sky, the sea
//! glitters far below, and a sailing boat drifts across it.
//!
//! See it with `yozakura-gallery santorini`, and take it into notrium with
//! `notrium --add-theme santorini`.
//!
//! The panorama looks along the rim of the caldera. On the right the
//! village comes down from the crest, small and crowded far off and larger
//! close by: white walls, flat roofs and vaults, blue doors, and here and
//! there a house in ochre or pink. In front of it stand a church under a
//! great blue dome, another higher up behind it, and a bell tower with a
//! small ribbed dome of its own, a bell hanging in its arch. On the left
//! the bare cliff falls in brown and red rock to the sea, which is deep
//! blue, and turquoise where it is shallow along the shore. A dark islet
//! and a few boats lie off it, and the far side of the caldera runs along
//! the horizon. The lines behind the page are the same view in outline.
//!
//! The view is as tall as the screen, whatever horizon it is given, and is
//! laid out in units of which it is 600 tall, across from the middle of
//! the screen: a wider screen shows more of the sea on the left and of the
//! village on the right. All of it but the sea holds still, so it is worked
//! out once for each size of the screen, each pixel from nine points in it
//! so that the domes come out round, and each frame only the glints on the
//! sea and the sailing boat are drawn afresh.

use std::cell::RefCell;

use ratatui::style::Color;
use yozakura_gallery::{
    Braille, Pixels,
    color::{mix, rgb},
    noise::{hash, noise, noise2},
    shape::{profile, smoothstep},
};

/// What the gallery finds it by.
pub const TAGS: [&str; 6] = ["europe", "greece", "day", "summer", "sea", "village"];

/// Who made it, by their name on GitHub.
pub const AUTHOR: &str = "tunapeanuts";

/// The mark beside the name in notrium's header: four rows of Braille dots,
/// `#` for a dot, two dots to a character. A dome under its cross.
pub const MARK: [&str; 4] = [
    ".....##.....",
    "...######...",
    "..########..",
    "..#..##..#..",
];

/// What each of the stone colours notrium draws its screens in becomes, in
/// the order shadow, nave, apse, mortar, granite, ivory, tawny, gold,
/// slate, sea, sand, rust and rubric: a ground as deep a blue as the sea,
/// whitewash for the light stone, the domes' blue for the accents, the sun
/// for gold, the shallows' turquoise, and the red of the rock.
pub const PALETTE: [Color; 13] = [
    rgb(4, 14, 40),
    rgb(8, 24, 62),
    rgb(16, 42, 94),
    rgb(48, 84, 146),
    rgb(156, 178, 214),
    rgb(246, 248, 252),
    rgb(92, 184, 255),
    rgb(255, 212, 122),
    rgb(120, 160, 232),
    rgb(64, 208, 196),
    rgb(232, 218, 196),
    rgb(196, 72, 58),
    rgb(240, 132, 112),
];

/// The ui notrium draws its Graph with: the name of a file in `ui/`, such
/// as `"european"` or `"japanese"`.
pub const ARCHITECTURE: &str = "european";

/// The sky, overhead and low over the sea.
const ZENITH: Color = rgb(0, 44, 176);
const LOW: Color = rgb(58, 164, 240);
/// The sea far off, close by, and in the shallows.
const SEA: (Color, Color) = (rgb(12, 66, 188), rgb(2, 26, 112));
const SHALLOWS: Color = rgb(12, 150, 158);
const GLINT: Color = rgb(150, 200, 255);
/// The far side of the caldera, its rock and the paler bands in it.
const FAR: (Color, Color) = (rgb(48, 66, 128), rgb(128, 110, 146));
/// The rock of the cliff: pale, brown, red, and dark along the shore.
const ROCK: [Color; 4] = [
    rgb(196, 160, 128),
    rgb(116, 78, 62),
    rgb(142, 50, 44),
    rgb(46, 36, 42),
];
const SHRUB: Color = rgb(96, 134, 48);
/// Whitewash in the shade and in the sun.
const WHITE: (Color, Color) = (rgb(146, 164, 204), rgb(255, 253, 247));
/// The inside of the bell tower's arches.
const SHADE: Color = rgb(74, 104, 164);
/// The domes, in the shade and in the sun.
const DOME: (Color, Color) = (rgb(0, 58, 158), rgb(62, 170, 252));
/// Blue doors, and the dark of a window.
const DOOR: Color = rgb(18, 74, 178);
const WINDOW: Color = rgb(84, 92, 124);
/// The paving between the houses.
const PAVING: Color = rgb(222, 208, 194);
/// The few houses that are not white: ochre, pink, terracotta and cream.
const PAINTED: [Color; 4] = [
    rgb(240, 192, 84),
    rgb(232, 150, 136),
    rgb(206, 116, 76),
    rgb(244, 222, 180),
];
const GATE: Color = rgb(196, 34, 42);
const CANVAS: Color = rgb(214, 176, 138);
const BRONZE: Color = rgb(28, 44, 48);

/// How tall the view is in its own units, and where its middle lies across.
const TALL: f64 = 600.0;
const MIDDLE: f64 = 400.0;
/// How far down the sea meets the sky.
const HORIZON: f64 = 296.0;

/// The top of the far side of the caldera, sinking into the sea at both
/// ends.
const FAR_SIDE: [(f64, f64); 13] = [
    (-900.0, 298.0),
    (-700.0, 280.0),
    (-480.0, 268.0),
    (-300.0, 256.0),
    (-140.0, 252.0),
    (0.0, 243.0),
    (45.0, 239.0),
    (100.0, 249.0),
    (165.0, 242.0),
    (235.0, 251.0),
    (330.0, 266.0),
    (390.0, 273.0),
    (450.0, 298.0),
];

/// The top of the land: the cliff's edge on the left, and the crest the
/// village climbs to on the right.
const CREST: [(f64, f64); 11] = [
    (312.0, 304.0),
    (345.0, 284.0),
    (425.0, 272.0),
    (470.0, 270.0),
    (530.0, 246.0),
    (590.0, 222.0),
    (700.0, 214.0),
    (800.0, 196.0),
    (920.0, 184.0),
    (1150.0, 206.0),
    (1500.0, 240.0),
];

/// The shore at the foot of the cliff, going down: how far down, and how
/// far across.
const SHORE: [(f64, f64); 13] = [
    (298.0, 316.0),
    (330.0, 290.0),
    (365.0, 238.0),
    (392.0, 208.0),
    (402.0, 158.0),
    (425.0, 140.0),
    (452.0, 108.0),
    (470.0, 148.0),
    (508.0, 106.0),
    (530.0, 112.0),
    (562.0, 152.0),
    (585.0, 136.0),
    (600.0, 120.0),
];

/// Where the village ends on the left against the bare cliff, going down.
const VILLAGE: [(f64, f64); 7] = [
    (270.0, 428.0),
    (330.0, 408.0),
    (400.0, 386.0),
    (450.0, 342.0),
    (500.0, 304.0),
    (560.0, 240.0),
    (600.0, 194.0),
];

/// The boats lying off the shore.
const BOATS: [(f64, f64); 5] = [
    (32.0, 468.0),
    (18.0, 485.0),
    (50.0, 474.0),
    (88.0, 500.0),
    (-62.0, 442.0),
];

/// Whitewash, `light` of the way from the shade to full sun.
fn white(light: f64) -> Color {
    mix(WHITE.0, WHITE.1, light as f32)
}

/// Whether `(x, y)` lies in the box from `(left, top)` to `(right, base)`.
fn within((x, y): (f64, f64), left: f64, top: f64, right: f64, base: f64) -> bool {
    (left..right).contains(&x) && (top..base).contains(&y)
}

/// Whether `(x, y)` lies in an arched opening `high` tall and twice `half`
/// wide, standing on `base` about `middle`.
fn arch((x, y): (f64, f64), middle: f64, base: f64, half: f64, high: f64) -> bool {
    let from = (x - middle).abs();
    let spring = base - high + half;
    from < half && y < base && (y >= spring || from.hypot(y - spring) < half)
}

/// How much sun falls on a round roof at `(across, up)` from the middle of
/// its foot, each as a share of its reach, or `None` outside it: the sun
/// stands high on the left, behind the viewer.
fn round(across: f64, up: f64) -> Option<f64> {
    let toward = 1.0 - across * across - up * up;
    if up < 0.0 || toward < 0.0 {
        return None;
    }
    Some((0.18 - 0.42 * across + 0.42 * up + 0.5 * toward.sqrt()).clamp(0.0, 1.0))
}

/// A blue dome on its drum.
struct Dome {
    middle: f64,
    /// How far down the dome springs from its drum.
    spring: f64,
    half: f64,
    high: f64,
    /// Whether white ribs run up it.
    ribbed: bool,
}

const GREAT: Dome = Dome {
    middle: 597.0,
    spring: 352.0,
    half: 78.0,
    high: 80.0,
    ribbed: false,
};
const UPPER: Dome = Dome {
    middle: 644.0,
    spring: 230.0,
    half: 46.0,
    high: 38.0,
    ribbed: false,
};
const BELFRY: Dome = Dome {
    middle: 448.0,
    spring: 338.0,
    half: 36.0,
    high: 48.0,
    ribbed: true,
};
/// A last church further along the crest, on the right.
const BEYOND: Dome = Dome {
    middle: 892.0,
    spring: 236.0,
    half: 34.0,
    high: 30.0,
    ribbed: false,
};

impl Dome {
    /// What the dome and the cross on it show at `(x, y)`.
    fn at(&self, (x, y): (f64, f64), pixel: f64) -> Option<Color> {
        let top = self.spring - self.high;
        let from = (x - self.middle).abs();
        let thin = (0.02 * self.half).max(0.35 * pixel);
        let cross = 0.3 * self.high;
        if (y < top + 1.0 && y > top - cross && from < thin)
            || ((y - top + 0.62 * cross).abs() < thin && from < 0.3 * cross)
        {
            return Some(white(0.95));
        }
        let (across, up) = ((x - self.middle) / self.half, (self.spring - y) / self.high);
        let light = round(across, up)?;
        if self.ribbed {
            // The ribs meet at the top, as lines of longitude do.
            let turn = across / (1.0 - up * up).max(0.001).sqrt();
            if [-0.72, -0.05, 0.62]
                .iter()
                .any(|rib| (turn - rib).abs() < 0.12)
            {
                return Some(white(0.45 + 0.5 * light));
            }
        }
        Some(mix(DOME.0, DOME.1, light as f32))
    }
}

/// How much sun falls on an eight-sided drum from `left` to `right`, of
/// which three sides show.
fn drum(x: f64, left: f64, right: f64) -> f64 {
    let t = (x - left) / (right - left);
    if t < 0.26 {
        0.86
    } else if t < 0.72 {
        1.0
    } else {
        0.5
    }
}

/// The bell tower: its dome, the belfry with its open arches, and the great
/// arch below with the bell in it. The arches are deep in shade, so that the
/// tower stands out from the white houses behind it.
fn tower(at: (f64, f64), pixel: f64) -> Option<Color> {
    let (x, y) = at;
    if let Some(color) = BELFRY.at(at, pixel) {
        return Some(color);
    }
    if within(at, 403.0, 338.0, 493.0, 345.0) {
        return Some(white(0.92));
    }
    if within(at, 408.0, 345.0, 489.0, 400.0) {
        let open = arch(at, 439.0, 397.0, 8.5, 45.0)
            || arch(at, 472.0, 397.0, 6.0, 43.0)
            || arch(at, 414.5, 397.0, 3.5, 41.0);
        return Some(if open {
            SHADE
        } else {
            white(drum(x, 402.0, 489.0))
        });
    }
    if within(at, 398.0, 400.0, 497.0, 406.0) {
        return Some(white(0.6));
    }
    if within(at, 400.0, 406.0, 495.0, 494.0) {
        // The bell and the beam it hangs from.
        let down = (y - 432.0) / 24.0;
        if (0.0..1.0).contains(&down) && (x - 443.0).abs() < 3.5 + 6.0 * down * down {
            return Some(BRONZE);
        }
        if arch(at, 443.0, 494.0, 19.0, 82.0) {
            return Some(SHADE);
        }
        // Bands round the piers where the arch springs from them.
        let band = (430.0..437.0).contains(&y);
        let light = if x > 474.0 { 0.55 } else { 0.95 };
        return Some(white(if band { light - 0.25 } else { light }));
    }
    None
}

/// The great church behind the tower: its dome, drum and body, and the
/// vault in front of it.
fn church(at: (f64, f64), pixel: f64) -> Option<Color> {
    let (x, y) = at;
    if let Some(light) = round((x - 588.0) / 74.0, (504.0 - y) / 62.0) {
        return Some(white(0.2 + 0.8 * light));
    }
    if within(at, 509.0, 349.0, 686.0, 356.0) {
        return Some(white(drum(x, 509.0, 686.0) - 0.12));
    }
    if let Some(color) = GREAT.at(at, pixel) {
        return Some(color);
    }
    if within(at, 513.0, 356.0, 682.0, 434.0) {
        if arch(at, 531.0, 416.0, 7.0, 42.0) || arch(at, 658.0, 428.0, 7.0, 48.0) {
            return Some(mix(PAVING, WINDOW, 0.35));
        }
        if within(at, 582.0, 387.0, 601.0, 428.0) {
            return Some(WINDOW);
        }
        // The dome's eaves shade the top of the wall.
        let shade = 0.25 * (1.0 - smoothstep(356.0, 366.0, y));
        return Some(white(drum(x, 513.0, 682.0) - shade));
    }
    if within(at, 499.0, 434.0, 690.0, 482.0) {
        let edge = if y < 439.0 { 0.0 } else { 0.1 };
        return Some(white(if x < 640.0 { 1.0 - edge } else { 0.62 - edge }));
    }
    None
}

/// A smaller church under `dome`, further up: its drum, with blue windows,
/// and its body.
fn chapel(dome: &Dome, at: (f64, f64), pixel: f64) -> Option<Color> {
    if let Some(color) = dome.at(at, pixel) {
        return Some(color);
    }
    let (x, half) = (at.0, dome.half);
    let (left, right) = (dome.middle - 1.08 * half, dome.middle + 1.12 * half);
    // Down from the dome's spring, in halves of the dome.
    let down = (at.1 - dome.spring) / half;
    if (0.0..1.0).contains(&down) && (left..right).contains(&x) {
        let across = (x - dome.middle) / half;
        let window = (0.36..0.86).contains(&down)
            && [-0.78, 0.0, 0.85]
                .iter()
                .any(|middle: &f64| (across - middle).abs() < 0.13);
        return Some(if window {
            DOOR
        } else {
            white(drum(x, left, right) - if down < 0.1 { 0.2 } else { 0.0 })
        });
    }
    ((1.0..1.6).contains(&down) && x > left - 0.12 * half && x < right + 0.12 * half)
        .then(|| white(if x < right - 0.5 * half { 0.94 } else { 0.55 }))
}

/// The things nearest the viewer, along the foot of the view: a furled
/// parasol, a red gate, a pot of flowers, blue gates, and the white walls
/// of the terraces they stand on.
fn terrace(at: (f64, f64), pixel: f64) -> Option<Color> {
    let (x, y) = at;
    // The parasol.
    let down = (y - 528.0) / 72.0;
    if down >= 0.0 && (x - 477.0).abs() < 3.0 + 13.0 * down.min(0.75) {
        let fold = ((x - 477.0) / (3.0 + 13.0 * down) * 5.0).sin();
        return Some(mix(CANVAS, ROCK[1], (0.2 + 0.25 * fold) as f32));
    }
    // The red gate: slats, wide enough apart to show as such.
    if within(at, 622.0, 546.0, 696.0, 600.0) {
        let apart = (12.0_f64).max(2.0 * pixel);
        let slat = (x - 622.0) % apart < 0.58 * apart;
        if slat || (558.0..564.0).contains(&y) {
            return Some(GATE);
        }
    }
    if within(at, 606.0, 531.0, 621.0, 545.0) {
        return Some(PAINTED[2]);
    }
    if ((x - 613.0) / 11.0).hypot((y - 520.0) / 13.0) < 1.0 {
        return Some(SHRUB);
    }
    if within(at, 684.0, 527.0, 734.0, 566.0) || within(at, 742.0, 506.0, 789.0, 541.0) {
        return Some(DOOR);
    }
    // The wall that curves round in front of the church, and those below.
    if (395.0..662.0).contains(&x) {
        let top = profile(
            &[
                (395.0, 498.0),
                (412.0, 487.0),
                (470.0, 491.0),
                (530.0, 503.0),
                (600.0, 503.0),
                (662.0, 488.0),
            ],
            x,
        );
        let foot = profile(&[(395.0, 600.0), (500.0, 572.0), (662.0, 548.0)], x);
        if y >= top && y < foot {
            let turn = smoothstep(395.0, 470.0, x) - 0.45 * smoothstep(560.0, 660.0, x);
            return Some(white(0.6 + 0.4 * turn - 0.15 * (y - top) / (foot - top)));
        }
        if y >= foot {
            return Some(white(if y < foot + 7.0 { 1.0 } else { 0.62 }));
        }
    }
    if (662.0..930.0).contains(&x) && y > 484.0 {
        // The terrace on the right, its paving in the sun and a low wall
        // along the front.
        return Some(if y > 566.0 {
            white(0.95 - 0.3 * smoothstep(780.0, 930.0, x))
        } else if y > 502.0 && x > 735.0 {
            white(if x < 800.0 { 0.72 } else { 0.9 })
        } else {
            mix(PAVING, WHITE.1, 0.4)
        });
    }
    // The house on the right, its end wall sloping down to the terrace.
    let slope = profile(
        &[
            (692.0, 484.0),
            (722.0, 408.0),
            (772.0, 324.0),
            (806.0, 312.0),
        ],
        x,
    );
    if (692.0..872.0).contains(&x) && y >= slope && y < 484.0 {
        if arch(at, 786.0, 432.0, 7.5, 56.0) || arch(at, 838.0, 484.0, 10.0, 58.0) {
            return Some(if x < 800.0 { WINDOW } else { DOOR });
        }
        let light = if x < 812.0 { 0.97 } else { 0.7 };
        return Some(white(if y < slope + 6.0 { 1.0 } else { light }));
    }
    None
}

/// How a house of the village is roofed.
#[derive(Clone, Copy, PartialEq)]
enum Roof {
    Flat,
    Vault,
    Dome,
}

/// A house of the village.
#[derive(Clone, Copy)]
struct House {
    left: f64,
    right: f64,
    base: f64,
    wall: f64,
    roof: Roof,
    /// Its colour, if it is not white.
    paint: Option<Color>,
    /// Picks its windows and door.
    roll: f64,
}

impl House {
    /// How far above its walls the roof rises.
    fn rise(&self) -> f64 {
        let wide = self.right - self.left;
        match self.roof {
            Roof::Flat => 0.0,
            Roof::Vault => 0.3 * wide,
            Roof::Dome => 0.42 * wide,
        }
    }

    /// What the house shows at `(x, y)`.
    fn at(&self, (x, y): (f64, f64)) -> Option<Color> {
        let wide = self.right - self.left;
        let top = self.base - self.wall;
        if x < self.left || x >= self.right || y >= self.base || y < top - self.rise() {
            return None;
        }
        let across = (x - self.left) / wide;
        if y < top {
            let light = round(2.0 * across - 1.0, (top - y) / self.rise())?;
            return Some(match self.roof {
                Roof::Dome => mix(DOME.0, DOME.1, light as f32),
                _ => white(0.25 + 0.75 * light),
            });
        }
        let down = (y - top) / self.wall;
        // Its side, on the right, is out of the sun.
        let side = across > 0.74;
        if !side {
            let door = 0.2 + 0.3 * self.roll;
            if (across - door).abs() < 0.085 && down > 0.42 {
                return Some(if self.roll < 0.7 { DOOR } else { WINDOW });
            }
            if (across - door - 0.27).abs() < 0.065 && (0.3..0.62).contains(&down) {
                return Some(if self.roll < 0.4 { DOOR } else { WINDOW });
            }
        }
        let light = match (side, down < 0.12) {
            (false, true) => 0.96,
            (false, false) => 0.84 - 0.14 * down,
            (true, _) => 0.26,
        };
        Some(match self.paint {
            Some(paint) => mix(paint, WHITE.0, if side { 0.45 } else { 0.05 }),
            None => white(light),
        })
    }
}

/// The houses of the village as far as `reach` across, nearest first: rows
/// of them down from the crest, larger toward the viewer.
fn village(reach: f64) -> Vec<House> {
    let mut houses = Vec::new();
    let (mut base, mut row) = (206.0, 0);
    while base < TALL + 60.0 {
        let size = 15.0 + 0.105 * (base - 206.0);
        let (mut x, mut i) = (profile(&VILLAGE, base) + size * hash(row, 0, 1), 0);
        while x < reach {
            let roll = |k: u64| hash(row, i, 10 + k);
            let wide = size * (0.85 + 0.75 * roll(0));
            let ground = base + 0.35 * size * (roll(1) - 0.5);
            let crest = profile(&CREST, x + 0.5 * wide);
            if ground > crest + 0.5 * size && roll(2) < 0.86 {
                let small = size < 32.0;
                houses.push(House {
                    left: x,
                    right: x + wide,
                    base: ground,
                    wall: size * (0.62 + 0.4 * roll(3)),
                    roof: match roll(4) {
                        r if r < 0.05 && x > 700.0 => Roof::Dome,
                        r if r < 0.3 => Roof::Vault,
                        _ => Roof::Flat,
                    },
                    paint: (small && roll(5) < 0.13)
                        .then(|| PAINTED[(roll(6) * 4.0) as usize % PAINTED.len()]),
                    roll: roll(7),
                });
            }
            x += wide * (0.92 + 0.35 * roll(8));
            i += 1;
        }
        base += 0.52 * size;
        row += 1;
    }
    houses.sort_by(|a, b| b.base.total_cmp(&a.base));
    houses
}

/// Where the shore lies across at `y` down, broken up by its rocks.
fn shore(y: f64) -> f64 {
    profile(&SHORE, y) + 16.0 * (noise(y / 7.0, 31) - 0.5)
}

/// The bare rock of the cliff: pale and brown in gullies that run down to
/// the sea, a red seam through it, dark along the shore, with shrubs near
/// the village.
fn cliff((x, y): (f64, f64)) -> Color {
    // Along the gullies, which slant down to the left, and across them.
    let (along, over) = (0.6 * y - 0.8 * x, 0.8 * y + 0.6 * x);
    let gully = noise2(over / 13.0, along / 60.0, 32);
    let grain = noise2(x / 6.0, y / 5.0, 33);
    let mut color = mix(ROCK[1], ROCK[0], (0.75 * gully + 0.5 * grain - 0.2) as f32);
    let from_shore = x - shore(y);
    let seam = 1.0
        - smoothstep(
            0.0,
            34.0,
            (x - profile(&[(340.0, 262.0), (600.0, 190.0)], y)).abs(),
        );
    color = mix(
        color,
        ROCK[2],
        (0.9 * seam * smoothstep(0.25, 0.6, noise2(x / 22.0, y / 34.0, 34))) as f32,
    );
    let dark = 1.0 - smoothstep(8.0, 62.0, from_shore + 34.0 * (grain - 0.5));
    color = mix(color, ROCK[3], (0.85 * dark) as f32);
    let near = 1.0 - smoothstep(12.0, 74.0, profile(&VILLAGE, y) - x);
    if y > 312.0 && noise2(x / 15.0, y / 11.0, 35) < 0.62 * near {
        color = mix(SHRUB, ROCK[1], (0.7 * grain) as f32);
    }
    color
}

/// What one point of the view shows, and whether it is open water.
fn point(at: (f64, f64), pixel: f64, houses: &[House]) -> (Color, bool) {
    let (x, y) = at;
    let near = terrace(at, pixel)
        .or_else(|| tower(at, pixel))
        .or_else(|| church(at, pixel))
        .or_else(|| chapel(&UPPER, at, pixel))
        .or_else(|| chapel(&BEYOND, at, pixel))
        .or_else(|| {
            // The houses just behind the tower lie a little in shade.
            let behind = ((x - 448.0) / 78.0).hypot((y - 380.0) / 110.0);
            let shade = 0.5 * (1.0 - smoothstep(0.55, 1.0, behind));
            let color = houses.iter().find_map(|house| house.at(at))?;
            Some(mix(color, WHITE.0, shade as f32))
        });
    if let Some(color) = near {
        return (color, false);
    }
    let crest = profile(&CREST, x) + 5.0 * (noise(x / 9.0, 36) - 0.5);
    if y >= crest && x >= shore(y) {
        return if x > profile(&VILLAGE, y) {
            // The paving and garden walls between the houses.
            let shade = 0.35 * noise2(x / 14.0, y / 8.0, 37);
            (mix(PAVING, WHITE.0, shade as f32), false)
        } else {
            (cliff(at), false)
        };
    }
    if y >= HORIZON {
        for &(bx, by) in &BOATS {
            if ((x - bx) / 6.5).hypot((y - by) / 3.2) < 1.0 {
                return (WHITE.1, false);
            }
        }
        // The islet, low and jagged.
        let islet = 22.0
            * (1.0 - ((x - 82.0) / 46.0).powi(2)).max(0.0).sqrt()
            * (0.55 + 0.7 * noise(x / 9.0, 38));
        if y < 434.0 + 0.15 * islet && y > 434.0 - islet {
            let grain = noise2(x / 6.0, y / 5.0, 39);
            return (mix(ROCK[3], ROCK[1], (0.7 * grain) as f32), false);
        }
        let depth = (y - HORIZON) / (TALL - HORIZON);
        let sea = mix(SEA.0, SEA.1, depth.clamp(0.0, 1.0).sqrt() as f32);
        // Shallow along the shore and about the islet, more so nearer.
        let along = 1.0 - smoothstep(4.0, 26.0 + 52.0 * depth, shore(y) - x);
        let about = 1.0 - smoothstep(0.9, 1.5, ((x - 82.0) / 52.0).hypot((y - 436.0) / 14.0));
        let shallow = (along * smoothstep(0.1, 0.45, depth)).max(0.7 * about);
        return (mix(sea, SHALLOWS, (0.9 * shallow) as f32), true);
    }
    let far = profile(&FAR_SIDE, x) + 4.0 * (noise(x / 16.0, 40) - 0.5);
    if y >= far {
        let down = (y - far) / (HORIZON - far).max(1.0);
        let band = noise2(x / 34.0, y / 5.0, 41) * smoothstep(0.1, 0.5, down);
        let color = mix(FAR.0, FAR.1, (1.1 * band) as f32);
        // Further off to the left, and bluer.
        let haze = 0.15 + 0.45 * smoothstep(60.0, -200.0, x);
        return (mix(color, LOW, haze as f32), false);
    }
    let low = (y / HORIZON).clamp(0.0, 1.0).powf(1.5);
    (mix(ZENITH, LOW, low as f32), false)
}

/// One pixel of the view laid out: its colour, and how much of it is open
/// water, which glitters.
type Paint = (Color, f64);

/// A view laid out: the size it was laid out for, and its pixels.
type Laid = ((u16, u16), Vec<Paint>);

thread_local! {
    /// The view as last laid out: most of it holds still, and is worked
    /// out only once.
    static LAID: RefCell<Option<Laid>> = const { RefCell::new(None) };
}

/// The view laid out for a screen `width` pixels across and `rows` down.
fn lay(width: u16, rows: u16) -> Vec<Paint> {
    let (wide, down) = (usize::from(width), usize::from(rows));
    let pixel = TALL / f64::from(rows);
    let across = |x: f64| MIDDLE + (x - 0.5 * f64::from(width)) * pixel;
    let houses = village(across(f64::from(width)));
    let mut paints = vec![(ZENITH, 0.0); wide * down];
    for x in 0..wide {
        let (from, to) = (across(x as f64), across(x as f64 + 1.0));
        // Only the houses that reach into this column.
        let here: Vec<House> = houses
            .iter()
            .filter(|house| house.left < to && house.right > from)
            .copied()
            .collect();
        for row in 0..down {
            let (mut sum, mut water) = ([0.0; 3], 0.0);
            for i in 0..9 {
                let at = (
                    from + (f64::from(i % 3) + 0.5) / 3.0 * pixel,
                    (row as f64 + (f64::from(i / 3) + 0.5) / 3.0) * pixel,
                );
                let (color, open) = point(at, pixel, &here);
                if let Color::Rgb(r, g, b) = color {
                    for (sum, part) in sum.iter_mut().zip([r, g, b]) {
                        *sum += f64::from(part) / 9.0;
                    }
                }
                if open {
                    water += 1.0 / 9.0;
                }
            }
            let [r, g, b] = sum.map(|part: f64| part.round() as u8);
            paints[row * wide + x] = (rgb(r, g, b), water);
        }
    }
    paints
}

/// How much the sea glitters at `(x, y)`, at `clock`: short glints that
/// drift past each other, finer toward the horizon.
fn glint(x: f64, y: f64, pixel: f64, clock: f64) -> f64 {
    let depth = (y - HORIZON).max(0.0);
    let long = (9.0 + 0.045 * depth).max(1.6 * pixel);
    let over = (x - 150.0) / long;
    let row = y / (0.3 * long).max(pixel);
    let one = noise2(over + 0.22 * clock, row, 51);
    let two = noise2(0.8 * over - 0.17 * clock, row + 0.06 * clock, 52);
    smoothstep(0.38, 0.8, one * two)
}

/// How much of the pixel about `(x, y)` the sailing boat covers, at
/// `clock`. It drifts from beyond the left edge of the screen, which lies
/// at `edge`, until the cliff hides it.
fn sail((x, y): (f64, f64), pixel: f64, edge: f64, clock: f64) -> f64 {
    let start = edge - 40.0;
    let run = 360.0 - start;
    let bow = start + (0.62 * run + 1.1 * clock).rem_euclid(run);
    let water = 352.0;
    if (x - bow).abs() > 24.0 + pixel || (y - water + 14.0).abs() > 24.0 + pixel {
        return 0.0;
    }
    let mut covered = 0.0;
    for i in 0..16 {
        let dx = x - bow + (f64::from(i % 4) - 1.5) / 4.0 * pixel;
        let up = water - y - (f64::from(i / 4) - 1.5) / 4.0 * pixel;
        let hull = (0.0..5.0).contains(&up) && dx.abs() < 9.0 + 0.6 * up;
        let main = (6.0..34.0).contains(&up) && dx <= 0.0 && -dx < 0.42 * (34.0 - up);
        let jib = (6.0..28.0).contains(&up) && dx > 1.5 && dx < 0.42 * (28.0 - up);
        if hull || main || jib {
            covered += 1.0 / 16.0;
        }
    }
    covered
}

/// The view over the caldera, `width` pixels across and `rows` down, two
/// to a cell, at `seconds` on the clock. It is laid out to the screen's
/// height, so it takes no notice of where its horizon is asked to be.
pub fn panorama(width: u16, rows: u16, _horizon: u16, seconds: f64) -> Pixels {
    if width < 24 || rows < 12 {
        return Pixels::new(width, rows, PALETTE[1]);
    }
    let pixel = TALL / f64::from(rows);
    let edge = MIDDLE - 0.5 * f64::from(width) * pixel;
    LAID.with_borrow_mut(|laid| {
        if laid.as_ref().is_none_or(|(at, _)| *at != (width, rows)) {
            *laid = Some(((width, rows), lay(width, rows)));
        }
        let paints = laid.as_ref().map_or(&[][..], |(_, paints)| paints);
        Pixels::from_fn(width, rows, |x, row| {
            let at = row as usize * usize::from(width) + x as usize;
            let Some(&(color, water)) = paints.get(at) else {
                return PALETTE[1];
            };
            if water == 0.0 {
                return color;
            }
            let (x, y) = (
                edge + (f64::from(x) + 0.5) * pixel,
                (f64::from(row) + 0.5) * pixel,
            );
            let light = 0.55 * glint(x, y, pixel, seconds);
            let lit = mix(color, GLINT, (water * light) as f32);
            let boat = sail((x, y), pixel, edge, seconds);
            mix(lit, WHITE.1, (water * boat) as f32)
        })
    })
}

/// The lines behind the page, `width` cells across and `height` down: the
/// domes and the tower over the crest of the village, the cliff going down
/// to the sea, and the far side of the caldera, in Braille dots.
pub fn page(width: u16, height: u16, _seconds: f64) -> Braille {
    let mut canvas = Braille::new(width, height);
    if width < 24 || height < 8 {
        return canvas;
    }
    let (wide, high) = (2.0 * f64::from(width), 4.0 * f64::from(height));
    let dot = TALL / high;
    let place = |x: i32, y: i32| {
        (
            MIDDLE + (f64::from(x) + 0.5 - 0.5 * wide) * dot,
            (f64::from(y) + 0.5) * dot,
        )
    };
    let stone = mix(PALETTE[1], WHITE.1, 0.17);
    let blue = mix(PALETTE[1], DOME.1, 0.34);
    let sea = mix(PALETTE[1], SHALLOWS, 0.3);
    let whole = ((0.0, 0.0), (wide, high));
    // What stands in front hides the lines of what lies behind it.
    let front = |at: (f64, f64)| {
        tower(at, dot).is_some() || church(at, dot).is_some() || chapel(&UPPER, at, dot).is_some()
    };
    let land = |(x, y): (f64, f64)| y >= profile(&CREST, x) && x >= shore(y);
    canvas.outline(whole.0, whole.1, |x, y| {
        let at = place(x, y);
        (at.1 < HORIZON && at.1 >= profile(&FAR_SIDE, at.0) && !land(at)).then_some((sea, false))
    });
    canvas.outline(whole.0, whole.1, |x, y| {
        let at = place(x, y);
        (land(at) && !front(at)).then_some((stone, false))
    });
    for y in 0..high as i32 {
        for x in 0..wide as i32 {
            let at = place(x, y);
            // Short ripples on the sea, on every fourth row.
            if y % 4 == 1
                && at.1 > HORIZON + 8.0
                && !land(at)
                && noise(f64::from(x) / 5.0, 60 + y as u64) > 0.78
            {
                canvas.dot(x, y, sea);
            }
        }
    }
    // The walls first, then the domes over them.
    canvas.outline(whole.0, whole.1, |x, y| {
        tower(place(x, y), dot).map(|_| (stone, false))
    });
    canvas.outline(whole.0, whole.1, |x, y| {
        let at = place(x, y);
        (tower(at, dot).is_none() && church(at, dot).is_some()).then_some((stone, false))
    });
    canvas.outline(whole.0, whole.1, |x, y| {
        let at = place(x, y);
        (church(at, dot).is_none() && chapel(&UPPER, at, dot).is_some()).then_some((stone, false))
    });
    for dome in [&BELFRY, &GREAT, &UPPER] {
        canvas.outline(whole.0, whole.1, |x, y| {
            let at = place(x, y);
            let hidden = !dome.ribbed && tower(at, dot).is_some();
            (!hidden && dome.at(at, dot).is_some()).then_some((blue, false))
        });
    }
    canvas
}
