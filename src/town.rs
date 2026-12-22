//! What the ui files in [`ui/`][ui] draw [notrium]'s Graph with.
//!
//! notrium's Graph shows a vault as a town. Notes that link closely stand
//! together as one building, and every note is one part of its building,
//! by how many links it has; a note with no links stands alone. notrium
//! works all that out, and where everything stands, and in what colour. A
//! ui file draws it with a [`Pen`]: each [`Kind`] of building close up, as
//! a frame of walls and storeys with a [`Piece`] in each bay of each
//! storey; a note alone; each building again as a miniature on the town
//! plan; the figures in its streets; and it names the kinds and the
//! [`Part`]s, for the legends.
//!
//! The sizes here are the room notrium keeps for what a ui draws: a ui
//! that keeps to them fits wherever notrium puts it. [Making a ui][guide]
//! says what a ui file holds.
//!
//! [notrium]: https://github.com/tunapeanuts/notrium
//! [ui]: https://github.com/tunapeanuts/yozakura-gallery/tree/main/ui
//! [guide]: https://github.com/tunapeanuts/yozakura-gallery/blob/main/docs/making-ui.md

use ratatui::style::Color;

use crate::Braille;

/// Dots across a bay of a building, and up one of its storeys: eight
/// cells across, and four rows.
pub const BAY: i32 = 16;

/// Dots across the room of a note alone, along the row of notes alone.
pub const COLUMN: i32 = 10;

/// Dots above a building's top storey that its crown may rise: four rows.
pub const CROWN: i32 = 16;

/// The most dots across and down a miniature of a building of `notes`
/// notes may take on the town plan at the size `tier`, from 0 (the
/// smallest) to 3. notrium draws a building no larger than its notes call
/// for, and smaller as the town is drawn smaller: a tier of 0 for two
/// notes or fewer, 1 for up to seven, 2 for up to sixteen, and 3 for more.
pub fn miniature_room(notes: usize, tier: usize) -> (usize, usize) {
    if notes <= 1 {
        return (6, 8);
    }
    [(8, 8), (12, 12), (18, 16), (26, 16)][tier.min(3)]
}

/// The kind of building some notes raise, by how the links between them
/// run. A ui file's `KINDS` names them in this order.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    /// The notes gather round one hub: wide and even, such as Baroque.
    Hub,
    /// The notes run in chains: tall and stepped, such as Gothic.
    Chain,
    /// Anything between, or a few notes: low and plain, such as
    /// Romanesque.
    Other,
}

impl Kind {
    /// Every kind, in order.
    pub const ALL: [Kind; 3] = [Kind::Hub, Kind::Chain, Kind::Other];
}

/// What a note is in its building, by how many links it has. A ui file's
/// `PARTS` names them in this order.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Part {
    /// The most linked note of its building, such as a portal.
    Main,
    /// Three links or more, such as a great window.
    Many,
    /// Two links, such as a window.
    Two,
    /// One link, the end of a path, such as a statue in a niche.
    One,
    /// No links: a note alone, standing apart from the buildings, such as
    /// a column.
    Alone,
}

impl Part {
    /// Every part, in order.
    pub const ALL: [Part; 5] = [Part::Main, Part::Many, Part::Two, Part::One, Part::Alone];
}

/// The colours of a building's frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ink {
    /// The walls, the eaves or cornices, and the crown.
    pub frame: Color,
    /// The lines between storeys, and the bays where no note stands.
    pub faint: Color,
}

/// The note that stands in one bay of one storey of a building: its part,
/// its colour, and the colour of the dark within its openings.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Piece {
    pub part: Part,
    pub color: Color,
    pub depth: Color,
}

/// Draws on a [`Braille`] in dots, `x` across from a building's left edge
/// and `y` up from the ground it stands on, so that a ui file draws every
/// building the same way wherever notrium puts it. Points between dots are
/// rounded to the nearest; dots beyond the drawing are let go, so a
/// building may reach past its left edge.
pub struct Pen<'a> {
    canvas: &'a mut Braille,
    x: i32,
    ground: i32,
}

impl<'a> Pen<'a> {
    /// A pen on `canvas` for a building whose left edge is the dot `x`
    /// across it, standing on the row of dots `ground` down it.
    pub fn new(canvas: &'a mut Braille, x: i32, ground: i32) -> Self {
        Self { canvas, x, ground }
    }

    fn at(&self, (x, y): (f64, f64)) -> (i32, i32) {
        (self.x + x.round() as i32, self.ground - y.round() as i32)
    }

    /// Lights the dot at `point`.
    pub fn dot(&mut self, point: (f64, f64), color: Color) {
        let (x, y) = self.at(point);
        self.canvas.dot(x, y, color);
    }

    /// A straight line of dots from `a` to `b`, both ends included.
    pub fn line(&mut self, a: (f64, f64), b: (f64, f64), color: Color) {
        let (a, b) = (self.at(a), self.at(b));
        self.canvas.line(a, b, color);
    }

    /// Lines through `points`, one after another.
    pub fn path(&mut self, points: &[(f64, f64)], color: Color) {
        for pair in points.windows(2) {
            self.line(pair[0], pair[1], color);
        }
    }

    /// [Shades](Braille::shade) every cell that holds a dot of the
    /// rectangle with corners `a` and `b`, as for the dark of an opening.
    pub fn shade(&mut self, a: (f64, f64), b: (f64, f64), color: Color) {
        let (left, bottom) = self.at(a);
        let (right, top) = self.at(b);
        for y in top.min(bottom)..=top.max(bottom) {
            for x in left.min(right)..=left.max(right) {
                self.canvas.shade(x.div_euclid(2), y.div_euclid(4), color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

    use super::*;
    use crate::color::rgb;

    #[test]
    fn a_pen_draws_up_from_the_ground_from_the_left_edge() {
        let mut canvas = Braille::new(4, 2);
        let mut pen = Pen::new(&mut canvas, 2, 7);
        pen.dot((0.0, 0.0), rgb(9, 9, 9));
        pen.line((1.0, 1.0), (1.0, 3.0), rgb(8, 8, 8));
        pen.shade((4.0, 4.0), (4.6, 5.0), rgb(1, 1, 1));
        let mut buf = Buffer::empty(Rect::new(0, 0, 4, 2));
        canvas.render(buf.area, &mut buf);
        // The foot of the left edge and the line a dot to its right share
        // the second cell across in the bottom row.
        assert_eq!(buf[(1, 1)].symbol(), "⡸");
        assert_eq!(buf[(1, 1)].fg, rgb(8, 8, 8));
        assert_eq!(buf[(3, 0)].bg, rgb(1, 1, 1));
        assert_eq!(buf[(3, 0)].symbol(), " ");
    }

    #[test]
    fn a_smaller_tier_or_fewer_notes_never_get_more_room() {
        for notes in 1..40 {
            for tier in 1..4 {
                let (smaller, larger) =
                    (miniature_room(notes, tier - 1), miniature_room(notes, tier));
                assert!(smaller.0 <= larger.0 && smaller.1 <= larger.1);
            }
        }
        assert!(miniature_room(1, 3).0 < miniature_room(2, 0).0);
    }
}
