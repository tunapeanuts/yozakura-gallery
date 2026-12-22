//! Tools for drawing scenes that move in the terminal, as widgets for
//! [ratatui]: the library of yozakura-gallery, whose themes are each a
//! scene drawn with them in one Rust file.
//!
//! # Drawing
//!
//! Follow the way the themes here are drawn, and any view, whether
//! mountains, a town or the sea, comes out with the same calm look. There
//! are three rules:
//!
//! 1. Ask each pixel what stands there, nearest first, and take the colour
//!    of the first one there: [`Pixels::from_fn`] asks a function for each
//!    pixel.
//! 2. Move everything with one clock, so that holding the clock holds the
//!    scene. Things drift and shimmer, but nothing blinks.
//! 3. Use [`hash`](noise::hash) where you would use random numbers, so
//!    that the same windows are lit and the same stars shine in every
//!    frame, and nothing flickers.
//!
//! ```
//! use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};
//! use yozakura_gallery::{
//!     Pixels,
//!     color::{mix, rgb},
//!     noise::{hash, noise, noise2},
//!     shape::smoothstep,
//! };
//!
//! /// A moon over a dark ridge, with stars and thin cloud drifting past.
//! fn night(width: u16, rows: u16, seconds: f64) -> Pixels {
//!     let (wide, high) = (f64::from(width), f64::from(rows));
//!     let moon = (0.7 * wide, 0.3 * high);
//!     Pixels::from_fn(width, rows, |x, row| {
//!         let (x, y) = (f64::from(x) + 0.5, f64::from(row) + 0.5);
//!         // 1. Nearest first: the ridge, then the moon, then the sky.
//!         if y > high * (0.6 + 0.15 * noise(x / 16.0, 1)) {
//!             return rgb(12, 12, 24);
//!         }
//!         let distance = (x - moon.0).hypot(y - moon.1);
//!         if distance < 4.0 {
//!             return rgb(246, 238, 212);
//!         }
//!         // 2. The clock moves the clouds.
//!         let cloud = smoothstep(0.6, 0.8, noise2(x / 14.0 + seconds * 0.05, y / 3.0, 2));
//!         // 3. The same stars in every frame, where there is no cloud.
//!         let star = hash(x as i64, y as i64, 3) < 0.005 && cloud == 0.0;
//!         let sky = mix(rgb(10, 12, 40), rgb(70, 52, 96), (y / high) as f32);
//!         let sky = if star { rgb(214, 214, 236) } else { sky };
//!         let glow = 1.0 - smoothstep(4.0, 30.0, distance);
//!         mix(sky, rgb(200, 190, 214), (0.5 * glow + 0.3 * cloud) as f32)
//!     })
//! }
//!
//! let area = Rect::new(0, 0, 100, 30);
//! let mut buf = Buffer::empty(area);
//! night(area.width, 2 * area.height, 12.0).render(area, &mut buf);
//! assert!(matches!(buf[(0, 0)].bg, Color::Rgb(..)));
//! ```
//!
//! Each terminal cell shows two of these pixels, one above the other, as
//! `▀` with the upper pixel's colour in front and the lower one's behind,
//! so the terminal needs to show 24-bit colour.
//!
//! A whole scene drawn this way, a bay under the moon, is the theme
//! [`themes/moonlit-bay.rs`][bay], and the other themes in
//! [`themes/`][themes] are drawn with the same tools.
//!
//! The rest of the tools are small:
//!
//! - [`color`] names colours and mixes them, for skies, haze and glow.
//! - [`noise`] gives numbers that look random but are the same each time,
//!   for which windows are lit and where the ripples run, so that nothing
//!   flickers from one frame to the next.
//! - [`shape`] gives soft edges and lines through a few points, for
//!   ridges and roofs.
//! - [`Braille`] draws fine lines in Braille dots, to stand behind text.
//! - [`town`] holds what the ui files in [`ui/`][ui] draw notrium's Graph
//!   with: the kinds of building and the parts of each, and a pen that
//!   draws a building in Braille dots.
//!
//! How the themes use them, from laying out a view to keeping each frame
//! cheap, is in [How the themes are drawn][guide].
//!
//! [ratatui]: https://ratatui.rs
//! [guide]: https://github.com/tunapeanuts/yozakura-gallery/blob/main/docs/techniques.md
//! [bay]: https://github.com/tunapeanuts/yozakura-gallery/blob/main/themes/moonlit-bay.rs
//! [themes]: https://github.com/tunapeanuts/yozakura-gallery/tree/main/themes
//! [ui]: https://github.com/tunapeanuts/yozakura-gallery/tree/main/ui

mod braille;
pub mod color;
pub mod noise;
mod pixels;
pub mod shape;
pub mod town;

pub use braille::Braille;
pub use pixels::Pixels;
