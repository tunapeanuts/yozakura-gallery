//! Colours: naming them, mixing them, and moving a whole drawing into
//! another palette.
//!
//! The themes are drawn in 24-bit colour, and nearly every colour in them
//! is a mix of two others: the sky between its zenith and its horizon, a
//! wall fading into the haze with distance, a window glowing onto the
//! street. [`mix`] does all of these.

use ratatui::style::Color;

/// An RGB colour, short enough to keep a palette of constants readable.
///
/// ```
/// use yozakura_gallery::color::rgb;
///
/// const DUSK: ratatui::style::Color = rgb(40, 34, 70);
/// ```
pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb(r, g, b)
}

/// The red, green and blue of a colour. The named and indexed colours are
/// taken as xterm shows them by default; [`Color::Reset`], the terminal's
/// own colour, is taken as black.
fn channels(color: Color) -> (f32, f32, f32) {
    let (r, g, b) = match color {
        Color::Rgb(r, g, b) => (r, g, b),
        Color::Indexed(index) => indexed(index),
        Color::Reset | Color::Black => indexed(0),
        Color::Red => indexed(1),
        Color::Green => indexed(2),
        Color::Yellow => indexed(3),
        Color::Blue => indexed(4),
        Color::Magenta => indexed(5),
        Color::Cyan => indexed(6),
        Color::Gray => indexed(7),
        Color::DarkGray => indexed(8),
        Color::LightRed => indexed(9),
        Color::LightGreen => indexed(10),
        Color::LightYellow => indexed(11),
        Color::LightBlue => indexed(12),
        Color::LightMagenta => indexed(13),
        Color::LightCyan => indexed(14),
        Color::White => indexed(15),
    };
    (f32::from(r), f32::from(g), f32::from(b))
}

/// One of the 256 indexed colours as xterm shows it by default: sixteen
/// named colours, a cube of six levels to each of red, green and blue, and
/// twenty-four greys.
fn indexed(index: u8) -> (u8, u8, u8) {
    const NAMED: [(u8, u8, u8); 16] = [
        (0, 0, 0),
        (205, 0, 0),
        (0, 205, 0),
        (205, 205, 0),
        (0, 0, 238),
        (205, 0, 205),
        (0, 205, 205),
        (229, 229, 229),
        (127, 127, 127),
        (255, 0, 0),
        (0, 255, 0),
        (255, 255, 0),
        (92, 92, 255),
        (255, 0, 255),
        (0, 255, 255),
        (255, 255, 255),
    ];
    const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
    match index {
        0..16 => NAMED[usize::from(index)],
        16..232 => {
            let cube = index - 16;
            (
                LEVELS[usize::from(cube / 36)],
                LEVELS[usize::from(cube / 6 % 6)],
                LEVELS[usize::from(cube % 6)],
            )
        }
        _ => {
            let grey = 8 + 10 * (index - 232);
            (grey, grey, grey)
        }
    }
}

/// The colour `t` of the way from `a` to `b`, blending each of red, green
/// and blue in a straight line: `t = 0` is `a`, `t = 1` is `b`, and `t` is
/// held between them.
///
/// The result is always an RGB colour. Named and indexed colours are taken
/// as xterm shows them by default.
///
/// ```
/// use yozakura_gallery::color::{mix, rgb};
///
/// let (night, lamp) = (rgb(20, 18, 40), rgb(250, 200, 120));
/// assert_eq!(mix(night, lamp, 0.0), night);
/// assert_eq!(mix(night, lamp, 0.5), rgb(135, 109, 80));
/// ```
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let (ar, ag, ab) = channels(a);
    let (br, bg, bb) = channels(b);
    Color::Rgb(
        (ar + (br - ar) * t).round() as u8,
        (ag + (bg - ag) * t).round() as u8,
        (ab + (bb - ab) * t).round() as u8,
    )
}

/// `color` moved into another palette. `palette` pairs each colour of the
/// palette a drawing was made in with the colour it should become; `color`
/// takes the place of the nearest colour on the left, keeping three
/// quarters of how far it lay from it, so the shades between the colours of
/// the palette move with them.
///
/// The themes here work out the lines behind the page in one palette of
/// stone and move them with this into each place's own colours. Colours
/// that are not RGB, and pairs that are not RGB on both sides, are left as
/// they are.
///
/// ```
/// use yozakura_gallery::color::{recolor, rgb};
///
/// // Grey stone, moved to the violets of cherry blossom at night.
/// let palette = [
///     (rgb(26, 25, 23), rgb(19, 16, 36)),
///     (rgb(214, 207, 195), rgb(246, 238, 248)),
/// ];
/// assert_eq!(recolor(rgb(26, 25, 23), &palette), rgb(19, 16, 36));
/// // Four steps lighter than the dark stone: three steps lighter than
/// // the night.
/// assert_eq!(recolor(rgb(30, 29, 27), &palette), rgb(22, 19, 39));
/// ```
pub fn recolor(color: Color, palette: &[(Color, Color)]) -> Color {
    let Color::Rgb(r, g, b) = color else {
        return color;
    };
    let mut best = None;
    for &(source, target) in palette {
        let (Color::Rgb(sr, sg, sb), Color::Rgb(..)) = (source, target) else {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixing_reaches_both_ends_and_stays_between_them() {
        let (a, b) = (rgb(18, 17, 16), rgb(198, 162, 108));
        assert_eq!(mix(a, b, 0.0), a);
        assert_eq!(mix(a, b, 1.0), b);
        assert_eq!(mix(a, b, -3.0), a);
        assert_eq!(mix(a, b, 7.0), b);
    }

    #[test]
    fn named_and_indexed_colours_mix_as_xterm_shows_them() {
        assert_eq!(mix(Color::Red, Color::Red, 0.5), rgb(205, 0, 0));
        assert_eq!(
            mix(Color::Indexed(16), Color::Indexed(231), 1.0),
            rgb(255, 255, 255)
        );
        assert_eq!(mix(Color::Indexed(196), Color::Black, 0.0), rgb(255, 0, 0));
        assert_eq!(
            mix(Color::Indexed(232), Color::Indexed(255), 0.0),
            rgb(8, 8, 8)
        );
        assert_eq!(
            mix(Color::Indexed(255), Color::Reset, 0.0),
            rgb(238, 238, 238)
        );
    }

    #[test]
    fn recoloring_leaves_what_it_cannot_place() {
        let palette = [(rgb(0, 0, 0), rgb(10, 0, 0)), (Color::Red, rgb(0, 0, 0))];
        assert_eq!(recolor(Color::Blue, &palette), Color::Blue);
        assert_eq!(recolor(rgb(4, 4, 4), &palette), rgb(13, 3, 3));
        assert_eq!(recolor(rgb(4, 4, 4), &[]), rgb(4, 4, 4));
    }
}
