//! The icon a browser shows beside the page's name: a cherry tree in bloom
//! at night under the moon, in eight dots by eight, as four Braille
//! characters by two would show it. Like the themes, it is drawn from its
//! dots alone, once as an SVG and once as a picture for the browsers that
//! show no SVG there.

use std::fmt::Write as _;

use crate::picture::Picture;

/// The icon's dots: `#` for blossom, `w` for wood and `o` for the moon.
const DOTS: [&str; 8] = [
    "......oo", ".###..oo", "#####...", "#######.", "##w##w##", ".#.ww.#.", "...ww...", "..####..",
];

/// How far apart the dots stand and how wide each is, in the icon's
/// pixels. The icon is 32 across, so each dot keeps to whole pixels there.
const STEP: usize = 4;
const WIDE: usize = 3;
const SIDE: usize = STEP * DOTS.len();

/// The night behind the tree: the page's own ground.
const NIGHT: [u8; 3] = [0, 0, 0];

/// The colour of a dot, if there is one: the page's pink and yellow, and
/// the brown of the wood.
fn color(dot: u8) -> Option<[u8; 3]> {
    match dot {
        b'#' => Some([242, 167, 184]),
        b'w' => Some([176, 128, 104]),
        b'o' => Some([244, 213, 141]),
        _ => None,
    }
}

/// The icon as an SVG file.
pub(crate) fn svg() -> String {
    let [r, g, b] = NIGHT;
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIDE} {SIDE}"><path fill="#{r:02x}{g:02x}{b:02x}" d="M0 0h{SIDE}v{SIDE}H0z"/>"##
    );
    for (row, dots) in DOTS.iter().enumerate() {
        for (column, dot) in dots.bytes().enumerate() {
            if let Some([r, g, b]) = color(dot) {
                let (x, y) = (STEP * column, STEP * row);
                let _ = write!(
                    svg,
                    r##"<rect x="{x}" y="{y}" width="{WIDE}" height="{WIDE}" rx=".8" fill="#{r:02x}{g:02x}{b:02x}"/>"##
                );
            }
        }
    }
    svg.push_str("</svg>\n");
    svg
}

/// The icon as a picture, 32 pixels across, each dot's corners a little
/// darker so that it looks round.
pub(crate) fn picture() -> Picture {
    Picture::from_fn(SIDE, SIDE, |x, y| {
        let dot = DOTS[y / STEP].as_bytes()[x / STEP];
        let (across, down) = (x % STEP, y % STEP);
        match color(dot) {
            Some(color) if across < WIDE && down < WIDE => {
                let corner = across % (WIDE - 1) == 0 && down % (WIDE - 1) == 0;
                color.map(|c| if corner { c / 4 * 3 } else { c })
            }
            _ => NIGHT,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_is_square_and_its_svg_has_every_dot() {
        assert!(DOTS.iter().all(|row| row.len() == DOTS.len()));
        let dots = DOTS.concat().bytes().filter(|&dot| dot != b'.').count();
        let svg = svg();
        assert_eq!(svg.matches("<rect ").count(), dots);
        assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>\n"));
        let picture = picture();
        assert_eq!((picture.width(), picture.height()), (32, 32));
    }
}
