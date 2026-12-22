//! Fine lines in Braille dots, eight to a cell.

use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};

/// The dots of a Braille cell, by column and then row within it.
const BITS: [[u8; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];

/// Lines drawn in Braille dots, two across and four down in each cell, so
/// about as tall as they are wide: a widget.
///
/// The dots are finer than [`Pixels`](crate::Pixels), and only the cells
/// with dots in them are drawn, each in the colour of the last dot lit in
/// it, so text and other drawings show through around the lines. The lines
/// the themes put behind the page are drawn this way, faint behind the
/// text. The font needs the Braille patterns.
///
/// Dots are counted from the top left: `x` across, `y` down. A drawing
/// `width` cells across and `height` down holds `2 * width` dots across and
/// `4 * height` down.
///
/// ```
/// use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
/// use yozakura_gallery::{Braille, color::rgb};
///
/// let area = Rect::new(0, 0, 30, 8);
/// let mut lines = Braille::new(area.width, area.height);
/// // A hill: every dot under the curve, outlined.
/// lines.outline((0.0, 0.0), (60.0, 32.0), |x, y| {
///     let top = 12.0 + 0.004 * f64::from((x - 30) * (x - 30));
///     (f64::from(y) >= top).then_some((rgb(140, 130, 120), false))
/// });
/// let mut buf = Buffer::empty(area);
/// lines.render(area, &mut buf);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Braille {
    width: u16,
    height: u16,
    bits: Vec<u8>,
    fg: Vec<Option<Color>>,
}

impl Braille {
    /// No dots yet, over `width` cells across and `height` down.
    pub fn new(width: u16, height: u16) -> Self {
        let cells = usize::from(width) * usize::from(height);
        Self {
            width,
            height,
            bits: vec![0; cells],
            fg: vec![None; cells],
        }
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let (w, h) = (i32::from(self.width), i32::from(self.height));
        ((0..w).contains(&x) && (0..h).contains(&y)).then(|| (y * w + x) as usize)
    }

    /// Lights the dot at `x` across and `y` down, in `color`; a dot outside
    /// the drawing is let go.
    pub fn dot(&mut self, x: i32, y: i32, color: Color) {
        if let Some(i) = self.index(x.div_euclid(2), y.div_euclid(4)) {
            self.bits[i] |= BITS[x.rem_euclid(2) as usize][y.rem_euclid(4) as usize];
            self.fg[i] = Some(color);
        }
    }

    /// A straight line of dots between two dots, both ends included.
    pub fn line(&mut self, (x0, y0): (i32, i32), (x1, y1): (i32, i32), color: Color) {
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = ((x1 - x0).signum(), (y1 - y0).signum());
        let (mut x, mut y, mut error) = (x0, y0, dx + dy);
        loop {
            self.dot(x, y, color);
            if x == x1 && y == y1 {
                break;
            }
            let twice = 2 * error;
            if twice >= dy {
                error += dy;
                x += sx;
            }
            if twice <= dx {
                error += dx;
                y += sy;
            }
        }
    }

    /// The outline of a shape within the box of dots from `top_left` to
    /// `bottom_right`: each dot inside it with a dot outside beside it, in
    /// the colour `at` gives for the dot. `at` gives `None` for a dot
    /// outside the shape, and a colour for one inside, with `true` to light
    /// it wherever it lies, edge or not, for a window or a lamp.
    pub fn outline(
        &mut self,
        (left, top): (f64, f64),
        (right, bottom): (f64, f64),
        at: impl Fn(i32, i32) -> Option<(Color, bool)>,
    ) {
        let width = 2 * i32::from(self.width);
        let height = 4 * i32::from(self.height);
        let (x0, x1) = (left.floor() as i32, right.ceil() as i32);
        let (y0, y1) = (top.floor() as i32, bottom.ceil() as i32);
        for y in y0.max(0)..y1.min(height) {
            for x in x0.max(0)..x1.min(width) {
                let Some((color, filled)) = at(x, y) else {
                    continue;
                };
                let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|&(dx, dy)| at(x + dx, y + dy).is_none());
                if filled || edge {
                    self.dot(x, y, color);
                }
            }
        }
    }
}

impl Widget for Braille {
    fn render(self, area: Rect, buf: &mut Buffer) {
        (&self).render(area, buf);
    }
}

impl Widget for &Braille {
    /// Draws the cells with dots in them from the top left of `area`,
    /// setting their symbol and colour and leaving their background. Every
    /// other cell, and those beyond the drawing or the buffer, are left as
    /// they are.
    fn render(self, area: Rect, buf: &mut Buffer) {
        for (i, (&bits, &fg)) in self.bits.iter().zip(&self.fg).enumerate() {
            if bits == 0 {
                continue;
            }
            let x = (i % usize::from(self.width)) as u16;
            let y = (i / usize::from(self.width)) as u16;
            if x >= area.width || y >= area.height {
                continue;
            }
            let Some(cell) = buf.cell_mut((area.x + x, area.y + y)) else {
                continue;
            };
            cell.set_char(char::from_u32(0x2800 + u32::from(bits)).unwrap_or(' '));
            if let Some(fg) = fg {
                cell.set_fg(fg);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::rgb;

    #[test]
    fn dots_go_eight_to_a_cell_and_lines_join_them() {
        let mut lines = Braille::new(3, 2);
        lines.dot(0, 0, rgb(9, 9, 9));
        lines.dot(1, 3, rgb(9, 9, 9));
        lines.dot(-1, 0, rgb(9, 9, 9));
        lines.line((0, 4), (5, 4), rgb(7, 7, 7));
        let mut buf = Buffer::empty(Rect::new(0, 0, 4, 2));
        buf[(3, 0)].set_symbol("x");
        lines.render(buf.area, &mut buf);
        assert_eq!(buf[(0, 0)].symbol(), "⢁");
        assert_eq!(buf[(0, 1)].symbol(), "⠉");
        assert_eq!(buf[(2, 1)].fg, rgb(7, 7, 7));
        assert_eq!(buf[(1, 0)].symbol(), " ");
        assert_eq!(buf[(3, 0)].symbol(), "x");
    }

    #[test]
    fn an_outline_lights_the_edge_and_what_is_marked_filled() {
        let mut lines = Braille::new(4, 2);
        // A box of dots from (1, 1) to (6, 6), with its middle marked filled.
        lines.outline((0.0, 0.0), (8.0, 8.0), |x, y| {
            ((1..=6).contains(&x) && (1..=6).contains(&y))
                .then_some((rgb(5, 5, 5), x == 3 && y == 3))
        });
        assert_eq!(
            lines.bits.iter().map(|b| b.count_ones()).sum::<u32>(),
            20 + 1
        );
    }
}
