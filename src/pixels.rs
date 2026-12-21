//! Square pixels, two to a terminal cell.

use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};

use crate::color::mix;

/// A picture of square pixels, drawn two to a cell, one above the other:
/// a widget.
///
/// A terminal cell is about twice as tall as it is wide, so each cell can
/// hold two square pixels. A cell whose two pixels differ is drawn as `▀`,
/// the upper pixel's colour in front and the lower one's behind; a cell
/// whose two pixels match is a space in their colour. The terminal needs
/// 24-bit colour for this.
///
/// Pixels are counted from the top left: `x` across, `row` down. An area
/// `width` cells across and `height` down holds `width` pixels across and
/// `2 * height` down. Sizes are `u16`, as in ratatui; places are `i32`, so
/// that something drawn partly off any edge, such as a petal blown in from
/// the left, can be placed as it is, and what falls outside is let go.
///
/// ```
/// use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
/// use yozakura_terminal::{Pixels, color::{mix, rgb}};
///
/// let area = Rect::new(0, 0, 40, 12);
/// let rows = 2 * area.height;
/// // A sky from deep blue overhead to dusky rose at the foot.
/// let sky = Pixels::from_fn(area.width, rows, |_, row| {
///     mix(rgb(14, 16, 44), rgb(150, 90, 110), row as f32 / f32::from(rows))
/// });
/// let mut buf = Buffer::empty(area);
/// sky.render(area, &mut buf);
/// assert_eq!(buf[(0, 0)].symbol(), "▀");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pixels {
    width: u16,
    rows: u16,
    colors: Vec<Color>,
}

impl Pixels {
    /// `width` pixels across and `rows` down, all `color`.
    pub fn new(width: u16, rows: u16, color: Color) -> Self {
        Self {
            width,
            rows,
            colors: vec![color; usize::from(width) * usize::from(rows)],
        }
    }

    /// `width` pixels across and `rows` down, each the colour `pixel` gives
    /// for its `x` and `row`.
    ///
    /// Drawing a scene as a function of the pixel lets each pixel ask what
    /// stands there, nearest first, and take the colour of the first thing
    /// it finds.
    pub fn from_fn(width: u16, rows: u16, mut pixel: impl FnMut(i32, i32) -> Color) -> Self {
        let mut colors = Vec::with_capacity(usize::from(width) * usize::from(rows));
        for row in 0..i32::from(rows) {
            for x in 0..i32::from(width) {
                colors.push(pixel(x, row));
            }
        }
        Self {
            width,
            rows,
            colors,
        }
    }

    /// How many pixels across.
    pub const fn width(&self) -> u16 {
        self.width
    }

    /// How many pixels down.
    pub const fn rows(&self) -> u16 {
        self.rows
    }

    fn index(&self, x: i32, row: i32) -> Option<usize> {
        let inside =
            (0..i32::from(self.width)).contains(&x) && (0..i32::from(self.rows)).contains(&row);
        inside.then(|| row as usize * usize::from(self.width) + x as usize)
    }

    /// The colour of the pixel at `x` across and `row` down, if there is
    /// one there.
    pub fn get(&self, x: i32, row: i32) -> Option<Color> {
        self.index(x, row).map(|i| self.colors[i])
    }

    /// Paints the pixel at `x` across and `row` down `color`; a pixel
    /// outside the picture is let go.
    pub fn set(&mut self, x: i32, row: i32, color: Color) {
        if let Some(i) = self.index(x, row) {
            self.colors[i] = color;
        }
    }

    /// Paints `color` over the pixel at `x` across and `row` down, `amount`
    /// of the way, as [`mix`] does: for something drawn over the picture,
    /// such as a petal falling in front of it. A pixel outside the picture
    /// is let go.
    pub fn blend(&mut self, x: i32, row: i32, color: Color, amount: f32) {
        if let Some(i) = self.index(x, row) {
            self.colors[i] = mix(self.colors[i], color, amount);
        }
    }
}

impl Widget for Pixels {
    fn render(self, area: Rect, buf: &mut Buffer) {
        (&self).render(area, buf);
    }
}

impl Widget for &Pixels {
    /// Draws the pixels from the top left of `area`, two to a cell. Cells
    /// of `area` beyond the pixels, or beyond the buffer, are left as they
    /// are; a last row of pixels with no row below it fills its cells.
    fn render(self, area: Rect, buf: &mut Buffer) {
        let cells = self.rows.div_ceil(2);
        for y in 0..area.height.min(cells) {
            for x in 0..area.width.min(self.width) {
                let (x, row) = (i32::from(x), 2 * i32::from(y));
                let Some(top) = self.get(x, row) else {
                    continue;
                };
                let bottom = self.get(x, row + 1).unwrap_or(top);
                let Some(cell) = buf.cell_mut((area.x + x as u16, area.y + y)) else {
                    continue;
                };
                cell.set_style(ratatui::style::Style::reset());
                if top == bottom {
                    cell.set_symbol(" ").set_bg(bottom);
                } else {
                    cell.set_symbol("▀").set_fg(top).set_bg(bottom);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::rgb;

    #[test]
    fn two_pixels_go_to_a_cell() {
        let (red, blue) = (rgb(200, 0, 0), rgb(0, 0, 200));
        let mut pixels = Pixels::new(3, 3, red);
        pixels.set(1, 1, blue);
        pixels.set(-1, 0, blue);
        pixels.set(3, 0, blue);
        let mut buf = Buffer::empty(Rect::new(0, 0, 4, 3));
        pixels.render(buf.area, &mut buf);
        assert_eq!((buf[(0, 0)].symbol(), buf[(0, 0)].bg), (" ", red));
        let half = &buf[(1, 0)];
        assert_eq!((half.symbol(), half.fg, half.bg), ("▀", red, blue));
        // The last row has no row below it, and fills its cells.
        assert_eq!((buf[(1, 1)].symbol(), buf[(1, 1)].bg), (" ", red));
        // Beyond the pixels, the buffer is left as it was.
        assert_eq!(buf[(3, 0)].bg, Color::Reset);
        assert_eq!(buf[(0, 2)].bg, Color::Reset);
    }

    #[test]
    fn pixels_are_asked_for_by_place_and_can_be_blended_over() {
        let mut pixels = Pixels::from_fn(4, 2, |x, row| rgb(x as u8 * 10, row as u8 * 10, 0));
        assert_eq!(pixels.get(3, 1), Some(rgb(30, 10, 0)));
        assert_eq!(pixels.get(4, 1), None);
        pixels.blend(3, 1, rgb(130, 10, 100), 0.5);
        assert_eq!(pixels.get(3, 1), Some(rgb(80, 10, 50)));
        assert_eq!((pixels.width(), pixels.rows()), (4, 2));
    }

    #[test]
    fn an_area_off_the_buffer_is_cut() {
        let pixels = Pixels::new(10, 10, rgb(1, 2, 3));
        let mut buf = Buffer::empty(Rect::new(0, 0, 4, 4));
        pixels.render(Rect::new(2, 2, 10, 5), &mut buf);
        assert_eq!(buf[(1, 1)].bg, Color::Reset);
        assert_eq!(buf[(3, 3)].bg, rgb(1, 2, 3));
    }
}
