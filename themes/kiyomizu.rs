//! The wooden stage of Kiyomizu in Kyoto over maples in autumn, lit up at
//! night. The great hall glows gold under its roof, and leaves drift down
//! past the lights of the city far off.
//!
//! See it with `yozakura-gallery kiyomizu`. notrium comes with it as one of
//! its own themes.
//!
//! The panorama looks across at the hall at an angle on an autumn night,
//! everything lit from below: the great roof of cypress bark, its ridge
//! rising away to the right; two wings in front of it, their gables toward
//! the viewer and lit gold; the stage between them and along the front of
//! the hall, people at its railing dark against the light within; the
//! frame of pillars and ties the stage stands on, rising out of the maples
//! that glow red and orange below it; a maple on the left, gold, its boughs
//! reaching across the sky; and far off between them, the lights of the
//! city under a clear sky with a few stars. The lines behind the page have
//! the hall on the right and the maple on the left, over a row of maples
//! along the foot.
//!
//! The view is laid out in its own heights, half as wide again as it is
//! tall. The hall is measured across from the screen's right edge, which
//! cuts through it, and drawn as flat shapes, each an outline of points,
//! the nearer in front of the farther. The maple on the left is measured
//! from the screen's left edge: on a wider screen it moves right by half
//! the difference, and the sky between it and the hall opens by the other
//! half. Its leaves and those of the maples below are clumps, each a disc
//! set somewhere in a square of a grid. The view holds still, so it is
//! worked out once for each size of the screen, and each frame only the
//! falling leaves are drawn afresh. Nothing blinks: leaves drift down from
//! the maples.

use std::cell::RefCell;

use ratatui::{layout::Rect, style::Color};
use yozakura_gallery::{
    Braille, Pixels,
    color::{mix, recolor, rgb},
    noise::{hash, noise, noise2},
    shape::{profile, smoothstep},
};

/// What the gallery finds it by.
pub const TAGS: [&str; 5] = ["japan", "kyoto", "night", "autumn", "maple"];

/// Who made it, by their name on GitHub.
pub const AUTHOR: &str = "tunapeanuts";

/// The mark beside the name in notrium's header: four rows of Braille dots,
/// `#` for a dot, two dots to a character.
pub const MARK: [&str; 4] = [
    "......####..",
    "...########.",
    ".##########.",
    ".#.#.#......",
];

/// What each of the stone colours notrium draws its screens in becomes, in
/// the order shadow, nave, apse, mortar, granite, ivory, tawny, gold,
/// slate, sea, sand, rust and rubric: the stone as Kiyomizu has it on an
/// autumn night, a dark ground with the violet of the sky in it, the orange
/// of the maples for the accents, the lit wood for gold, the night's blue
/// and a cool green beside it, and the red of the maples.
pub const PALETTE: [Color; 13] = [
    rgb(12, 12, 28),
    rgb(18, 18, 40),
    rgb(32, 30, 62),
    rgb(72, 62, 102),
    rgb(162, 150, 176),
    rgb(246, 236, 222),
    rgb(240, 150, 76),
    rgb(250, 192, 100),
    rgb(124, 136, 226),
    rgb(124, 194, 168),
    rgb(236, 206, 172),
    rgb(228, 72, 56),
    rgb(244, 122, 92),
];

/// The ui notrium draws its Graph with: the name of a file in `ui/`, such
/// as `"european"` or `"japanese"`.
pub const ARCHITECTURE: &str = "japanese";

// The stone colours themselves. The lines behind the page are drawn in them,
// and `ink` moves each into this place's own.
const SHADOW: Color = rgb(18, 17, 16);
const NAVE: Color = rgb(26, 25, 23);
const APSE: Color = rgb(40, 38, 35);
const MORTAR: Color = rgb(72, 69, 65);
const GRANITE: Color = rgb(146, 141, 133);
const IVORY: Color = rgb(214, 207, 195);
const TAWNY: Color = rgb(178, 165, 146);
const GOLD: Color = rgb(198, 162, 108);
const SLATE: Color = rgb(124, 136, 150);
const SEA: Color = rgb(124, 146, 136);
const SAND: Color = rgb(172, 158, 134);
const RUST: Color = rgb(168, 98, 86);
const RUBRIC: Color = rgb(192, 124, 104);

/// Each stone colour, and what it becomes here.
const INK: [(Color, Color); 13] = [
    (SHADOW, PALETTE[0]),
    (NAVE, PALETTE[1]),
    (APSE, PALETTE[2]),
    (MORTAR, PALETTE[3]),
    (GRANITE, PALETTE[4]),
    (IVORY, PALETTE[5]),
    (TAWNY, PALETTE[6]),
    (GOLD, PALETTE[7]),
    (SLATE, PALETTE[8]),
    (SEA, PALETTE[9]),
    (SAND, PALETTE[10]),
    (RUST, PALETTE[11]),
    (RUBRIC, PALETTE[12]),
];

/// A colour of the lines behind the page as this place has it: a colour
/// between the stone colours keeps most of how far it lies from the
/// nearest.
fn ink(color: Color) -> Color {
    recolor(color, &INK)
}

/// The night sky, deep blue overhead and violet low down.
const ZENITH: Color = rgb(12, 16, 54);
const LOW: Color = rgb(58, 48, 112);
/// The glow of the city on the sky over it.
const GLOW: Color = rgb(104, 72, 112);
const STAR: Color = rgb(222, 226, 250);
/// The far hills beyond the city.
const RIDGE: Color = rgb(26, 24, 60);
/// The city at night, and its lights.
const CITY: Color = rgb(30, 26, 62);
const LIGHTS: [Color; 3] = [rgb(255, 206, 130), rgb(255, 170, 96), rgb(250, 236, 206)];
/// The bark of the roofs, in the dark and where the light reaches it.
const BARK: (Color, Color) = (rgb(50, 30, 26), rgb(170, 94, 42));
/// The timbers of the hall, in shade and in the light.
const WOOD: (Color, Color) = (rgb(84, 38, 18), rgb(255, 198, 96));
/// The boards along the verges and the eaves, lit orange.
const BOARD: Color = rgb(238, 112, 46);
/// The light within the hall, from its back to the lamps.
const WITHIN: (Color, Color) = (rgb(156, 76, 30), rgb(255, 214, 128));
/// The dark among the timbers.
const DEEP: Color = rgb(24, 10, 10);
/// The people on the stage, dark against the light.
const PEOPLE: Color = rgb(44, 28, 32);
/// The maples, red, orange and yellow, each from deep in a tree to in the
/// light.
const MAPLE: [[Color; 3]; 3] = [
    [rgb(72, 10, 16), rgb(206, 38, 28), rgb(255, 112, 70)],
    [rgb(96, 30, 10), rgb(234, 110, 24), rgb(255, 184, 84)],
    [rgb(110, 52, 10), rgb(240, 176, 44), rgb(255, 234, 136)],
];
/// The boughs, lit, and the dark between the leaves.
const BRANCH: Color = rgb(150, 78, 36);
const TWIG: Color = rgb(40, 16, 14);

/// A maple colour of the kind `kind`, from deep in the tree at 0 to in the
/// light at 1.
fn maple(kind: usize, light: f64) -> Color {
    let [deep, middle, lit] = MAPLE[kind.min(2)];
    let light = light.clamp(0.0, 1.0);
    if light < 0.5 {
        mix(deep, middle, (light * 2.0) as f32)
    } else {
        mix(middle, lit, (light * 2.0 - 1.0) as f32)
    }
}

/// Which kind of maple a tree is, by a roll of the dice: red below the
/// first of `odds`, orange below the second, and yellow above it.
fn kind(roll: f64, odds: [f64; 2]) -> usize {
    odds.iter().position(|&odd| roll < odd).unwrap_or(2)
}

/// Whether the point `(x, y)` lies inside the outline `points`.
fn inside(points: &[(f64, f64)], (x, y): (f64, f64)) -> bool {
    let Some(&(mut last)) = points.last() else {
        return false;
    };
    let mut odd = false;
    for &point in points {
        if (point.1 > y) != (last.1 > y)
            && x < last.0 + (y - last.1) * (point.0 - last.0) / (point.1 - last.1)
        {
            odd = !odd;
        }
        last = point;
    }
    odd
}

/// How far the point `(x, y)` lies from the line from `from` to `to`.
fn apart((x, y): (f64, f64), from: (f64, f64), to: (f64, f64)) -> f64 {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let along = (((x - from.0) * dx + (y - from.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (x - from.0 - along * dx).hypot(y - from.1 - along * dy)
}

/// How far the point `(x, y)` lies from the line through `points`.
fn off(points: &[(f64, f64)], at: (f64, f64)) -> f64 {
    points
        .windows(2)
        .map(|pair| apart(at, pair[0], pair[1]))
        .fold(f64::INFINITY, f64::min)
}

/// What stands at a point of the hall and its stage.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    /// The bark of a roof, with how much light reaches it.
    Roof(f64),
    /// The ridge along the top of a roof, catching the light.
    Ridge,
    /// The boards along a gable's verges and along the eaves.
    Board,
    /// A gable toward the viewer, lit gold, with how much light is on it.
    Gable(f64),
    /// The brackets under the great roof's eaves, `true` for one in the
    /// light.
    Bracket(bool),
    /// The rafters under the eaves, `true` for a rafter.
    Rafter(bool),
    /// A post of the hall, dark against the light within.
    Post,
    /// The light within the hall, with how bright it is.
    Within(f64),
    /// Someone on the stage.
    Person,
    /// The railing round the stage, `true` for a rail.
    Rail(bool),
    /// The edge of the stage's floor.
    Floor,
    /// A pillar or a tie of the frame under the stage, with how much light
    /// is on it, `true` for one at the front.
    Frame(f64, bool),
    /// The dark between the frame's timbers, with how much light gets in.
    Gap(f64),
}

impl Part {
    /// Its colour in the view.
    fn color(self) -> Color {
        match self {
            Part::Roof(light) => mix(BARK.0, BARK.1, light as f32),
            Part::Ridge => rgb(206, 160, 104),
            Part::Board => BOARD,
            Part::Gable(light) => mix(rgb(176, 98, 38), WOOD.1, light as f32),
            Part::Bracket(true) => mix(WOOD.0, WOOD.1, 0.85),
            Part::Bracket(false) => mix(WOOD.0, BOARD, 0.5),
            Part::Rafter(true) => mix(WOOD.0, WOOD.1, 0.8),
            Part::Rafter(false) => mix(WOOD.0, BOARD, 0.6),
            Part::Post => mix(WOOD.0, BOARD, 0.25),
            Part::Within(light) => mix(WITHIN.0, WITHIN.1, light as f32),
            Part::Person => PEOPLE,
            Part::Rail(true) => rgb(220, 176, 112),
            Part::Rail(false) => rgb(170, 118, 66),
            Part::Floor => rgb(232, 190, 124),
            Part::Frame(light, true) => mix(WOOD.0, WOOD.1, light as f32),
            Part::Frame(light, false) => mix(DEEP, WOOD.1, (0.5 * light) as f32),
            Part::Gap(light) => mix(DEEP, rgb(132, 62, 18), (0.7 * light) as f32),
        }
    }
}

// The hall is laid out in the view's heights, across from the screen's
// right edge, which cuts through it, and down from the top.

/// The great roof of cypress bark: its outline, its ridge, and the hip that
/// parts the end of it on the left from its front.
const ROOF: [(f64, f64); 10] = [
    (-0.848, 0.367),
    (-0.586, 0.197),
    (-0.25, 0.133),
    (0.0, 0.258),
    (0.0, 0.328),
    (-0.172, 0.273),
    (-0.344, 0.314),
    (-0.484, 0.301),
    (-0.648, 0.434),
    (-0.848, 0.435),
];
const RIDGE_LINE: [(f64, f64); 2] = [(-0.586, 0.197), (-0.25, 0.133)];
const HIP: [(f64, f64); 2] = [(-0.586, 0.197), (-0.645, 0.43)];
/// The brackets under its eaves on the right, between it and the roof of
/// the wing in front.
const BRACKETS: [(f64, f64); 5] = [
    (-0.344, 0.314),
    (-0.172, 0.273),
    (0.0, 0.328),
    (0.0, 0.348),
    (-0.344, 0.32),
];

/// A roof with its gable toward the viewer: its outline, the gable, its
/// apex, the tips its verges come down to, and where its ridge runs back
/// to.
struct Wing {
    outline: &'static [(f64, f64)],
    gable: [(f64, f64); 3],
    apex: (f64, f64),
    tips: [(f64, f64); 2],
    ridge: (f64, f64),
}

/// The two wings in front of the great roof, the stage between them: a
/// small one on the left, and on the right one whose roof runs on along the
/// front of the hall.
const WINGS: [Wing; 2] = [
    Wing {
        outline: &[
            (-0.996, 0.362),
            (-0.848, 0.372),
            (-0.848, 0.439),
            (-1.038, 0.469),
            (-1.052, 0.459),
        ],
        gable: [(-0.996, 0.38), (-1.023, 0.447), (-0.933, 0.442)],
        apex: (-0.996, 0.362),
        tips: [(-1.049, 0.461), (-0.919, 0.444)],
        ridge: (-0.848, 0.372),
    },
    Wing {
        outline: &[
            (-0.484, 0.297),
            (-0.344, 0.316),
            (0.0, 0.344),
            (0.0, 0.395),
            (-0.344, 0.428),
            (-0.648, 0.441),
            (-0.662, 0.427),
        ],
        gable: [(-0.484, 0.316), (-0.588, 0.412), (-0.37, 0.412)],
        apex: (-0.484, 0.297),
        tips: [(-0.659, 0.428), (-0.338, 0.427)],
        ridge: (-0.344, 0.316),
    },
];

/// The eaves along the front, from the left.
const EAVES: [(f64, f64); 7] = [
    (-1.043, 0.467),
    (-0.848, 0.438),
    (-0.847, 0.434),
    (-0.652, 0.434),
    (-0.651, 0.44),
    (-0.344, 0.428),
    (0.0, 0.395),
];
/// The top of the railing and the floor it stands on, from the left: along
/// the front of the stage, and on along the front of the hall.
const RAIL_TOP: [(f64, f64); 4] = [
    (-1.047, 0.547),
    (-0.672, 0.555),
    (-0.671, 0.537),
    (0.0, 0.522),
];
const RAIL_FOOT: [(f64, f64); 4] = [
    (-1.047, 0.582),
    (-0.672, 0.594),
    (-0.671, 0.552),
    (0.0, 0.538),
];
/// Where the front of the stage begins and ends across.
const STAGE: (f64, f64) = (-1.045, -0.672);

/// The hall and its stage at `x` across from the screen's right edge and
/// `y` down, in the view's heights, `pixel` being the size of a pixel: the
/// great roof, the two wings with their gables toward the viewer, the hall
/// lit within under the eaves, people along the railing, and the frame of
/// pillars and ties the stage stands on, all lit from below.
fn hall(x: f64, y: f64, pixel: f64) -> Option<Part> {
    if x < STAGE.0 - 0.02 || x > 0.0 || !(0.1..1.4).contains(&y) {
        return None;
    }
    let at = (x, y);
    let least = pixel.max(0.007);
    let (top, foot) = (profile(&RAIL_TOP, x), profile(&RAIL_FOOT, x));
    // The railing, a rail along its top and its foot and a post every so
    // often.
    if (top..foot).contains(&y) && x >= STAGE.0 {
        if y < top + least || y > foot - least * 0.8 {
            return Some(Part::Rail(true));
        }
        if (x - STAGE.0).rem_euclid((0.034_f64).max(3.0 * pixel)) < least {
            return Some(Part::Rail(false));
        }
    }
    let stage = (STAGE.0..=STAGE.1).contains(&x);
    let edge = foot + (0.013_f64).max(pixel);
    if y >= foot && y < edge {
        return Some(Part::Floor);
    }
    if stage && y >= edge {
        return Some(frame(x, y - edge, pixel));
    }
    // The wings, nearer than the great roof, the boards along their verges
    // and their ridges drawn whole along the edges of their outlines.
    for wing in &WINGS {
        let verge = wing.tips.iter().map(|&tip| apart(at, wing.apex, tip));
        if verge.fold(f64::INFINITY, f64::min) < least * 0.8 {
            return Some(Part::Board);
        }
        if apart(at, wing.apex, wing.ridge) < least * 0.8 {
            return Some(Part::Ridge);
        }
        if !inside(wing.outline, at) {
            continue;
        }
        if inside(&wing.gable, at) {
            // The gable is boarded, which shows on a big screen.
            let board = pixel < 0.012 && ((y / pixel).floor() as i64).rem_euclid(3) == 0;
            let light = 0.55 + 0.4 * smoothstep(wing.apex.1, wing.gable[1].1, y);
            return Some(Part::Gable(if board { 0.8 * light } else { light }));
        }
        return Some(Part::Roof(
            0.2 + 0.6 * smoothstep(wing.apex.1, wing.gable[1].1 + 0.02, y),
        ));
    }
    let eave = profile(&EAVES, x);
    if (y - eave).abs() < least * 0.8 {
        return Some(Part::Board);
    }
    if off(&RIDGE_LINE, at) < least * 0.8 || ornament(at) {
        return Some(Part::Ridge);
    }
    if inside(&ROOF, at) {
        // The end of the roof beyond the hip faces away from the lights.
        let end = x < profile(&[(HIP[0].1, HIP[0].0), (HIP[1].1, HIP[1].0)], y);
        let light = 0.12 + 0.6 * smoothstep(0.14, 0.44, y);
        return Some(Part::Roof(if end { 0.7 * light } else { light }));
    }
    if inside(&BRACKETS, at) {
        return Some(Part::Bracket(
            ((x / pixel.max(0.008)).floor() as i64).rem_euclid(2) == 0,
        ));
    }
    if y < eave || y >= foot || x < EAVES[0].0 {
        return None;
    }
    // Under the eaves: the rafters, then the light within, between posts,
    // and people along the railing, dark against it.
    if y < eave + (0.018_f64).max(pixel) {
        return Some(Part::Rafter(
            ((x / pixel).floor() as i64).rem_euclid(2) == 0,
        ));
    }
    if pixel < 0.016 {
        let place = (x / 0.012).floor() as i64;
        let odds = if stage { 0.4 } else { 0.25 };
        let head = top - 0.028 - 0.012 * hash(place, 1, 82);
        if hash(place, 0, 81) < odds && y > head && (x / 0.012).fract() < 0.6 {
            return Some(Part::Person);
        }
    }
    let bay = ((x - STAGE.0) / 0.043).floor();
    if (x - STAGE.0 - bay * 0.043) < (0.011_f64).max(pixel) {
        return Some(Part::Post);
    }
    let lamp = hash(bay as i64, 0, 83);
    let light = 0.35 + 0.4 * smoothstep(eave, foot, y) + 0.3 * (lamp - 0.5);
    Some(Part::Within(light))
}

/// Whether `at` is on one of the ornaments that stand at the ends of the
/// great roof's ridge, the one on the right the taller.
fn ornament((x, y): (f64, f64)) -> bool {
    let [(left, low), (right, high)] = RIDGE_LINE;
    ((x - right).abs() < 0.01 && (high - 0.02..high + 0.005).contains(&y))
        || ((x - left).abs() < 0.008 && (low - 0.012..low + 0.005).contains(&y))
}

/// The frame under the stage at `x` across and `depth` below its floor, in
/// the view's heights: pillars in rows, tied across at every storey and lit
/// from below, with the rows behind showing through.
fn frame(x: f64, depth: f64, pixel: f64) -> Part {
    let light = 0.55 + 0.45 * smoothstep(0.0, 0.2, depth);
    let (apart, storey) = ((0.037_f64).max(3.0 * pixel), (0.043_f64).max(4.0 * pixel));
    let (width, tie) = ((0.011_f64).max(pixel), (0.009_f64).max(pixel));
    let (k, j) = ((x - STAGE.0) / apart, depth / storey);
    if k.fract() * apart < width || j.fract() * storey < tie {
        return Part::Frame(light, true);
    }
    // The rows behind, half a bay over and their ties a little lower.
    let (k, j) = (k + 0.5, j + 0.35);
    if k.fract() * apart < width * 0.8 || j.fract() * storey < tie {
        return Part::Frame(0.6 * light, false);
    }
    Part::Gap(light)
}

/// How far down the screen what a list may cover begins, in the view's
/// heights: the railing shows above it.
const COVER: f64 = 0.57;
/// Where the city lies, far off between the maples.
const SKYLINE: f64 = 0.52;
/// The top of the maples on the slope below the hall, across from the
/// screen's right edge: low where the frame rises out of them, and close
/// under the railing on the right.
const TREES: [(f64, f64); 16] = [
    (-3.0, 0.625),
    (-1.094, 0.617),
    (-1.062, 0.562),
    (-1.023, 0.574),
    (-1.0, 0.75),
    (-0.938, 0.73),
    (-0.859, 0.781),
    (-0.797, 0.859),
    (-0.73, 0.848),
    (-0.691, 0.703),
    (-0.67, 0.564),
    (-0.641, 0.553),
    (-0.406, 0.55),
    (-0.211, 0.543),
    (-0.078, 0.522),
    (0.0, 0.494),
];
/// The maple on the left: how far across from the screen's left edge its
/// leaves reach at each height, and where the sky opens on its left low
/// down, for the city to show.
const CANOPY: [(f64, f64); 9] = [
    (-1.0, 0.5),
    (0.0, 0.5),
    (0.08, 0.62),
    (0.16, 0.7),
    (0.26, 0.67),
    (0.34, 0.58),
    (0.41, 0.47),
    (0.48, 0.44),
    (2.0, 0.44),
];
const OPENING: [(f64, f64); 5] = [
    (0.0, -1.0),
    (0.42, -1.0),
    (0.45, 0.19),
    (0.56, 0.2),
    (0.59, -1.0),
];
/// The maple's trunk and boughs, lit where the leaves let the light
/// through.
const BOUGHS: [&[(f64, f64)]; 3] = [
    &[
        (0.258, 1.2),
        (0.234, 0.703),
        (0.223, 0.469),
        (0.195, 0.336),
        (0.156, 0.141),
    ],
    &[
        (0.0, 0.094),
        (0.156, 0.141),
        (0.258, 0.195),
        (0.375, 0.168),
        (0.508, 0.148),
        (0.664, 0.168),
    ],
    &[
        (0.195, 0.336),
        (0.258, 0.281),
        (0.367, 0.234),
        (0.484, 0.258),
        (0.609, 0.312),
    ],
];

/// How far inside the maple's leaves the point `tx` across from where it
/// stands and `ty` down lies, in the view's heights: below nothing outside
/// them.
fn within(tx: f64, ty: f64) -> f64 {
    (profile(&CANOPY, ty) - tx).min(tx - profile(&OPENING, ty))
}

/// How far the point `tx` across and `ty` down lies from the maple's trunk
/// and boughs.
fn bough(tx: f64, ty: f64) -> f64 {
    BOUGHS
        .iter()
        .map(|line| off(line, (tx, ty)))
        .fold(f64::INFINITY, f64::min)
}

/// The clump of the maple's leaves at `tx` across from where it stands and
/// `ty` down, in the view's heights, if there is one, clumps being `size`
/// across and `ragged` how far a clump's edge reaches there: how much light
/// is on it, and its kind. The clumps stand one to a square of a grid, the
/// lower in front, close together inside the leaves and thinning out at
/// their edge, except along the boughs; the light comes from below, and
/// the leaves are gold high up and redder low down.
fn clump(tx: f64, ty: f64, size: f64, ragged: f64) -> Option<(f64, usize)> {
    let grid = size * 1.1;
    let (gx, gy) = ((tx / grid).floor() as i64, (ty / grid).floor() as i64);
    let mut nearest: Option<(f64, f64, usize)> = None;
    for cy in gy - 1..=gy + 1 {
        for cx in gx - 1..=gx + 1 {
            let (mx, my) = (
                (cx as f64 + 0.15 + 0.7 * hash(cx, cy, 21)) * grid,
                (cy as f64 + 0.15 + 0.7 * hash(cx, cy, 22)) * grid,
            );
            let odds = smoothstep(-0.03, 0.16, within(mx, my))
                .max(0.8 * smoothstep(0.07, 0.0, bough(mx, my)));
            if hash(cx, cy, 23) >= odds || nearest.is_some_and(|(foot, ..)| foot > my) {
                continue;
            }
            let radius = size * (0.75 + 0.4 * hash(cx, cy, 24));
            let (u, w) = ((tx - mx) / radius, (ty - my) / radius);
            let reach = u * u + w * w;
            if reach > ragged * ragged {
                continue;
            }
            let out = (1.0 - reach).max(0.0).sqrt();
            let low = smoothstep(0.55, 1.1, my);
            let light = (0.45 + 0.3 * out + 0.15 * w - 0.05 * u) * (1.0 - 0.4 * low);
            let odds = if my < 0.55 { [0.1, 0.55] } else { [0.35, 0.85] };
            nearest = Some((my, light, kind(hash(cx, cy, 25), odds)));
        }
    }
    nearest.map(|(_, light, kind)| (light, kind))
}

/// A view laid out: the size and horizon it was laid out for, and the
/// colour of each pixel of it.
type Laid = ((u16, u16, u16), Vec<Color>);

thread_local! {
    /// The view as last laid out: it holds still, and is worked out only
    /// once.
    static LAID: RefCell<Option<Laid>> = const { RefCell::new(None) };
}

/// Everything in the view, laid out for a screen `width` cells across
/// with its foreground beginning a little below `horizon` rows down.
struct View {
    /// Pixels to the view's height, the screen's width in pixels, and how
    /// far right of the screen's left edge the maple on the left stands.
    tall: f64,
    width: f64,
    tree: f64,
    clock: f64,
}

impl View {
    fn new(width: u16, horizon: u16, clock: f64) -> Self {
        let width = f64::from(width);
        // Whatever covers the view's foreground, as a list, begins 17/11
        // of `horizon` down.
        let cover = 2.0 * f64::from(horizon) * 17.0 / 11.0;
        let tall = (cover / COVER).min(width / 1.4).max(8.0);
        // The view is 1.5 times as wide as it is tall; on a wider screen
        // the maple moves right by half the difference, its leaves
        // reaching in from the edge, and the sky between it and the hall
        // opens by the other half.
        Self {
            tall,
            width,
            tree: (width - 1.5 * tall) / 2.0,
            clock,
        }
    }

    /// The nearest thing at the pixel `x` across and `row` down.
    fn lay(&self, x: f64, row: f64) -> Color {
        let (x, y) = (x + 0.5, row + 0.5);
        let pixel = 1.0 / self.tall;
        let (right, b) = ((x - self.width) * pixel, y * pixel);
        self.tree(x, y)
            .or_else(|| self.maples(right, b, x, y))
            .or_else(|| hall(right, b, pixel).map(Part::color))
            .or_else(|| self.city(b, x, y))
            .unwrap_or_else(|| self.sky(x, y))
    }

    /// The maple on the left, nearest of all and gold in the light: dense
    /// on the left and thinning out as its boughs reach across the sky,
    /// the boughs lit between the clumps of leaves, and the sky open on
    /// its left low down.
    fn tree(&self, x: f64, y: f64) -> Option<Color> {
        let pixel = 1.0 / self.tall;
        let x = x - self.tree;
        let (tx, ty) = (x * pixel, y * pixel);
        if tx > 0.8 {
            return None;
        }
        let ragged = 0.78 + 0.3 * noise2(x / 1.2, y / 1.2, 26);
        let fine = noise2(x / 1.3, y / 1.3, 27);
        if let Some((light, kind)) = clump(tx, ty, (0.04_f64).max(2.5 * pixel), ragged) {
            return Some(maple(kind, light + 0.2 * fine));
        }
        if bough(tx, ty) < (0.006_f64).max(0.6 * pixel) {
            return Some(BRANCH);
        }
        (within(tx, ty) > 0.08).then(|| mix(TWIG, MAPLE[1][0], (0.5 + 0.3 * fine) as f32))
    }

    /// The maples on the slope below the hall, at `right` across from the
    /// screen's right edge and `b` down: crowns of red and orange, the
    /// nearer in front of the farther, each lit from below and deeper in
    /// its own shade, darker down in front of the frame, and the twigs dark
    /// in the gaps between.
    fn maples(&self, right: f64, b: f64, x: f64, y: f64) -> Option<Color> {
        let top = profile(&TREES, right);
        let size = (0.05 * self.tall).max(3.0);
        if b < top - 1.3 * size / self.tall {
            return None;
        }
        // The crowns stand one to a square of a grid, each somewhere in its
        // square, and none reaches past the squares beside its own.
        let grid = size * 1.15;
        let (gx, gy) = ((x / grid).floor() as i64, (y / grid).floor() as i64);
        let ragged = 0.8 + 0.2 * noise2(x / 1.3, y / 1.3, 16);
        let mut nearest: Option<(f64, f64, usize)> = None;
        for cy in gy - 1..=gy + 1 {
            for cx in gx - 1..=gx + 1 {
                let middle = (
                    (cx as f64 + 0.15 + 0.7 * hash(cx, cy, 13)) * grid,
                    (cy as f64 + 0.15 + 0.7 * hash(cx, cy, 14)) * grid,
                );
                if nearest.is_some_and(|(foot, ..)| foot > middle.1) {
                    continue;
                }
                let (across, down) = ((middle.0 - self.width) / self.tall, middle.1 / self.tall);
                let crest = profile(&TREES, across);
                if down < crest {
                    continue;
                }
                let radius = size * (0.8 + 0.3 * hash(cx, cy, 15));
                let (u, w) = ((x - middle.0) / radius, (y - middle.1) / radius);
                let reach = u * u + w * w;
                if reach > ragged * ragged {
                    continue;
                }
                let out = (1.0 - reach).max(0.0).sqrt();
                // The lights stand among the trees, so the crowns are
                // brightest near the top; those down in front of the frame
                // are darker.
                let front = 0.4 + 0.6 * smoothstep(-0.5, -0.8, across);
                let deep = smoothstep(0.15, 0.55, down - crest) * front;
                let lit = (0.8 + 0.3 * hash(cx, cy, 20)) * (1.0 - 0.7 * deep);
                let light = (0.25 + 0.2 * w - 0.1 * u + 0.4 * out) * lit;
                nearest = Some((middle.1, light, kind(hash(cx, cy, 17), [0.55, 0.9])));
            }
        }
        let fine = noise2(x / 1.4, y / 1.4, 18);
        match nearest {
            Some((_, light, kind)) => {
                // Leaves of the next colour among them here and there.
                let kind = if noise2(x / 2.0, y / 2.0, 19) > 0.74 && kind < 2 {
                    kind + 1
                } else {
                    kind
                };
                Some(maple(kind, light + 0.15 * fine))
            }
            None if b > top + 0.02 => Some(mix(TWIG, MAPLE[0][0], (0.25 * fine) as f32)),
            None => None,
        }
    }

    /// The city far off: the hills beyond it, and its lights lying close
    /// together along its streets, dimmer the farther off they are.
    fn city(&self, b: f64, x: f64, y: f64) -> Option<Color> {
        let a = x / self.tall;
        let ridge = SKYLINE - 0.02 - 0.025 * noise(a * 3.0, 51) - 0.012 * noise(a * 11.0, 52);
        if b < ridge {
            return None;
        }
        if b < SKYLINE {
            return Some(mix(
                RIDGE,
                LOW,
                (0.15 * noise2(x / 3.0, y / 2.0, 53)) as f32,
            ));
        }
        let far = smoothstep(SKYLINE + 0.1, SKYLINE, b);
        let (column, line) = (x.floor() as i64, y.floor() as i64);
        let ground = mix(CITY, GLOW, (0.35 * far) as f32);
        let street = noise(x / 4.0 + 7.3 * line as f64, 56);
        let roll = hash(column, line, 54);
        if roll < (0.05 + 0.12 * far) * (0.4 + 1.2 * street) {
            let light = LIGHTS[(hash(column, line, 55) * 2.4) as usize % 3];
            return Some(mix(light, ground, (0.15 + 0.35 * far) as f32));
        }
        Some(ground)
    }

    /// The clear sky, deep blue overhead and violet low down, the city's
    /// glow low on it, and a few stars.
    fn sky(&self, x: f64, y: f64) -> Color {
        let b = y / self.tall;
        let sky = mix(ZENITH, LOW, (b / SKYLINE).clamp(0.0, 1.0).powf(1.3) as f32);
        let sky = mix(sky, GLOW, (0.5 * smoothstep(0.3, SKYLINE, b)) as f32);
        let (column, line) = (x.floor() as i64, y.floor() as i64);
        if hash(column, line, 63) < 0.004 * smoothstep(0.42, 0.15, b) {
            return mix(sky, STAR, (0.35 + 0.55 * hash(column, line, 64)) as f32);
        }
        sky
    }

    /// Leaves drifting down, a pixel each, over `pixels`: from the maple on
    /// the left, and over the maples on the slope.
    fn leaves(&self, pixels: &mut Pixels) {
        let (wide, high) = (f64::from(pixels.width()), f64::from(pixels.rows()));
        let t = self.clock;
        let slope = (0.55 * self.tall).min(high);
        let reach = (0.6 * self.tall + self.tree).clamp(0.0, wide);
        let falls = [
            // Under the maple on the left, from high in it to the foot.
            (
                0.0,
                reach + 12.0,
                0.1 * self.tall,
                (reach * high / 200.0).ceil(),
                [0.1, 0.55],
            ),
            // Over the maples on the slope, from their tops down.
            (
                -12.0,
                wide + 12.0,
                slope,
                (wide * (high - slope) / 700.0).ceil(),
                [0.55, 0.9],
            ),
        ];
        for (set, &(from, to, top, count, odds)) in falls.iter().enumerate() {
            let (across, fall) = (to - from, high - top);
            if fall <= 0.0 {
                continue;
            }
            for i in 0..count as i64 {
                let roll = |k: i64| hash(i, k, 71 + set as u64);
                let down = 0.8 + 0.8 * roll(0);
                let wind = 0.3 + 0.5 * roll(1);
                let y = top + (roll(2) * fall + t * down).rem_euclid(fall);
                let sway = 2.0 * (t * (0.4 + 0.4 * roll(4)) + roll(5) * 6.3).sin();
                let x = from + (roll(3) * across + t * wind).rem_euclid(across) + sway;
                if x < 0.0 || x >= wide {
                    continue;
                }
                let color = maple(kind(roll(6), odds), 0.6 + 0.4 * roll(7));
                pixels.blend(x.floor() as i32, y.floor() as i32, color, 0.9);
            }
        }
    }
}

/// The view of the stage, `width` pixels across and `rows` down, two to a
/// cell, its foreground beginning a little below `horizon` pixels down, at
/// `seconds` on the clock.
pub fn panorama(width: u16, rows: u16, horizon: u16, seconds: f64) -> Pixels {
    let area = Rect::new(0, 0, width, rows / 2);
    if area.width < 24 || area.height < 6 {
        return Pixels::new(width, rows, PALETTE[1]);
    }
    let horizon = (horizon / 2).min(area.height - 1);
    let view = View::new(area.width, horizon, seconds);
    let (width, rows) = (usize::from(area.width), 2 * usize::from(area.height));
    let key = (area.width, area.height, horizon);
    let colors: Vec<Color> = LAID.with_borrow_mut(|laid| {
        if laid.as_ref().is_none_or(|(at, _)| *at != key) {
            let colors = (0..rows * width)
                .map(|i| view.lay((i % width) as f64, (i / width) as f64))
                .collect();
            *laid = Some((key, colors));
        }
        laid.as_ref()
            .map(|(_, colors)| colors.clone())
            .unwrap_or_default()
    });
    if colors.len() < rows * width {
        return Pixels::new(area.width, 2 * area.height, PALETTE[1]);
    }
    let mut pixels = Pixels::from_fn(area.width, 2 * area.height, |x, row| {
        colors[row as usize * width + x as usize]
    });
    view.leaves(&mut pixels);
    pixels
}

/// The lines behind the page, `width` cells across and `height` down: the
/// hall on the right, its frame standing among the maples along the foot,
/// and the maple on the left, its clumps of leaves drawn as their outline
/// in Braille dots and the rest in lines.
pub fn page(width: u16, height: u16, _seconds: f64) -> Braille {
    let area = Rect::new(0, 0, width, height);
    if area.width < 24 || area.height < 8 {
        return Braille::new(width, height);
    }
    let (wide, high) = (2.0 * f64::from(area.width), 4.0 * f64::from(area.height));
    let mut canvas = Braille::new(area.width, area.height);
    // The maples along the foot: crowns in a row, rising and falling.
    let crown = (high * 0.05).max(5.0);
    let treetop = |x: i32| {
        let x = f64::from(x) + 0.5;
        let at = (x / crown).floor();
        let across = 2.0 * (x / crown - at) - 1.0;
        let rise = (1.0 - across * across).max(0.0).sqrt();
        high - crown * (1.0 + 0.8 * noise(x / (4.0 * crown), 93) + 0.4 * hash(at as i64, 0, 94))
            - 0.5 * crown * rise
    };
    let red = ink(mix(NAVE, RUST, 0.36));
    canvas.outline((0.0, high * 0.6), (wide, high), |x, y| {
        let inside = f64::from(y) + 0.5 >= treetop(x);
        let leaf = hash(i64::from(x), i64::from(y), 95) < 0.05;
        inside.then_some((red, leaf))
    });
    // The hall on the right, the top of its frame showing above the
    // maples, drawn line by line.
    let base = high - 2.0 * crown;
    let size = (base * 0.95 / 0.6).min(wide * 0.62 / -STAGE.0);
    let (right, top) = (wide - 2.0, base - 0.68 * size);
    let dot = |(x, y): (f64, f64)| ((right + x * size) as i32, (top + y * size) as i32);
    let mut lines = |points: &[(f64, f64)], color: Color| {
        for pair in points.windows(2) {
            canvas.line(dot(pair[0]), dot(pair[1]), color);
        }
    };
    let (roof, hall_line, timber) = (
        ink(mix(NAVE, GRANITE, 0.26)),
        ink(mix(NAVE, GOLD, 0.3)),
        ink(mix(NAVE, GOLD, 0.2)),
    );
    lines(&ROOF[..4], roof);
    lines(&HIP, roof);
    lines(&BRACKETS[..3], roof);
    for wing in &WINGS {
        let mut outline = wing.outline.to_vec();
        outline.extend(wing.outline.first());
        lines(&outline, roof);
        let [apex, left, right] = wing.gable;
        lines(&[apex, left, right, apex], hall_line);
    }
    lines(&EAVES, hall_line);
    lines(&RAIL_TOP, hall_line);
    lines(&RAIL_FOOT, hall_line);
    // Every other post of the hall, under the eaves.
    let mut x = STAGE.0;
    while x < 0.0 {
        lines(
            &[(x, profile(&EAVES, x)), (x, profile(&RAIL_TOP, x))],
            timber,
        );
        x += 0.086;
    }
    // The frame, a line to each pillar and tie, down to the maples.
    let (from, to) = (dot((STAGE.0, 0.0)).0, dot((STAGE.1, 0.0)).0);
    let floor = dot((0.0, profile(&RAIL_FOOT, STAGE.0) + 0.013)).1 + 1;
    let (apart, storey) = ((0.037 * size).max(4.0), (0.043 * size).max(5.0));
    for x in from..=to {
        let pillar = (f64::from(x - from) % apart) < 1.0;
        for y in floor..treetop(x).floor() as i32 {
            if pillar || (f64::from(y - floor) % storey) < 1.0 {
                canvas.dot(x, y, timber);
            }
        }
    }
    // The maple on the left: its clumps of leaves, and its trunk and boughs
    // among them.
    let gold = ink(mix(NAVE, GOLD, 0.28));
    let leaf = 0.05;
    canvas.outline((0.0, 0.0), (0.8 * size, high), |x, y| {
        let (tx, ty) = ((f64::from(x) + 0.5) / size, (f64::from(y) + 0.5) / size);
        clump(tx, ty, leaf, 1.0).map(|_| (gold, false))
    });
    canvas
}
