//! Colours: the few the scenes are drawn in, mixing them, and moving them
//! to the colours of each place.
//!
//! The sketches are drawn in a palette of stone shared by every scene: dark
//! granite in shadow, mortar, parchment, slate, the grey-green of a bay and
//! its sand. Each place then has that palette in its own colours, and a
//! sketch is moved into them colour by colour: the nearest colour of the
//! stone palette is swapped for the place's, keeping most of how far the
//! colour lay from it. The panoramas are drawn in their own colours, and
//! nothing is moved.

use ratatui::style::Color;

use crate::Scene;

// Stone: shadow, the dark ground, its lighter courses, mortar, granite and
// parchment.
pub(crate) const SHADOW: Color = Color::Rgb(18, 17, 16);
pub(crate) const NAVE: Color = Color::Rgb(26, 25, 23);
pub(crate) const APSE: Color = Color::Rgb(40, 38, 35);
pub(crate) const MORTAR: Color = Color::Rgb(72, 69, 65);
pub(crate) const GRANITE: Color = Color::Rgb(146, 141, 133);
pub(crate) const IVORY: Color = Color::Rgb(214, 207, 195);
/// Weathered stone: the accent for anything that does not move.
pub(crate) const TAWNY: Color = Color::Rgb(178, 165, 146);

// Light: gold where it falls.
pub(crate) const GOLD: Color = Color::Rgb(198, 162, 108);

// Quiet colours from the bay: slate roofs, sea, sand, and weathered iron.
pub(crate) const SLATE: Color = Color::Rgb(124, 136, 150);
pub(crate) const SEA: Color = Color::Rgb(124, 146, 136);
pub(crate) const SAND: Color = Color::Rgb(172, 158, 134);
pub(crate) const RUST: Color = Color::Rgb(168, 98, 86);
/// Rubric: the faded red ink scribes kept for titles.
pub(crate) const RUBRIC: Color = Color::Rgb(192, 124, 104);

fn channels(color: Color) -> (f32, f32, f32) {
    match color {
        Color::Rgb(r, g, b) => (f32::from(r), f32::from(g), f32::from(b)),
        Color::Black => (0.0, 0.0, 0.0),
        Color::White => (255.0, 255.0, 255.0),
        Color::Gray => (190.0, 190.0, 190.0),
        Color::DarkGray => (100.0, 100.0, 100.0),
        _ => channels(IVORY),
    }
}

/// Linear blend in RGB space. `t = 0` is `a`, `t = 1` is `b`.
pub(crate) fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let (ar, ag, ab) = channels(a);
    let (br, bg, bb) = channels(b);
    Color::Rgb(
        (ar + (br - ar) * t).round() as u8,
        (ag + (bg - ag) * t).round() as u8,
        (ab + (bb - ab) * t).round() as u8,
    )
}

/// The stone palette as Edinburgh has it: a dark ground with the blue of
/// the late evening in it, honey sandstone for the accents, the low sun for
/// gold, the saltire's blue and the green of the gardens, muted.
const EDINBURGH: [(Color, Color); 13] = [
    (SHADOW, Color::Rgb(15, 17, 21)),
    (NAVE, Color::Rgb(21, 24, 30)),
    (APSE, Color::Rgb(34, 38, 46)),
    (MORTAR, Color::Rgb(74, 80, 92)),
    (GRANITE, Color::Rgb(158, 151, 140)),
    (IVORY, Color::Rgb(232, 224, 206)),
    (TAWNY, Color::Rgb(204, 168, 116)),
    (GOLD, Color::Rgb(230, 184, 104)),
    (SLATE, Color::Rgb(116, 144, 180)),
    (SEA, Color::Rgb(118, 160, 118)),
    (SAND, Color::Rgb(198, 168, 126)),
    (RUST, Color::Rgb(184, 88, 74)),
    (RUBRIC, Color::Rgb(202, 114, 98)),
];

/// The stone palette as Venice has it: a dark ground with the green of the
/// lagoon in it, terracotta for the accents, gilding for gold, the sky's
/// blue, the canal's green and Venetian red, a little softened.
const VENICE: [(Color, Color); 13] = [
    (SHADOW, Color::Rgb(14, 19, 22)),
    (NAVE, Color::Rgb(19, 26, 30)),
    (APSE, Color::Rgb(31, 41, 46)),
    (MORTAR, Color::Rgb(68, 84, 90)),
    (GRANITE, Color::Rgb(152, 156, 150)),
    (IVORY, Color::Rgb(236, 228, 212)),
    (TAWNY, Color::Rgb(214, 164, 118)),
    (GOLD, Color::Rgb(230, 186, 98)),
    (SLATE, Color::Rgb(110, 152, 184)),
    (SEA, Color::Rgb(96, 172, 160)),
    (SAND, Color::Rgb(214, 182, 136)),
    (RUST, Color::Rgb(190, 86, 66)),
    (RUBRIC, Color::Rgb(204, 112, 90)),
];

/// The stone palette as Dubrovnik has it: a dark ground with the deep blue
/// of the Adriatic in it, terracotta for the accents, the low sun for gold,
/// the sea's blue, the turquoise over its rocks and the red of the roofs.
const DUBROVNIK: [(Color, Color); 13] = [
    (SHADOW, Color::Rgb(12, 18, 26)),
    (NAVE, Color::Rgb(17, 25, 35)),
    (APSE, Color::Rgb(29, 41, 55)),
    (MORTAR, Color::Rgb(68, 82, 98)),
    (GRANITE, Color::Rgb(160, 158, 150)),
    (IVORY, Color::Rgb(240, 232, 216)),
    (TAWNY, Color::Rgb(220, 150, 106)),
    (GOLD, Color::Rgb(236, 190, 102)),
    (SLATE, Color::Rgb(98, 148, 200)),
    (SEA, Color::Rgb(84, 170, 172)),
    (SAND, Color::Rgb(222, 192, 146)),
    (RUST, Color::Rgb(198, 90, 62)),
    (RUBRIC, Color::Rgb(214, 116, 84)),
];

/// The stone palette as Tokyo has it at midnight: a dark ground with the
/// indigo of the night sky in it, the orange of Tokyo Tower's lights for
/// the accents, lamplight for gold, cold office light for the blues and
/// the red of the lights on the roofs, a little toward pink.
const MIDNIGHT_TOKYO: [(Color, Color); 13] = [
    (SHADOW, Color::Rgb(10, 11, 20)),
    (NAVE, Color::Rgb(14, 16, 28)),
    (APSE, Color::Rgb(27, 29, 48)),
    (MORTAR, Color::Rgb(64, 66, 98)),
    (GRANITE, Color::Rgb(156, 154, 174)),
    (IVORY, Color::Rgb(236, 232, 242)),
    (TAWNY, Color::Rgb(240, 144, 78)),
    (GOLD, Color::Rgb(248, 198, 112)),
    (SLATE, Color::Rgb(122, 150, 226)),
    (SEA, Color::Rgb(98, 192, 206)),
    (SAND, Color::Rgb(222, 192, 162)),
    (RUST, Color::Rgb(214, 72, 88)),
    (RUBRIC, Color::Rgb(236, 110, 134)),
];

/// The stone palette as Fuji has it on a spring morning: a dark ground with
/// the blue of the sky in it, the pink of the blossom for the accents, the
/// morning sun for gold, the sky's blue, the green of the copper roofs and
/// the pagoda's vermilion.
const MOUNT_FUJI: [(Color, Color); 13] = [
    (SHADOW, Color::Rgb(15, 17, 28)),
    (NAVE, Color::Rgb(21, 23, 37)),
    (APSE, Color::Rgb(35, 38, 58)),
    (MORTAR, Color::Rgb(74, 78, 104)),
    (GRANITE, Color::Rgb(160, 160, 174)),
    (IVORY, Color::Rgb(244, 240, 242)),
    (TAWNY, Color::Rgb(238, 164, 186)),
    (GOLD, Color::Rgb(246, 204, 122)),
    (SLATE, Color::Rgb(112, 162, 232)),
    (SEA, Color::Rgb(112, 180, 162)),
    (SAND, Color::Rgb(228, 204, 180)),
    (RUST, Color::Rgb(222, 84, 64)),
    (RUBRIC, Color::Rgb(238, 126, 140)),
];

/// The stone palette as the cherry trees have it at night: a dark ground
/// with the violet of the night sky in it, the pink of the blossom in the
/// lights for the accents, Tokyo Tower's orange for gold, a violet blue,
/// the green of the grass under the lamps and the red of the lanterns.
const YOZAKURA: [(Color, Color); 13] = [
    (SHADOW, Color::Rgb(13, 11, 26)),
    (NAVE, Color::Rgb(19, 16, 36)),
    (APSE, Color::Rgb(33, 28, 58)),
    (MORTAR, Color::Rgb(72, 62, 104)),
    (GRANITE, Color::Rgb(164, 154, 186)),
    (IVORY, Color::Rgb(246, 238, 248)),
    (TAWNY, Color::Rgb(240, 168, 206)),
    (GOLD, Color::Rgb(250, 176, 92)),
    (SLATE, Color::Rgb(136, 140, 236)),
    (SEA, Color::Rgb(112, 206, 150)),
    (SAND, Color::Rgb(232, 206, 196)),
    (RUST, Color::Rgb(232, 86, 100)),
    (RUBRIC, Color::Rgb(244, 132, 172)),
];

/// A colour moved from the stone palette to `palette`: by its nearest
/// colour there, keeping most of how far it lies from it.
fn recolor(palette: &[(Color, Color)], color: Color) -> Color {
    let Color::Rgb(r, g, b) = color else {
        return color;
    };
    let mut best = None;
    for &(source, target) in palette {
        let Color::Rgb(sr, sg, sb) = source else {
            continue;
        };
        let distance = i32::from(r.abs_diff(sr)).pow(2)
            + i32::from(g.abs_diff(sg)).pow(2)
            + i32::from(b.abs_diff(sb)).pow(2);
        if best.is_none_or(|(prior, _, _)| distance < prior) {
            best = Some((distance, source, target));
        }
    }
    let Some((_, Color::Rgb(sr, sg, sb), Color::Rgb(tr, tg, tb))) = best else {
        return color;
    };
    let shift = |value: u8, base: u8, target: u8| -> u8 {
        (i16::from(target) + (i16::from(value) - i16::from(base)) * 3 / 4).clamp(0, 255) as u8
    };
    Color::Rgb(shift(r, sr, tr), shift(g, sg, tg), shift(b, sb, tb))
}

/// A colour of the stone palette as `scene` has it.
pub(crate) fn ink(scene: Scene, color: Color) -> Color {
    let palette = match scene {
        Scene::MontSaintMichel => return color,
        Scene::Edinburgh => &EDINBURGH,
        Scene::Venice => &VENICE,
        Scene::Dubrovnik => &DUBROVNIK,
        Scene::MidnightTokyo => &MIDNIGHT_TOKYO,
        Scene::MountFuji => &MOUNT_FUJI,
        Scene::Yozakura => &YOZAKURA,
    };
    recolor(palette, color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixing_reaches_both_ends() {
        assert_eq!(mix(SHADOW, GOLD, 0.0), SHADOW);
        assert_eq!(mix(SHADOW, GOLD, 1.0), GOLD);
    }

    #[test]
    fn each_place_has_the_stone_palette_in_its_own_colours() {
        assert_eq!(ink(Scene::MontSaintMichel, NAVE), NAVE);
        assert_eq!(ink(Scene::Edinburgh, SHADOW), Color::Rgb(15, 17, 21));
        assert_eq!(ink(Scene::Venice, SEA), Color::Rgb(96, 172, 160));
        // A colour between keeps most of how far it lies from the nearest.
        let near = mix(NAVE, GRANITE, 0.1);
        assert_ne!(ink(Scene::Yozakura, near), ink(Scene::Yozakura, NAVE));
    }
}
