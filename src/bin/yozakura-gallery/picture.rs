//! Pictures of what the gallery draws, as PNG files, for `--png` and the
//! gallery's web page.
//!
//! Each terminal cell becomes two pixels across and four down, so that a
//! half block's two pixels and a Braille character's eight dots each keep
//! their place: a theme's pixel becomes a square of four.

use ratatui::{buffer::Buffer, layout::Rect, style::Color};

use crate::catalog::Entry;

/// The clock a picture is drawn at, so that it is the same each time.
pub(crate) const CLOCK: f64 = 30.0;

/// A picture: `width` pixels across and `height` down, three bytes to a
/// pixel, red, green and blue, row by row from the top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Picture {
    width: usize,
    height: usize,
    rgb: Vec<u8>,
}

impl Picture {
    /// `entry` drawn `width` cells across and `height` down, as the gallery
    /// shows it full screen: in colour, or in faint lines if `sketch`.
    pub(crate) fn of(entry: Entry, width: u16, height: u16, sketch: bool) -> Self {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        if sketch {
            entry.lines(area, &mut buf, CLOCK);
        } else {
            entry.panorama(area, &mut buf, None, CLOCK);
        }
        Self::from_cells(&buf)
    }

    /// `width` pixels across and `height` down, each the red, green and
    /// blue `pixel` gives for how far across and down it is.
    pub(crate) fn from_fn(
        width: usize,
        height: usize,
        pixel: impl Fn(usize, usize) -> [u8; 3],
    ) -> Self {
        let rgb = (0..width * height)
            .flat_map(|at| pixel(at % width, at / width))
            .collect();
        Self { width, height, rgb }
    }

    /// The cells of `buf` as they look.
    pub(crate) fn from_cells(buf: &Buffer) -> Self {
        let area = buf.area;
        let (width, height) = (2 * usize::from(area.width), 4 * usize::from(area.height));
        let mut rgb = vec![0; 3 * width * height];
        for (index, cell) in buf.content.iter().enumerate() {
            let (column, row) = (
                index % usize::from(area.width),
                index / usize::from(area.width),
            );
            let (fg, bg) = (shade(cell.fg, FG), shade(cell.bg, BG));
            let lit = lit(cell.symbol());
            for (dot, &on) in lit.iter().enumerate() {
                let (x, y) = (2 * column + dot % 2, 4 * row + dot / 2);
                let at = 3 * (y * width + x);
                rgb[at..at + 3].copy_from_slice(if on { &fg } else { &bg });
            }
        }
        Self { width, height, rgb }
    }

    /// Each pixel as a square `scale` pixels across.
    pub(crate) fn scaled(&self, scale: usize) -> Self {
        let scale = scale.max(1);
        let width = self.width * scale;
        let mut rgb = Vec::with_capacity(self.rgb.len() * scale * scale);
        for row in self.rgb.chunks_exact(3 * self.width.max(1)) {
            let mut line = Vec::with_capacity(3 * width);
            for pixel in row.as_chunks::<3>().0 {
                for _ in 0..scale {
                    line.extend_from_slice(pixel);
                }
            }
            for _ in 0..scale {
                rgb.extend_from_slice(&line);
            }
        }
        Self {
            width,
            height: self.height * scale,
            rgb,
        }
    }

    pub(crate) fn width(&self) -> usize {
        self.width
    }

    pub(crate) fn height(&self) -> usize {
        self.height
    }

    /// The picture as a PNG file.
    pub(crate) fn png(&self) -> Vec<u8> {
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut header = Vec::with_capacity(13);
        for side in [self.width, self.height] {
            header.extend(u32::try_from(side).unwrap_or(u32::MAX).to_be_bytes());
        }
        // Eight bits to a colour, red, green and blue, and no interlacing.
        header.extend([8, 2, 0, 0, 0]);
        chunk(&mut png, b"IHDR", &header);
        chunk(&mut png, b"IDAT", &zlib(&self.filtered()));
        chunk(&mut png, b"IEND", &[]);
        png
    }

    /// The rows as PNG stores them, each after the filter it is given: a
    /// row the same as the one above as its difference from it, which is
    /// all zeros, and any other as each byte's difference from the pixel
    /// before it, which is zeros where a colour goes on.
    fn filtered(&self) -> Vec<u8> {
        let stride = 3 * self.width;
        let mut out = Vec::with_capacity((stride + 1) * self.height);
        let mut above: Option<&[u8]> = None;
        for row in self.rgb.chunks_exact(stride.max(1)) {
            if above == Some(row) {
                out.push(2);
                out.extend(std::iter::repeat_n(0, stride));
            } else {
                out.push(1);
                out.extend(
                    row.iter()
                        .enumerate()
                        .map(|(i, &byte)| byte.wrapping_sub(if i < 3 { 0 } else { row[i - 3] })),
                );
            }
            above = Some(row);
        }
        out
    }
}

/// The colour a cell's colour that is not red, green and blue is shown in:
/// the terminal's own, as a dark terminal would show it.
const FG: [u8; 3] = [220, 220, 220];
const BG: [u8; 3] = [0, 0, 0];

fn shade(color: Color, otherwise: [u8; 3]) -> [u8; 3] {
    match color {
        Color::Rgb(r, g, b) => [r, g, b],
        Color::Black => [0, 0, 0],
        Color::White => [255, 255, 255],
        _ => otherwise,
    }
}

/// Which of a cell's eight pixels, two across and four down, row by row,
/// show its foreground: a half block's half, a Braille character's dots,
/// a full block's all. Text shows none, as it cannot be drawn in dots.
fn lit(symbol: &str) -> [bool; 8] {
    let mut chars = symbol.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        return [false; 8];
    };
    match c {
        '▀' => [true, true, true, true, false, false, false, false],
        '▄' => [false, false, false, false, true, true, true, true],
        '█' => [true; 8],
        '\u{2800}'..='\u{28ff}' => {
            let bits = u32::from(c) - 0x2800;
            // The dots by their number in Braille, in the order of the
            // pixels: 1 4 / 2 5 / 3 6 / 7 8.
            [0, 3, 1, 4, 2, 5, 6, 7].map(|dot| bits & (1 << dot) != 0)
        }
        _ => [false; 8],
    }
}

/// Puts a chunk of `kind` holding `data` at the end of `png`.
fn chunk(png: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    png.extend(u32::try_from(data.len()).unwrap_or(u32::MAX).to_be_bytes());
    let start = png.len();
    png.extend(kind);
    png.extend(data);
    let crc = crc32(&png[start..]);
    png.extend(crc.to_be_bytes());
}

/// The CRC-32 PNG checks each chunk with.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// The Adler-32 zlib ends with.
fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1_u32, 0_u32);
    for &byte in bytes {
        a = (a + u32::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    (b << 16) | a
}

/// `data` compressed as zlib, as PNG stores it: one block of deflate's
/// fixed codes, in which a byte repeated is given once and then copied
/// from the byte before it, which is what the filters leave most of.
fn zlib(data: &[u8]) -> Vec<u8> {
    let mut bits = Bits {
        bytes: vec![0x78, 0x01],
        held: 0,
        count: 0,
    };
    // The last block, in the fixed codes.
    bits.put(1, 1);
    bits.put(1, 2);
    let mut at = 0;
    while at < data.len() {
        let byte = data[at];
        bits.literal(byte);
        at += 1;
        let mut run = data[at..].iter().take_while(|&&next| next == byte).count();
        at += run;
        while run >= 3 {
            let length = run.min(258);
            bits.copy(length);
            run -= length;
        }
        for _ in 0..run {
            bits.literal(byte);
        }
    }
    // The end of the block.
    bits.code(0, 7);
    if bits.count > 0 {
        bits.bytes.push(bits.held as u8);
    }
    let mut out = bits.bytes;
    out.extend(adler32(data).to_be_bytes());
    out
}

/// What deflate writes, a bit at a time from the lowest bit of each byte.
struct Bits {
    bytes: Vec<u8>,
    held: u32,
    count: u32,
}

/// Where each copy's length begins, with the bits that give the rest.
const LENGTHS: [(usize, u32); 29] = [
    (3, 0),
    (4, 0),
    (5, 0),
    (6, 0),
    (7, 0),
    (8, 0),
    (9, 0),
    (10, 0),
    (11, 1),
    (13, 1),
    (15, 1),
    (17, 1),
    (19, 2),
    (23, 2),
    (27, 2),
    (31, 2),
    (35, 3),
    (43, 3),
    (51, 3),
    (59, 3),
    (67, 4),
    (83, 4),
    (99, 4),
    (115, 4),
    (131, 5),
    (163, 5),
    (195, 5),
    (227, 5),
    (258, 0),
];

impl Bits {
    /// The lowest `count` bits of `value`, lowest first.
    fn put(&mut self, value: u32, count: u32) {
        self.held |= value << self.count;
        self.count += count;
        while self.count >= 8 {
            self.bytes.push(self.held as u8);
            self.held >>= 8;
            self.count -= 8;
        }
    }

    /// A code `length` bits long, which deflate writes highest bit first.
    fn code(&mut self, code: u32, length: u32) {
        self.put(code.reverse_bits() >> (32 - length), length);
    }

    fn literal(&mut self, byte: u8) {
        match byte {
            0..=143 => self.code(0x30 + u32::from(byte), 8),
            _ => self.code(0x190 + u32::from(byte) - 144, 9),
        }
    }

    /// A copy of `length` bytes, 3 to 258, from one byte back.
    fn copy(&mut self, length: usize) {
        let index = LENGTHS
            .iter()
            .rposition(|&(start, _)| start <= length)
            .unwrap_or(0);
        let (start, extra) = LENGTHS[index];
        let symbol = 257 + index as u32;
        match symbol {
            257..=279 => self.code(symbol - 256, 7),
            _ => self.code(0xc0 + symbol - 280, 8),
        }
        self.put((length - start) as u32, extra);
        // One byte back: the first distance, in five bits and no more.
        self.code(0, 5);
    }
}

#[cfg(test)]
mod tests {
    use ratatui::style::Style;

    use super::*;
    use crate::catalog::Shelf;

    #[test]
    fn the_checks_are_the_known_ones() {
        assert_eq!(crc32(b"IEND"), 0xae42_6082);
        assert_eq!(adler32(b"Wikipedia"), 0x11e6_0398);
    }

    #[test]
    fn each_cell_keeps_its_half_blocks_and_dots() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 3, 1));
        let style = Style::new()
            .fg(Color::Rgb(250, 0, 0))
            .bg(Color::Rgb(0, 0, 250));
        buf.set_string(0, 0, "▀⠁ ", style);
        let picture = Picture::from_cells(&buf);
        assert_eq!((picture.width(), picture.height()), (6, 4));
        let at = |x: usize, y: usize| &picture.rgb[3 * (y * 6 + x)..3 * (y * 6 + x) + 3];
        assert_eq!(at(1, 1), [250, 0, 0]);
        assert_eq!(at(0, 2), [0, 0, 250]);
        // The first dot alone, at the top left.
        assert_eq!(at(2, 0), [250, 0, 0]);
        assert_eq!(at(3, 0), [0, 0, 250]);
        assert_eq!(at(2, 1), [0, 0, 250]);
        assert_eq!(at(5, 3), [0, 0, 250]);
        assert_eq!(lit("⣿"), [true; 8]);
        assert_eq!(
            lit("⡀"),
            [false, false, false, false, false, false, true, false]
        );
        assert_eq!(lit("a"), [false; 8]);
        let big = picture.scaled(3);
        assert_eq!((big.width(), big.height()), (18, 12));
        assert_eq!(&big.rgb[..3], &picture.rgb[..3]);
    }

    #[test]
    fn a_png_holds_the_picture_and_a_plain_one_is_small() {
        let buf = Buffer::empty(Rect::new(0, 0, 160, 45));
        let png = Picture::from_cells(&buf).png();
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR"));
        assert_eq!(&png[16..24], [0, 0, 1, 64, 0, 0, 0, 180]);
        assert!(png.ends_with(b"IEND\xae\x42\x60\x82"));
        assert!(png.len() < 2_000, "{}", png.len());
        let theme = Entry::find(Shelf::Themes, "kiyomizu").expect("it is here");
        let picture = Picture::of(theme, 160, 45, false);
        assert_eq!(picture, Picture::of(theme, 160, 45, false));
        assert!(picture.png().len() < picture.rgb.len());
    }
}
