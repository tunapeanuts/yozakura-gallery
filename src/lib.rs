//! Tools for drawing scenes that move in the terminal, as widgets for
//! [ratatui], and seven scenes drawn with them: the library of
//! yozakura-gallery, whose app searches and shows these scenes and the
//! themes drawn the same way.
//!
//! # Drawing
//!
//! Follow the way the scenes here are drawn, and any view, whether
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
//! [`themes/moonlit-bay.rs`][bay].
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
//!
//! How the scenes use them, from laying out a view to keeping each frame
//! cheap, is in [How the scenes are drawn][guide].
//!
//! # The scenes
//!
//! Seven scenes, drawn with these tools, show what they can do. Each is a
//! [`Scene`], and can be used as it is: a [`Panorama`] fills its area with
//! the whole view of one, and a [`Sketch`] draws a few of its landmarks in
//! faint Braille lines. Both
//! take a clock in seconds, and the scene moves as it runs on: clouds
//! drift, water shimmers, a flag stirs, petals fall. Nothing blinks.
//!
//! ```no_run
//! use ratatui::Frame;
//! use yozakura_gallery::{Panorama, Scene};
//!
//! fn draw(frame: &mut Frame, seconds: f64) {
//!     let view = Panorama::new(Scene::Yozakura).clock(seconds);
//!     frame.render_widget(view, frame.area());
//! }
//! ```
//!
//! The panoramas need a terminal that shows 24-bit colour, and the sketches
//! a font with the Braille patterns. What holds still in a panorama is
//! worked out once for each size and kept, so after the first frame each
//! one costs about a millisecond or two.
//!
//! [ratatui]: https://ratatui.rs
//! [guide]: https://github.com/tunapeanuts/yozakura-gallery/blob/main/docs/techniques.md
//! [bay]: https://github.com/tunapeanuts/yozakura-gallery/blob/main/themes/moonlit-bay.rs

use std::{error::Error, fmt, str::FromStr};

use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};

mod braille;
pub mod color;
pub mod noise;
mod pixels;
mod scenes;
pub mod shape;

pub use braille::Braille;
pub use pixels::Pixels;
use scenes::{
    dubrovnik, edinburgh, midnight_tokyo, mont_saint_michel, mount_fuji, stone, venice, yozakura,
};

/// A place, and the hour it is seen at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Scene {
    /// Mont-Saint-Michel across its bay at dusk, seen from the causeway,
    /// the still water holding its reflection.
    MontSaintMichel,
    /// Edinburgh Castle lit gold on its crag above the roofs of the town,
    /// seen from a hill just after sunset.
    Edinburgh,
    /// The Grand Canal in Venice under thin cloud, looking down it to the
    /// dome of the Salute.
    Venice,
    /// The old town of Dubrovnik and its harbour on a summer afternoon,
    /// seen from the hillside to the east.
    Dubrovnik,
    /// Tokyo Tower among the lights of the city at midnight, seen from high
    /// in a tower.
    MidnightTokyo,
    /// Mount Fuji beyond cherry trees in bloom and a five-storied pagoda,
    /// on a spring morning.
    MountFuji,
    /// Cherry blossom at night along a moat in Tokyo, with festival stalls
    /// on the banks and Tokyo Tower far off.
    #[default]
    Yozakura,
}

impl Scene {
    /// Every scene, in the order [`Scene::next`] goes through them.
    pub const ALL: [Self; 7] = [
        Self::MontSaintMichel,
        Self::Edinburgh,
        Self::Venice,
        Self::Dubrovnik,
        Self::MidnightTokyo,
        Self::MountFuji,
        Self::Yozakura,
    ];

    /// Its name in lower case with hyphens, as [`Scene::from_str`] reads it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::MontSaintMichel => "mont-saint-michel",
            Self::Edinburgh => "edinburgh",
            Self::Venice => "venice",
            Self::Dubrovnik => "dubrovnik",
            Self::MidnightTokyo => "midnight-tokyo",
            Self::MountFuji => "mount-fuji",
            Self::Yozakura => "yozakura",
        }
    }

    /// What it shows, in a few words.
    pub const fn title(self) -> &'static str {
        match self {
            Self::MontSaintMichel => "Mont-Saint-Michel across its bay at dusk",
            Self::Edinburgh => "Edinburgh Castle above the roofs of the town after sunset",
            Self::Venice => "The Grand Canal in Venice under thin cloud",
            Self::Dubrovnik => "The old town of Dubrovnik and its harbour on a summer afternoon",
            Self::MidnightTokyo => "Tokyo Tower among the lights of the city at midnight",
            Self::MountFuji => "Mount Fuji beyond cherry trees in bloom on a spring morning",
            Self::Yozakura => "Cherry blossom at night along a moat in Tokyo",
        }
    }

    /// The scene after it, the last going round to the first.
    pub fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    /// The scene before it, the first going round to the last.
    pub fn previous(self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    /// The dark ground its [`Sketch`] is drawn to stand on.
    pub fn ground(self) -> Color {
        stone::ink(self, stone::NAVE)
    }

    fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|&scene| scene == self)
            .unwrap_or(0)
    }
}

impl fmt::Display for Scene {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Scene {
    type Err = ParseSceneError;

    /// Reads a scene's [name](Scene::name), in any case, with hyphens,
    /// underscores or spaces between its words; `tokyo` and `fuji` will
    /// do for the two in Japan.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let name: String = value
            .trim()
            .chars()
            .map(|c| match c {
                '_' | ' ' => '-',
                c => c.to_ascii_lowercase(),
            })
            .collect();
        match name.as_str() {
            "tokyo" => return Ok(Self::MidnightTokyo),
            "fuji" => return Ok(Self::MountFuji),
            _ => {}
        }
        Self::ALL
            .into_iter()
            .find(|scene| scene.name() == name)
            .ok_or_else(|| ParseSceneError(value.to_owned()))
    }
}

/// A name that is not one of the scenes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseSceneError(String);

impl fmt::Display for ParseSceneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown scene `{}`; the scenes are ", self.0)?;
        for (i, scene) in Scene::ALL.iter().enumerate() {
            let between = match i {
                0 => "",
                _ if i + 1 == Scene::ALL.len() => " and ",
                _ => ", ",
            };
            write!(f, "{between}{scene}")?;
        }
        Ok(())
    }
}

impl Error for ParseSceneError {}

/// The whole view of a scene in colour, filling its area: a widget.
///
/// Each cell is two pixels, drawn as `▀` with the upper pixel's colour in
/// front and the lower one's behind, so the terminal needs 24-bit colour.
/// The view is composed around its [horizon](Panorama::horizon): what is
/// worth seeing stands above about half again as far down, and below that
/// lie water, roofs or ground that a list or a dialog can cover. An area
/// narrower than 24 cells or shorter than 6 is left as it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Panorama {
    scene: Scene,
    clock: f64,
    horizon: Option<u16>,
}

impl Panorama {
    /// The view of `scene`, its clock at 0 and its horizon a third of the
    /// way down.
    pub const fn new(scene: Scene) -> Self {
        Self {
            scene,
            clock: 0.0,
            horizon: None,
        }
    }

    /// Sets the clock, in seconds: run it on with the time and the scene
    /// moves, hold it and the scene holds still. The same clock always
    /// draws the same picture. The clock on Edinburgh's tower reads it as
    /// the time of day, in seconds since midnight; start the clock there
    /// for the tower to show the hour it is.
    #[must_use]
    pub const fn clock(mut self, seconds: f64) -> Self {
        self.clock = seconds;
        self
    }

    /// Sets how many rows down the area the view's horizon lies, roughly;
    /// each scene places its landmarks around it. By default it is a third
    /// of the way down.
    #[must_use]
    pub const fn horizon(mut self, rows: u16) -> Self {
        self.horizon = Some(rows);
        self
    }
}

impl Widget for Panorama {
    fn render(self, area: Rect, buf: &mut Buffer) {
        (&self).render(area, buf);
    }
}

impl Widget for &Panorama {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }
        let horizon = self.horizon.unwrap_or(area.height / 3);
        let panorama = match self.scene {
            Scene::MontSaintMichel => mont_saint_michel::panorama,
            Scene::Edinburgh => edinburgh::panorama,
            Scene::Venice => venice::panorama,
            Scene::Dubrovnik => dubrovnik::panorama,
            Scene::MidnightTokyo => midnight_tokyo::panorama,
            Scene::MountFuji => mount_fuji::panorama,
            Scene::Yozakura => yozakura::panorama,
        };
        panorama(buf, area, horizon, self.clock);
    }
}

/// A few landmarks of a scene in faint Braille lines, to stand behind
/// text: a widget.
///
/// Only the dots are drawn, each cell with dots in it taking their colour;
/// every other cell is left as it is, so the sketch shows through wherever
/// the text leaves room. The colours are meant for the scene's
/// [ground](Scene::ground). An area narrower than 24 cells or shorter than
/// 8 is left as it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sketch {
    scene: Scene,
    clock: f64,
}

impl Sketch {
    /// The sketch of `scene`, its clock at 0.
    pub const fn new(scene: Scene) -> Self {
        Self { scene, clock: 0.0 }
    }

    /// Sets the clock, in seconds, as for [`Panorama::clock`].
    #[must_use]
    pub const fn clock(mut self, seconds: f64) -> Self {
        self.clock = seconds;
        self
    }
}

impl Widget for Sketch {
    fn render(self, area: Rect, buf: &mut Buffer) {
        (&self).render(area, buf);
    }
}

impl Widget for &Sketch {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }
        let sketch = match self.scene {
            Scene::MontSaintMichel => mont_saint_michel::sketch,
            Scene::Edinburgh => edinburgh::sketch,
            Scene::Venice => venice::sketch,
            Scene::Dubrovnik => dubrovnik::sketch,
            Scene::MidnightTokyo => midnight_tokyo::sketch,
            Scene::MountFuji => mount_fuji::sketch,
            Scene::Yozakura => yozakura::sketch,
        };
        // Drawn on a layer of its own first, so that only its dots reach
        // the buffer, in the scene's colours.
        let mut layer = Buffer::empty(area);
        sketch(&mut layer, area, self.clock);
        for position in area.positions() {
            let drawn = &layer[position];
            let dots = drawn
                .symbol()
                .chars()
                .any(|c| ('\u{2801}'..='\u{28ff}').contains(&c));
            if dots && let Some(cell) = buf.cell_mut(position) {
                cell.set_symbol(drawn.symbol())
                    .set_fg(stone::ink(self.scene, drawn.fg));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panorama(scene: Scene, width: u16, height: u16, clock: f64) -> Buffer {
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        Panorama::new(scene).clock(clock).render(area, &mut buffer);
        buffer
    }

    #[test]
    fn names_read_back_and_scenes_go_round() {
        let mut scene = Scene::MontSaintMichel;
        for &expected in &Scene::ALL {
            assert_eq!(scene, expected);
            assert_eq!(scene.name().parse(), Ok(scene));
            assert_eq!(scene.next().previous(), scene);
            scene = scene.next();
        }
        assert_eq!(scene, Scene::MontSaintMichel);
        assert_eq!("Midnight_Tokyo".parse(), Ok(Scene::MidnightTokyo));
        assert_eq!(" mount fuji ".parse(), Ok(Scene::MountFuji));
        assert_eq!("fuji".parse(), Ok(Scene::MountFuji));
        let error = "atlantis".parse::<Scene>().unwrap_err().to_string();
        assert!(error.contains("`atlantis`") && error.ends_with("mount-fuji and yozakura"));
    }

    #[test]
    fn every_panorama_fills_its_area_in_colour_at_every_size() {
        for scene in Scene::ALL {
            for (width, height) in [(240, 66), (160, 45), (100, 30), (60, 20), (24, 6)] {
                let buffer = panorama(scene, width, height, 12.5);
                for cell in buffer.content() {
                    assert!(
                        matches!(cell.bg, Color::Rgb(..)),
                        "{scene} {width}x{height}"
                    );
                    let symbol = cell.symbol();
                    let braille = symbol
                        .chars()
                        .all(|c| ('\u{2800}'..='\u{28ff}').contains(&c));
                    assert!(symbol == " " || symbol == "▀" || braille, "{symbol}");
                }
            }
        }
    }

    #[test]
    fn a_panorama_too_small_is_left_alone_and_one_off_the_buffer_is_cut() {
        for scene in Scene::ALL {
            let small = panorama(scene, 23, 5, 0.0);
            assert!(small.content().iter().all(|cell| cell.bg == Color::Reset));
            let mut buffer = Buffer::empty(Rect::new(0, 0, 40, 12));
            Panorama::new(scene).render(Rect::new(10, 4, 80, 40), &mut buffer);
            assert_eq!(buffer[(0, 0)].bg, Color::Reset);
            assert!(matches!(buffer[(39, 11)].bg, Color::Rgb(..)), "{scene}");
        }
    }

    #[test]
    fn a_panorama_is_the_same_each_time_and_moves_only_a_little() {
        for scene in Scene::ALL {
            let (a, b) = (
                panorama(scene, 120, 36, 30.0),
                panorama(scene, 120, 36, 30.0),
            );
            assert_eq!(a, b, "{scene}");
            let later = panorama(scene, 120, 36, 30.05);
            let changed = a
                .content()
                .iter()
                .zip(later.content())
                .filter(|(a, b)| a != b)
                .count();
            // Water shimmers and petals fall, but the scene is not drawn
            // anew: most of it holds still from one frame to the next.
            assert!(changed < a.content().len() / 2, "{scene}: {changed}");
        }
    }

    #[test]
    fn a_sketch_draws_only_dots_and_leaves_the_rest() {
        for scene in Scene::ALL {
            let area = Rect::new(0, 0, 100, 30);
            let mut buffer = Buffer::empty(area);
            buffer[(50, 15)].set_symbol("x");
            Sketch::new(scene).clock(3.0).render(area, &mut buffer);
            let dotted = buffer
                .content()
                .iter()
                .filter(|cell| cell.symbol() != " " && cell.symbol() != "x")
                .count();
            assert!(dotted > 40, "{scene}: {dotted}");
            for cell in buffer.content() {
                assert_eq!(cell.bg, Color::Reset, "{scene}");
            }
            assert_ne!(scene.ground(), Color::Reset);
        }
    }
}
