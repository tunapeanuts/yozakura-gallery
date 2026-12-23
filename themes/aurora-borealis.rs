//! The northern lights over a fishing village by a fjord on a winter
//! night. Green curtains of light fold and hang across a sky full of
//! stars, over mountains deep in snow; the windows and lamps of the
//! village glow warm on the snow, and the still water holds the lights.
//!
//! See it with `yozakura-gallery aurora-borealis`, and take it into
//! notrium with `notrium --add-theme aurora-borealis`.
//!
//! The panorama looks across the fjord at night. The sky is dark blue and
//! full of stars, and the aurora fills most of it in three curtains: two rise
//! from a bright fold low over the mountains on the left, one climbing
//! into the dark toward the top left and the other to the right, where it
//! joins a long arc across the sky. Each rises in rays from a bright lower
//! edge and fades through green and teal to a faint violet, and the dark
//! between the two on the left is faintly violet too. Low under them, dim
//! in the dark, a range of snow-covered mountains runs along the far shore,
//! with a sharp peak near the middle, its steep face to the left dark with
//! rock. The water below is dark, with the aurora in it, and along the foot
//! of the view on the right the village stands low on its snowy shore: red,
//! white, ochre and cream houses with snow on their roofs and lit windows,
//! lamps along a road that glows warm, a red house on posts at the water's
//! edge in front, and bare birches in the snow. The lines behind the page
//! are the range along the foot and the curtains over it, rays rising from
//! their edges.
//!
//! The view is laid out in its own heights, across from the middle of the
//! screen, near which the peak stands; a wider screen shows more of the
//! range, the sky and the village on either side. Each curtain of the
//! aurora is the line of its lower edge across the sky: its light is
//! sharpest at the edge, rises from it in rays, and fades upward. The view
//! holds still but for the sky and the water, so it is worked out once for
//! each size of the screen, and each frame only the aurora and the water
//! that mirrors it are drawn afresh. Nothing blinks: the curtains sway and
//! their rays drift slowly, and the water shimmers.

use std::cell::RefCell;

use ratatui::{layout::Rect, style::Color};
use yozakura_gallery::{
    Braille, Pixels,
    color::{mix, rgb},
    noise::{hash, noise, noise2},
    shape::{profile, smoothstep},
};

/// What the gallery finds it by.
pub const TAGS: [&str; 6] = ["night", "winter", "aurora", "mountain", "sea", "village"];

/// The mark beside the name in notrium's header: four rows of Braille dots,
/// `#` for a dot, two dots to a character.
pub const MARK: [&str; 4] = [
    "###.....####",
    "...#####....",
    ".....#......",
    "...#####.###",
];

/// What each of the stone colours notrium draws its screens in becomes, in
/// the order shadow, nave, apse, mortar, granite, ivory, tawny, gold,
/// slate, sea, sand, rust and rubric: the stone as the fjord has it on a
/// winter night, a dark blue ground, the snow for the light stone, the
/// aurora's green for the accents, the lamps for gold, the night's blue and
/// the teal of the aurora beside it, and the red of the houses.
pub const PALETTE: [Color; 13] = [
    rgb(4, 8, 18),
    rgb(8, 14, 28),
    rgb(18, 30, 48),
    rgb(46, 66, 92),
    rgb(146, 162, 186),
    rgb(230, 238, 246),
    rgb(120, 236, 150),
    rgb(255, 196, 110),
    rgb(110, 146, 206),
    rgb(70, 196, 168),
    rgb(212, 214, 206),
    rgb(178, 48, 46),
    rgb(226, 112, 104),
];

/// The ui notrium draws its Graph with: the name of a file in `ui/`, such
/// as `"european"` or `"japanese"`.
pub const ARCHITECTURE: &str = "european";

/// The night sky, dark blue overhead and a little green low down.
const ZENITH: Color = rgb(4, 8, 24);
const LOW: Color = rgb(8, 30, 42);
const STAR: Color = rgb(226, 232, 250);
/// The aurora, from its bright lower edge up through green and teal to the
/// faint violet at its top.
const AURORA: [Color; 4] = [
    rgb(196, 255, 120),
    rgb(46, 232, 120),
    rgb(14, 134, 112),
    rgb(84, 40, 132),
];
/// Snow in the shade and in the light, and rock showing through it.
const SNOW: (Color, Color) = (rgb(92, 110, 146), rgb(206, 220, 238));
const ROCK: Color = rgb(22, 26, 38);
/// The haze that the far ends of the range fade into.
const HAZE: Color = rgb(56, 76, 98);
/// The water of the fjord, under the far shore and close by.
const WATER: (Color, Color) = (rgb(6, 26, 32), rgb(2, 10, 16));
/// Lamplight, the lamps themselves, and lit and dark windows.
const LAMP: Color = rgb(255, 190, 104);
const BULB: Color = rgb(255, 240, 200);
const WINDOW: Color = rgb(255, 210, 132);
const DARK: Color = rgb(26, 22, 30);
/// The walls of the houses at night, red, white, ochre and cream, and the
/// white boards at the corners of the red ones.
const WALLS: [Color; 4] = [
    rgb(132, 30, 32),
    rgb(176, 178, 186),
    rgb(130, 90, 50),
    rgb(196, 178, 132),
];
const TRIM: Color = rgb(196, 194, 192);
/// The bare birches, the posts of the lamps and the posts under the house
/// on the water.
const TWIG: Color = rgb(36, 30, 34);

/// `color` with `amount` of `light` added to it, as light falls on it.
fn add(color: Color, light: Color, amount: f64) -> Color {
    let (Color::Rgb(r, g, b), Color::Rgb(lr, lg, lb)) = (color, light) else {
        return color;
    };
    let channel = |c: u8, l: u8| {
        (f64::from(c) + amount * f64::from(l))
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color::Rgb(channel(r, lr), channel(g, lg), channel(b, lb))
}

/// How far the point `(x, y)` lies from the line from `from` to `to`.
fn apart((x, y): (f64, f64), from: (f64, f64), to: (f64, f64)) -> f64 {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let along = (((x - from.0) * dx + (y - from.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (x - from.0 - along * dx).hypot(y - from.1 - along * dy)
}

/// How far down the view whatever covers its foreground begins, as a share
/// of the view's height: most of the aurora stands above it, as the aurora
/// is what the view is of, and the mountains and the village lie low below.
const COVER: f64 = 0.52;
/// How far down the view the water meets the far shore, at the foot of the
/// mountains.
const SHORE: f64 = 0.84;

/// The peaks of the range along the far shore, front to back: how far
/// across from the middle of the screen, in the view's heights, how high
/// above the water, and how far its foot reaches to the left and to the
/// right. The sharp peak near the middle stands in front.
const PEAKS: [(f64, f64, f64, f64); 26] = [
    (-0.037, 0.136, 0.1, 0.16),
    (0.1, 0.086, 0.14, 0.14),
    (0.24, 0.082, 0.13, 0.14),
    (-0.13, 0.052, 0.09, 0.08),
    (-0.25, 0.051, 0.1, 0.09),
    (-0.33, 0.062, 0.1, 0.1),
    (-0.48, 0.063, 0.12, 0.1),
    (-0.62, 0.063, 0.1, 0.12),
    (-0.695, 0.082, 0.12, 0.1),
    (-0.82, 0.068, 0.12, 0.12),
    (-0.93, 0.054, 0.1, 0.13),
    (0.36, 0.059, 0.12, 0.12),
    (0.45, 0.054, 0.12, 0.12),
    (0.6, 0.072, 0.13, 0.13),
    (0.7, 0.099, 0.17, 0.15),
    (0.86, 0.126, 0.28, 0.22),
    (1.05, 0.095, 0.18, 0.16),
    (1.25, 0.072, 0.16, 0.18),
    (1.45, 0.09, 0.18, 0.16),
    (1.7, 0.068, 0.16, 0.16),
    (1.95, 0.086, 0.18, 0.18),
    (-1.1, 0.072, 0.16, 0.16),
    (-1.3, 0.059, 0.16, 0.16),
    (-1.5, 0.082, 0.18, 0.16),
    (-1.75, 0.068, 0.16, 0.18),
    (-2.0, 0.086, 0.18, 0.16),
];

/// The low foot of the range between its peaks, above the water.
const FOOT: f64 = 0.012;

/// How high the peak `(middle, high, left, right)` stands above the water at
/// `u` across: rising from its foot on either side, steeper toward its top,
/// its faces broken up a little.
fn tent((middle, high, left, right): (f64, f64, f64, f64), u: f64) -> f64 {
    let reach = if u < middle { left } else { right };
    let from_top = ((u - middle).abs() / reach).min(1.0);
    high * (1.0 - from_top).powf(1.25) * (0.9 + 0.1 * noise(u * 50.0, 11))
}

/// How far down the ridge of the range lies at `u` across: the highest of
/// its peaks there, or its low foot between them.
fn ridge(u: f64) -> f64 {
    let height = PEAKS
        .iter()
        .map(|&peak| tent(peak, u))
        .fold(FOOT * (0.7 + 0.6 * noise(u * 20.0, 12)), f64::max);
    SHORE - height
}

/// A curtain of the aurora.
struct Curtain {
    /// Its lower edge across the sky: how far across, and how far down.
    edge: &'static [(f64, f64)],
    /// How bright it is at its left end and at its right; it fades in at
    /// both.
    bright: (f64, f64),
    /// How far its light rises above its edge.
    rise: f64,
    /// How bright the line of its edge is, and the light above it.
    edge_light: f64,
    body: f64,
    salt: u64,
}

/// The aurora: a curtain climbing from a fold low over the mountains on the
/// left into the dark toward the top left, another climbing from the fold
/// to the right, and the long arc it joins across the right of the sky.
const CURTAINS: [Curtain; 3] = [
    Curtain {
        edge: &[
            (-1.4, -0.37),
            (-1.05, -0.148),
            (-0.85, 0.0),
            (-0.7, 0.136),
            (-0.58, 0.272),
            (-0.47, 0.408),
            (-0.38, 0.543),
            (-0.3, 0.679),
            (-0.22, 0.815),
        ],
        bright: (0.6, 1.359),
        rise: 0.57,
        edge_light: 0.45,
        body: 1.0,
        salt: 1,
    },
    Curtain {
        edge: &[
            (-0.46, 0.889),
            (-0.32, 0.79),
            (-0.21, 0.655),
            (-0.13, 0.556),
            (-0.06, 0.494),
            (0.02, 0.475),
        ],
        bright: (1.2, 1.112),
        rise: 0.32,
        edge_light: 1.0,
        body: 0.9,
        salt: 2,
    },
    Curtain {
        edge: &[
            (-0.1, 0.618),
            (0.0, 0.574),
            (0.1, 0.556),
            (0.25, 0.543),
            (0.45, 0.537),
            (0.7, 0.543),
            (1.0, 0.55),
            (1.5, 0.556),
            (2.4, 0.562),
        ],
        bright: (1.05, 1.05),
        rise: 0.57,
        edge_light: 1.0,
        body: 0.9,
        salt: 3,
    },
];

impl Curtain {
    /// How much light the curtain gives at `u` across and `b` down, with
    /// `pixel` one pixel in the view's heights, at `clock`; and how far up
    /// its rise that is, from 0 at the edge to 1 at its top, or how far
    /// down its glow below the edge, as less than 0.
    fn at(&self, u: f64, b: f64, pixel: f64, clock: f64) -> Option<(f64, f64)> {
        let (Some(&(from, _)), Some(&(to, _))) = (self.edge.first(), self.edge.last()) else {
            return None;
        };
        if u <= from || u >= to {
            return None;
        }
        let salt = self.salt * 10;
        // The edge sways slowly up and down.
        let sway = 0.006 * (clock * 0.13 + u * 6.0 + self.salt as f64).sin()
            + 0.012 * (noise(u * 4.0 + clock * 0.015, salt) - 0.5);
        let above = profile(self.edge, u) + sway - b;
        if !(-0.2..self.rise).contains(&above) {
            return None;
        }
        let along = (u - from) / (to - from);
        let strength = (self.bright.0 + (self.bright.1 - self.bright.0) * along)
            * smoothstep(from, from + 0.1, u)
            * smoothstep(to, to - 0.1, u)
            * (0.75 + 0.5 * noise(u * 3.0 - clock * 0.02, salt + 1));
        // Rays: streaks up from the edge, a few pixels apart, drifting
        // along it.
        let across = u / pixel;
        let rays = 0.55 * noise(across / 2.2 + clock * 0.1, salt + 2)
            + 0.45 * noise(across / 6.0 - clock * 0.04, salt + 3);
        if above < 0.0 {
            // A sharp lower edge, and a soft glow below it.
            let under = -above;
            let glow = 0.32 * (1.0 - smoothstep(0.0, 0.14, under)).powf(1.5);
            let line = (-under / (0.004_f64).max(1.2 * pixel)).exp();
            let light = self.edge_light * line * (0.6 + 0.5 * rays) + glow;
            return Some((strength * light, -under / 0.14));
        }
        let up = above / self.rise;
        let body = 1.0 - smoothstep(0.3, 1.0, up);
        let line = (-above / 0.03).exp();
        let light = (self.body * body + self.edge_light * line) * (0.4 + 0.8 * rays);
        Some((strength * light, up))
    }
}

/// The colour of the aurora `up` of the way up its rise: yellow-green at
/// its edge, then green, teal, and violet at its top; and below its edge,
/// where `up` is less than 0, the green of its glow.
fn hue(up: f64) -> Color {
    if up < 0.0 {
        return mix(AURORA[1], AURORA[2], (-up).min(1.0) as f32);
    }
    let up = up.min(1.0);
    if up < 0.1 {
        mix(AURORA[0], AURORA[1], (up / 0.1) as f32)
    } else if up < 0.55 {
        mix(AURORA[1], AURORA[2], ((up - 0.1) / 0.45) as f32)
    } else {
        mix(AURORA[2], AURORA[3], ((up - 0.55) / 0.45) as f32)
    }
}

/// The top of the shore the village stands on, across: a low spit of rock
/// on the left, and the ground rising a little to the right.
const LAND: [(f64, f64); 8] = [
    (-0.3, 0.912),
    (-0.27, 0.911),
    (-0.08, 0.912),
    (-0.06, 0.918),
    (0.2, 0.918),
    (0.5, 0.917),
    (0.8, 0.913),
    (2.0, 0.911),
];

/// The water's edge along the near shore, going down: how far down, and
/// how far across. The spit reaches out at the top, a snowy point below it,
/// and the shore runs in under the house on posts.
const EDGE: [(f64, f64); 13] = [
    (0.911, -0.293),
    (0.921, -0.29),
    (0.923, -0.183),
    (0.934, -0.2),
    (0.945, -0.09),
    (0.949, 0.12),
    (0.956, 0.2),
    (0.964, 0.17),
    (0.971, 0.12),
    (0.987, 0.1),
    (1.007, 0.08),
    (1.087, 0.16),
    (1.206, 0.3),
];

/// The road through the village, lit by its lamps: across, and how far
/// down.
const ROAD: [(f64, f64); 6] = [
    (0.33, 0.938),
    (0.5, 0.942),
    (0.7, 0.95),
    (0.915, 0.964),
    (1.3, 0.979),
    (2.4, 0.997),
];

/// Rocks in the water, a snowy islet in front and two small ones, one under
/// the house on posts: the middle, and half how wide and how tall.
const ROCKS: [(f64, f64, f64, f64); 3] = [
    (-0.28, 0.993, 0.086, 0.017),
    (-0.35, 0.917, 0.01, 0.004),
    (0.24, 0.965, 0.032, 0.008),
];

/// Which way a house's roof lies.
#[derive(Clone, Copy)]
enum Roof {
    /// Its gable toward the viewer.
    Gable,
    /// Its long side toward the viewer, the ends hipped back.
    Long,
}

/// A house: its walls from `left` to `right` across, standing on `base`
/// and `wall` tall, under a roof `roof` tall; `walls` names its colour in
/// `WALLS`.
#[derive(Clone, Copy)]
struct House {
    left: f64,
    right: f64,
    base: f64,
    wall: f64,
    roof: f64,
    kind: Roof,
    walls: usize,
}

/// The red house on posts at the water's edge, nearest of the houses: a
/// small gable in front of a larger one.
const NEAR: [House; 2] = [
    House {
        left: 0.204,
        right: 0.238,
        base: 0.949,
        wall: 0.017,
        roof: 0.012,
        kind: Roof::Gable,
        walls: 0,
    },
    House {
        left: 0.24,
        right: 0.286,
        base: 0.952,
        wall: 0.021,
        roof: 0.017,
        kind: Roof::Gable,
        walls: 0,
    },
];

/// The village behind it, nearest first.
const VILLAGE: [House; 8] = [
    House {
        left: -0.06,
        right: -0.018,
        base: 0.92,
        wall: 0.012,
        roof: 0.008,
        kind: Roof::Long,
        walls: 0,
    },
    House {
        left: 0.618,
        right: 0.671,
        base: 0.92,
        wall: 0.014,
        roof: 0.009,
        kind: Roof::Long,
        walls: 0,
    },
    House {
        left: 0.103,
        right: 0.135,
        base: 0.919,
        wall: 0.018,
        roof: 0.012,
        kind: Roof::Gable,
        walls: 1,
    },
    House {
        left: 0.47,
        right: 0.5,
        base: 0.918,
        wall: 0.012,
        roof: 0.009,
        kind: Roof::Gable,
        walls: 1,
    },
    House {
        left: 0.224,
        right: 0.264,
        base: 0.918,
        wall: 0.016,
        roof: 0.008,
        kind: Roof::Long,
        walls: 2,
    },
    House {
        left: 0.057,
        right: 0.077,
        base: 0.918,
        wall: 0.01,
        roof: 0.007,
        kind: Roof::Gable,
        walls: 3,
    },
    House {
        left: 0.535,
        right: 0.594,
        base: 0.916,
        wall: 0.018,
        roof: 0.012,
        kind: Roof::Long,
        walls: 0,
    },
    House {
        left: 0.287,
        right: 0.326,
        base: 0.915,
        wall: 0.017,
        roof: 0.012,
        kind: Roof::Gable,
        walls: 3,
    },
];

/// The lamps of the village, each its lamp's place: across, and how far
/// down.
const LAMPS: [(f64, f64); 6] = [
    (0.046, 0.901),
    (0.172, 0.903),
    (0.205, 0.903),
    (0.42, 0.902),
    (0.47, 0.915),
    (0.805, 0.915),
];

/// The bare birches in the snow: across, where each stands, and how tall.
const BIRCHES: [(f64, f64, f64); 5] = [
    (0.6, 0.993, 0.101),
    (0.73, 0.995, 0.076),
    (0.81, 0.991, 0.096),
    (0.43, 0.943, 0.038),
    (0.5, 0.941, 0.034),
];

impl House {
    /// What the house shows at `u` across and `b` down, with `pixel` one
    /// pixel in the view's heights; `salt` picks which windows are lit.
    fn at(&self, u: f64, b: f64, pixel: f64, salt: u64) -> Option<Color> {
        let eaves = self.base - self.wall;
        // The eaves reach out a little past the walls.
        let over = (0.15 * self.roof).max(0.5 * pixel);
        if u < self.left - over || u > self.right + over || b > self.base {
            return None;
        }
        if b < eaves {
            // The roof, deep in snow, its eaves a little darker.
            let up = (eaves - b) / self.roof;
            if up > 1.0 {
                return None;
            }
            let inside = match self.kind {
                Roof::Gable => {
                    let middle = 0.5 * (self.left + self.right);
                    let half = 0.5 * (self.right - self.left) + over;
                    (u - middle).abs() <= half * (1.0 - up)
                }
                Roof::Long => {
                    let slant = up * 0.7 * self.roof;
                    u >= self.left - over + slant && u <= self.right + over - slant
                }
            };
            let eave = eaves - b < pixel;
            return inside.then(|| {
                mix(
                    SNOW.0,
                    SNOW.1,
                    if eave { 0.4 } else { (0.65 + 0.3 * up) as f32 },
                )
            });
        }
        if u < self.left || u > self.right {
            return None;
        }
        let (column, row) = (
            ((u - self.left) / pixel).floor(),
            ((b - eaves) / pixel).floor(),
        );
        let (across, high) = (
            ((self.right - self.left) / pixel).round(),
            (self.wall / pixel).round(),
        );
        // A row of windows a little above the middle of the wall: one on a
        // small house, two or three on a larger one, wider when there is
        // room, most of them lit.
        let window_row = high >= 2.0 && {
            let middle = (0.4 * high).floor();
            row == middle || (high >= 8.0 && row == middle + 1.0)
        };
        if window_row && across >= 3.0 {
            let windows = if across < 7.0 {
                1.0
            } else if across < 14.0 {
                2.0
            } else {
                3.0
            };
            let wide = if across < 10.0 { 1.0 } else { 2.0 };
            let k = ((column + 0.5) / across * windows).floor();
            let middle = (k + 0.5) / windows * across;
            if (column + 0.5 - middle).abs() < 0.5 * wide + 0.01 {
                let lit = hash(k as i64, 0, salt) < 0.75;
                return Some(if lit { WINDOW } else { DARK });
            }
        }
        if self.walls == 0 && across >= 6.0 && (column < 1.0 || column > across - 2.0) {
            return Some(TRIM);
        }
        let wall = WALLS[self.walls.min(WALLS.len() - 1)];
        Some(mix(wall, DARK, (0.3 * (row + 0.5) / high.max(1.0)) as f32))
    }
}

/// What a bare birch shows at `u` across and `b` down, with `pixel` one
/// pixel in the view's heights: its trunk, and thin boughs reaching up and
/// out from it, fewer and shorter toward its top; `(tu, base, tall)` is
/// where it stands and how tall it is.
fn birch(
    u: f64,
    b: f64,
    pixel: f64,
    (tu, base, tall): (f64, f64, f64),
    salt: u64,
) -> Option<Color> {
    if b > base || b < base - tall || (u - tu).abs() > 0.4 * tall {
        return None;
    }
    let thin = 0.5 * pixel;
    if (u - tu).abs() < thin {
        return Some(TWIG);
    }
    if tall / pixel < 5.0 {
        return None;
    }
    for i in 0..7 {
        let roll = |k: i64| hash(i, k, salt);
        let from = (tu, base - tall * (0.3 + 0.09 * i as f64));
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let length = tall * (0.34 - 0.035 * i as f64) * (0.7 + 0.5 * roll(0));
        let to = (
            from.0 + side * 0.65 * length,
            from.1 - (0.6 + 0.3 * roll(1)) * length,
        );
        if apart((u, b), from, to) < thin {
            return Some(mix(TWIG, SNOW.0, 0.2));
        }
    }
    None
}

/// What each pixel of the view is: one that holds still, worked out once;
/// a pixel of sky, its stars and its glow worked out once and the aurora
/// over them each frame; or a pixel of water, which mirrors the sky each
/// frame, with how much a lamp's light lies on it.
#[derive(Clone, Copy)]
enum Paint {
    Still(Color),
    Sky(Color),
    Water(Color, f64),
}

/// A view laid out: the size and horizon it was laid out for, and what
/// each pixel of it is.
type Laid = ((u16, u16, u16), Vec<Paint>);

thread_local! {
    /// The view as last laid out: most of it holds still, and is worked
    /// out only once.
    static LAID: RefCell<Option<Laid>> = const { RefCell::new(None) };
}

/// Everything in the view, laid out for a screen `width` cells across with
/// its foreground beginning a little below `horizon` rows down.
struct View {
    /// Pixels to the view's height, and the middle of the screen in pixels.
    tall: f64,
    middle: f64,
    /// The village's houses, nearest first, its lamps and its birches, from
    /// those placed by hand on to the right edge of the screen.
    houses: Vec<House>,
    lamps: Vec<(f64, f64)>,
    birches: Vec<(f64, f64, f64)>,
}

impl View {
    fn new(width: u16, horizon: u16) -> Self {
        let width = f64::from(width);
        // Whatever covers the view's foreground, as a list, begins 17/11
        // of `horizon` down.
        let cover = 2.0 * f64::from(horizon) * 17.0 / 11.0;
        let tall = (cover / COVER).min(width / 1.6).max(8.0);
        let mut houses = VILLAGE.to_vec();
        let mut lamps = LAMPS.to_vec();
        let mut birches = BIRCHES.to_vec();
        // Beyond those placed by hand, the village goes on along the shore
        // to the right edge, its houses thinning out among the birches.
        let reach = 0.5 * width / tall + 0.1;
        let (mut u, mut i) = (0.7, 0);
        while u < reach {
            let roll = |k: i64| hash(i, k, 41);
            let wide = 0.029 + 0.023 * roll(0);
            if roll(1) < 0.7 - 0.3 * smoothstep(0.8, 1.6, u) {
                let ground = profile(&LAND, u + 0.5 * wide);
                let wall = 0.011 + 0.007 * roll(3);
                houses.push(House {
                    left: u,
                    right: u + wide,
                    base: ground + 0.002 + 0.006 * roll(2),
                    wall,
                    roof: (0.5 + 0.3 * roll(4)) * wall,
                    kind: if roll(5) < 0.5 {
                        Roof::Gable
                    } else {
                        Roof::Long
                    },
                    walls: (roll(6) * 4.0) as usize,
                });
            }
            if roll(7) < 0.45 {
                let at = u + wide + 0.015;
                lamps.push((at, profile(&LAND, at) - 0.01));
            }
            if roll(9) < 0.5 {
                let at = u + 0.05 * roll(10);
                let base = profile(&ROAD, at) + 0.008 + 0.024 * roll(11);
                birches.push((at, base, 0.048 + 0.038 * roll(12)));
            }
            u += wide + 0.018 + 0.043 * roll(8);
            i += 1;
        }
        // Nearest first.
        houses.sort_by(|a, b| b.base.total_cmp(&a.base));
        Self {
            tall,
            middle: 0.5 * width,
            houses,
            lamps,
            birches,
        }
    }

    /// Where the pixel `x` across and `y` down lies in the view: across
    /// from the middle and down, in the view's heights.
    fn place(&self, x: f64, y: f64) -> (f64, f64) {
        ((x - self.middle) / self.tall, y / self.tall)
    }

    /// What the pixel `x` across and `row` down is.
    fn paint(&self, x: f64, row: f64) -> Paint {
        let (x, y) = (x + 0.5, row + 0.5);
        let pixel = 1.0 / self.tall;
        let (u, b) = self.place(x, y);
        let glow = self.glow(u, b);
        if let Some(color) = self.near(u, b, x, y, pixel) {
            return Paint::Still(add(color, LAMP, glow));
        }
        if b >= SHORE {
            let near = ((b - SHORE) / (1.0 - SHORE)).clamp(0.0, 1.0);
            let water = mix(WATER.0, WATER.1, near.sqrt() as f32);
            return Paint::Water(add(water, LAMP, 0.6 * glow), self.streak(u, b));
        }
        let top = ridge(u);
        if b >= top {
            return Paint::Still(add(self.mountain(u, b, (x, y), pixel), LAMP, glow));
        }
        Paint::Sky(add(self.sky(u, b, x, y), LAMP, 0.5 * glow))
    }

    /// The nearest things, on the near shore and in the water before it:
    /// the lamps, the birches, the house on posts, the rocks, the village
    /// and the snow it stands in.
    fn near(&self, u: f64, b: f64, x: f64, y: f64, pixel: f64) -> Option<Color> {
        if b < SHORE {
            return None;
        }
        let bulb = (0.003_f64).max(0.5 * pixel);
        for &(lu, lb) in &self.lamps {
            if (u - lu).abs() < bulb && (b - lb).abs() < bulb {
                return Some(BULB);
            }
        }
        for (i, &birch_at) in self.birches.iter().enumerate() {
            if let Some(color) = birch(u, b, pixel, birch_at, 80 + i as u64) {
                return Some(color);
            }
        }
        for (i, house) in NEAR.iter().enumerate() {
            if let Some(color) = house.at(u, b, pixel, 30 + i as u64) {
                return Some(color);
            }
        }
        // The posts the house stands on, over the rocks at the water's edge.
        let (from, to) = (NEAR[0].left + 0.005, NEAR[1].right - 0.003);
        let apart = (0.012_f64).max(3.0 * pixel);
        if (NEAR[1].base..NEAR[1].base + 0.015).contains(&b)
            && (from..to).contains(&u)
            && (u - from) % apart < pixel
        {
            return Some(TWIG);
        }
        for &(cu, cb, half, high) in &ROCKS {
            let (du, db) = ((u - cu) / half, (b - cb) / high);
            if du * du + db * db < 1.0 && db < 0.3 {
                let snow = db < 0.1 - 0.6 * du.abs() && noise2(x / 2.0, y / 1.5, 25) > 0.25;
                return Some(if snow {
                    mix(SNOW.0, SNOW.1, (0.55 + 0.4 * (-db).max(0.0)) as f32)
                } else {
                    mix(ROCK, SNOW.0, (0.3 * hash(x as i64, y as i64, 26)) as f32)
                });
            }
        }
        for (i, house) in self.houses.iter().enumerate() {
            if let Some(color) = house.at(u, b, pixel, 40 + i as u64) {
                return Some(color);
            }
        }
        // The posts of the lamps, down to the snow.
        for &(lu, lb) in &self.lamps {
            if ((u - lu) / pixel).abs() < 0.5 && b > lb && b < lb + 0.02 {
                return Some(TWIG);
            }
        }
        self.ground(u, b, x, y, pixel)
    }

    /// The near shore: snow in drifts, lighter toward the viewer, the road
    /// lit warm through it, and dark rock along the water's edge and here
    /// and there through the snow on the point.
    fn ground(&self, u: f64, b: f64, x: f64, y: f64, pixel: f64) -> Option<Color> {
        let top = profile(&LAND, u) + 0.002 * (noise(u * 30.0, 21) - 0.5);
        if b < top {
            return None;
        }
        let edge = profile(&EDGE, b) + 0.02 * (noise(b * 180.0, 22) - 0.5);
        if u < edge {
            return None;
        }
        let rocky = smoothstep(0.08, 0.0, u) * smoothstep(0.921, 0.931, b);
        if (u - edge) / pixel < 1.5
            || (b - top) / pixel < 0.8
            || noise2(x / 6.0, y / 3.0, 27) < 0.02 + 0.25 * rocky
        {
            return Some(if hash(x as i64, y as i64, 24) < 0.6 {
                mix(ROCK, SNOW.0, 0.3)
            } else {
                mix(SNOW.0, SNOW.1, 0.5)
            });
        }
        let drift = noise2(x / 7.0, y / 2.5, 23);
        let near = smoothstep(0.918, 1.0, b);
        let snow = mix(SNOW.0, SNOW.1, (0.45 + 0.25 * drift + 0.25 * near) as f32);
        let road = profile(&ROAD, u);
        let half = (0.004_f64).max(0.6 * pixel);
        if u > ROAD[0].0 && (b - road).abs() < half {
            return Some(mix(snow, LAMP, 0.45));
        }
        // The road's light spills onto the snow beside it.
        let spill = if u > ROAD[0].0 {
            0.3 * (1.0 - smoothstep(half, 6.0 * half, (b - road).abs()))
        } else {
            0.0
        };
        Some(add(snow, LAMP, spill))
    }

    /// The range along the far shore: on each peak, snow lit on its face
    /// to the right and in shade on its steeper face to the left, ribs of
    /// rock running down from its top, more of them in the shade, the
    /// aurora's green on it up high, and its far ends in haze; all of it dim
    /// under the night, and darker at its foot.
    fn mountain(&self, u: f64, b: f64, (x, y): (f64, f64), pixel: f64) -> Color {
        let above = SHORE - b;
        let peak = PEAKS
            .iter()
            .enumerate()
            .find(|&(_, &peak)| tent(peak, u) >= above);
        let color = match peak {
            Some((i, &(middle, high, _, _))) => {
                let down = (high - above).max(pixel);
                let depth = (down / high).clamp(0.0, 1.0);
                let lit = u > middle;
                // How far round the peak from its top: the ribs fan out
                // from it.
                let angle = (u - middle) / down;
                let rib = noise(angle * 6.0 + 13.0 * i as f64, 14);
                let fine = noise2(x / 1.5, y / 3.0, 15);
                let edge = above > tent(PEAKS[i], u) - 1.2 * pixel;
                let rock = if lit {
                    rib < 0.22 - 0.15 * depth || fine < 0.08
                } else {
                    edge || rib < 0.5 - 0.3 * depth || fine < 0.2
                };
                match (rock, lit) {
                    (true, true) => mix(ROCK, SNOW.0, 0.35),
                    (true, false) => mix(ROCK, SNOW.0, 0.1),
                    (false, true) => mix(SNOW.0, SNOW.1, (0.95 - 0.2 * depth) as f32),
                    (false, false) => mix(SNOW.0, SNOW.1, (0.35 - 0.1 * depth) as f32),
                }
            }
            None => mix(SNOW.0, SNOW.1, 0.6),
        };
        let height = (above / 0.16).clamp(0.0, 1.0);
        let color = add(color, AURORA[1], 0.08 * height);
        let haze = 0.35 * smoothstep(0.3, 1.1, (u - 0.1).abs());
        let color = mix(color, HAZE, haze as f32);
        // Dim under the night, the aurora far brighter, and darker still
        // at its foot, where it goes down into the water.
        let foot = smoothstep(SHORE - 6.0 * pixel, SHORE, b);
        let color = mix(color, mix(ZENITH, LOW, 0.6), 0.6);
        mix(color, WATER.0, (0.6 * foot) as f32)
    }

    /// The sky: deep blue overhead and a little green low down, a faint
    /// violet in the dark between the curtains on the left, and stars, most
    /// of them high up.
    fn sky(&self, u: f64, b: f64, x: f64, y: f64) -> Color {
        let mut color = mix(ZENITH, LOW, (b / SHORE).clamp(0.0, 1.0).powf(1.4) as f32);
        let violet = 1.0 - smoothstep(0.0, 0.2, (u + 0.17).hypot((b - 0.185) * 0.6));
        color = add(color, AURORA[3], 0.4 * violet * violet);
        let (column, row) = (x.floor() as i64, y.floor() as i64);
        if hash(column, row, 61) < 0.018 * smoothstep(SHORE, SHORE - 0.25, b) {
            color = mix(color, STAR, (0.3 + 0.6 * hash(column, row, 62)) as f32);
        }
        color
    }

    /// The warm light of the lamps at `u` across and `b` down.
    fn glow(&self, u: f64, b: f64) -> f64 {
        let light: f64 = self
            .lamps
            .iter()
            .map(|&(lu, lb)| {
                let d = (u - lu).hypot(b - lb);
                0.5 * (-d / 0.006).exp() + 0.14 * (-d / 0.027).exp()
            })
            .sum();
        light.min(0.9)
    }

    /// How much a lamp's light lies on the water at `u` across and `b`
    /// down: a streak under each lamp.
    fn streak(&self, u: f64, b: f64) -> f64 {
        let light: f64 = self
            .lamps
            .iter()
            .filter(|&&(_, lb)| b > lb)
            .map(|&(lu, lb)| 0.7 * (-(u - lu).abs() / 0.004).exp() * (-(b - lb) / 0.03).exp())
            .sum();
        light.min(0.9)
    }

    /// The sky at the pixel `x` across and `y` down, `base` with the aurora
    /// over it at `clock`.
    fn aurora(&self, base: Color, x: f64, y: f64, clock: f64) -> Color {
        let (u, b) = self.place(x, y);
        let pixel = 1.0 / self.tall;
        CURTAINS.iter().fold(base, |color, curtain| {
            match curtain.at(u, b, pixel, clock) {
                Some((light, up)) => add(color, hue(up), 0.8 * light),
                None => color,
            }
        })
    }

    /// The view at `clock`: the sky with the aurora over it, then the water
    /// mirroring it, shaken a little by ripples and darker further down,
    /// with the lamps' light shimmering on it.
    fn frame(&self, paints: &[Paint], width: usize, rows: usize, clock: f64) -> Pixels {
        let mut colors: Vec<Color> = paints
            .iter()
            .enumerate()
            .map(|(i, paint)| match *paint {
                Paint::Still(color) | Paint::Water(color, _) => color,
                Paint::Sky(base) => self.aurora(
                    base,
                    (i % width) as f64 + 0.5,
                    (i / width) as f64 + 0.5,
                    clock,
                ),
            })
            .collect();
        let shore = SHORE * self.tall;
        for (i, paint) in paints.iter().enumerate() {
            let Paint::Water(base, streak) = *paint else {
                continue;
            };
            let (x, row) = ((i % width) as f64, (i / width) as f64);
            let depth = row + 0.5 - shore;
            let shaken = x + 0.8 * (row * 1.3 + clock * 0.7).sin() * smoothstep(0.0, 6.0, depth);
            let (mx, my) = (
                shaken.round().clamp(0.0, (width - 1) as f64) as usize,
                (shore - depth).floor().clamp(0.0, (rows - 1) as f64) as usize,
            );
            // The reflection is darker than what it mirrors.
            let mirrored = mix(colors[my * width + mx], WATER.0, 0.4);
            let fade = 1.0 - smoothstep(0.5 * shore, 1.1 * shore, depth);
            let mut color = mix(base, mirrored, (0.6 * fade) as f32);
            if streak > 0.01 {
                let slide = (clock * 0.6 + row * 1.7).sin() + row * 3.1;
                let ripple = smoothstep(0.35, 0.8, noise(x / 1.5 + slide, row as u64));
                color = add(color, LAMP, streak * (0.25 + 0.75 * ripple));
            }
            colors[i] = color;
        }
        Pixels::from_fn(width as u16, rows as u16, |x, row| {
            colors[row as usize * width + x as usize]
        })
    }
}

/// The view across the fjord, `width` pixels across and `rows` down, two
/// to a cell, its foreground beginning a little below `horizon` pixels
/// down, at `seconds` on the clock.
pub fn panorama(width: u16, rows: u16, horizon: u16, seconds: f64) -> Pixels {
    let area = Rect::new(0, 0, width, rows / 2);
    if area.width < 24 || area.height < 6 {
        return Pixels::new(width, rows, PALETTE[1]);
    }
    let horizon = (horizon / 2).min(area.height - 1);
    let view = View::new(area.width, horizon);
    let (width, rows) = (usize::from(area.width), 2 * usize::from(area.height));
    let key = (area.width, area.height, horizon);
    LAID.with_borrow_mut(|laid| {
        if laid.as_ref().is_none_or(|(at, _)| *at != key) {
            let paints = (0..rows * width)
                .map(|i| view.paint((i % width) as f64, (i / width) as f64))
                .collect();
            *laid = Some((key, paints));
        }
        match laid {
            Some((_, paints)) if paints.len() >= rows * width => {
                view.frame(paints, width, rows, seconds)
            }
            _ => Pixels::new(area.width, 2 * area.height, PALETTE[1]),
        }
    })
}

/// The lines behind the page, `width` cells across and `height` down: the
/// range along the foot, its ridge and the far shore drawn as their outline
/// in Braille dots, and the curtains of the aurora over it, each its edge
/// with rays rising from it, among a few stars.
pub fn page(width: u16, height: u16, _seconds: f64) -> Braille {
    let area = Rect::new(0, 0, width, height);
    if area.width < 24 || area.height < 8 {
        return Braille::new(width, height);
    }
    let (wide, high) = (2.0 * f64::from(area.width), 4.0 * f64::from(area.height));
    let mut canvas = Braille::new(area.width, area.height);
    let size = (1.6 * high).min(wide / 1.2);
    let shore = high - 2.0;
    let (middle, top) = (0.5 * wide, shore - SHORE * size);
    let place = |x: i32, y: i32| {
        (
            (f64::from(x) + 0.5 - middle) / size,
            (f64::from(y) + 0.5 - top) / size,
        )
    };
    let snow = mix(PALETTE[1], SNOW.1, 0.2);
    let green = mix(PALETTE[1], AURORA[1], 0.26);
    canvas.outline((0.0, 0.0), (wide, shore + 1.0), |x, y| {
        let (u, b) = place(x, y);
        (b >= ridge(u) && b < SHORE).then_some((snow, false))
    });
    for (salt, curtain) in CURTAINS.iter().enumerate() {
        let (Some(&(from, _)), Some(&(to, _))) = (curtain.edge.first(), curtain.edge.last()) else {
            continue;
        };
        for x in 0..wide as i32 {
            let (u, _) = place(x, 0);
            if u <= from || u >= to {
                continue;
            }
            let fade = smoothstep(from, from + 0.1, u) * smoothstep(to, to - 0.1, u);
            let edge = profile(curtain.edge, u);
            if edge >= ridge(u) || fade < 0.2 {
                continue;
            }
            let y = (top + edge * size) as i32;
            canvas.dot(x, y, green);
            // A ray every few dots, some taller than others, dotted on even
            // rows so that where two curtains' rays meet they stay dotted.
            if x % 3 == 0 {
                let roll = hash(i64::from(x), 0, 70 + salt as u64);
                let reach = curtain.rise * size * fade * (0.25 + 0.5 * roll);
                let mut row = (y - 2) & !1;
                while f64::from(y - row) < reach {
                    canvas.dot(x, row, green);
                    row -= 2;
                }
            }
        }
    }
    for y in 0..shore as i32 {
        for x in 0..wide as i32 {
            let (u, b) = place(x, y);
            if b < ridge(u) - 0.02 && hash(i64::from(x), i64::from(y), 75) < 0.003 {
                canvas.dot(x, y, snow);
            }
        }
    }
    canvas
}
