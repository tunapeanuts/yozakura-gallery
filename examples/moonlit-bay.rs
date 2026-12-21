//! A scene of your own, drawn with the tools: a bay under the moon, with
//! hills beyond, a village on the headland and the moon's path on the
//! water. The clouds drift and the water shimmers; nothing blinks.
//!
//! Run it with `cargo run --example moonlit-bay`; any key leaves.

use std::{
    io,
    time::{Duration, Instant},
};

use crossterm::event::{self, Event, KeyEventKind};
use ratatui::style::Color;
use yozakura_terminal::{
    Pixels,
    color::{mix, rgb},
    noise::{hash, noise, noise2},
    shape::{profile, smoothstep},
};

const ZENITH: Color = rgb(8, 10, 34);
const LOW_SKY: Color = rgb(58, 46, 92);
const MOONLIGHT: Color = rgb(250, 242, 216);
const CLOUD: Color = rgb(70, 64, 104);
const HILLS: Color = rgb(30, 30, 58);
const LAND: Color = rgb(12, 12, 24);
const WINDOW: Color = rgb(250, 190, 110);
const SEA: Color = rgb(14, 18, 42);

/// The headland on the left: how far across the picture, and how high
/// above the horizon as a share of the picture's height.
const HEADLAND: [(f64, f64); 5] = [
    (0.0, 0.2),
    (0.16, 0.17),
    (0.27, 0.1),
    (0.33, 0.02),
    (0.37, 0.0),
];

/// The bay, `width` pixels across and `rows` down, at `seconds` on the
/// clock: each pixel asks what stands there, nearest first.
fn moonlit_bay(width: u16, rows: u16, seconds: f64) -> Pixels {
    let bay = Bay::new(f64::from(width), f64::from(rows), seconds);
    Pixels::from_fn(width, rows, |x, row| {
        // The middle of the pixel, so that shapes sit evenly on it.
        bay.pixel(f64::from(x) + 0.5, f64::from(row) + 0.5)
    })
}

/// The bay in a picture `wide` pixels across and `high` down. Everything
/// is placed as a share of the picture, so that it keeps its look at any
/// size.
struct Bay {
    wide: f64,
    high: f64,
    horizon: f64,
    moon: (f64, f64),
    radius: f64,
    seconds: f64,
}

impl Bay {
    fn new(wide: f64, high: f64, seconds: f64) -> Self {
        Self {
            wide,
            high,
            horizon: 0.62 * high,
            // The moon's middle on the middle of a pixel, so that it is
            // round however small.
            moon: ((0.72 * wide).floor() + 0.5, (0.28 * high).floor() + 0.5),
            radius: (0.05 * high).max(2.5),
            seconds,
        }
    }

    fn pixel(&self, x: f64, y: f64) -> Color {
        let headland = self.headland(x);
        if (headland..self.horizon).contains(&y) {
            return if self.window(x, y, headland) {
                WINDOW
            } else {
                LAND
            };
        }
        if y >= self.horizon {
            return self.water(x, y);
        }
        let ridge = self.horizon
            - self.high * (0.04 + 0.06 * noise(x / 18.0, 1) + 0.02 * noise(x / 5.0, 2));
        if y >= ridge {
            // The hills fade into the haze along the horizon.
            let haze = smoothstep(ridge, self.horizon, y);
            return mix(HILLS, LOW_SKY, (0.5 * haze) as f32);
        }
        self.sky(x, y)
    }

    /// How far down the top of the headland lies at `x`.
    fn headland(&self, x: f64) -> f64 {
        self.horizon - self.high * profile(&HEADLAND, x / self.wide)
    }

    /// Whether a window is lit at `(x, y)` on the headland: a few, near
    /// its top, always the same ones.
    fn window(&self, x: f64, y: f64, headland: f64) -> bool {
        (headland + 1.0..headland + 6.0).contains(&y) && hash(x as i64, y as i64, 5) < 0.06
    }

    /// The sky: deep overhead and paler low down, with stars, the moon and
    /// its glow, and thin cloud drifting across it.
    fn sky(&self, x: f64, y: f64) -> Color {
        let mut color = mix(ZENITH, LOW_SKY, (y / self.horizon).powf(1.6) as f32);
        let distance = (x - self.moon.0).hypot(y - self.moon.1);
        if distance < self.radius {
            return MOONLIGHT;
        }
        // Stars only where the sky is dark: high up and away from the moon.
        let dark = smoothstep(0.7 * self.horizon, 0.2 * self.horizon, y)
            * smoothstep(3.0 * self.radius, 6.0 * self.radius, distance);
        let (column, row) = (x as i64, y as i64);
        if hash(column, row, 3) < 0.006 * dark {
            let bright = 0.4 + 0.4 * hash(column, row, 4);
            color = mix(color, MOONLIGHT, bright as f32);
        }
        let glow = 1.0 - smoothstep(self.radius, 7.0 * self.radius, distance);
        color = mix(color, MOONLIGHT, (0.35 * glow * glow) as f32);
        // Cloud in a band around the moon, drifting slowly to the right,
        // lit where it passes near the moon.
        let (high, t) = (self.high, self.seconds);
        let band = smoothstep(0.15 * high, 0.3 * high, y) * smoothstep(0.55 * high, 0.4 * high, y);
        let cloud = smoothstep(0.55, 0.8, noise2(x / 16.0 - t * 0.04, y / 3.0, 7)) * band;
        let lit = mix(CLOUD, MOONLIGHT, (0.6 * glow) as f32);
        mix(color, lit, (0.8 * cloud) as f32)
    }

    /// The water: darkening toward the shore, with the headland mirrored in
    /// it and the moon's path on it, both broken by ripples that run with
    /// the clock.
    fn water(&self, x: f64, y: f64) -> Color {
        let near = (y - self.horizon) / (self.high - self.horizon);
        let mut color = mix(mix(LOW_SKY, SEA, 0.5), SEA, near.sqrt() as f32);
        let row = y.floor();
        let t = self.seconds;
        // The headland upside down, shaken a little from side to side.
        let (shaken, mirrored) = (
            x + 0.8 * (row * 1.3 + t * 0.8).sin(),
            2.0 * self.horizon - y,
        );
        let headland = self.headland(shaken);
        if mirrored >= headland {
            color = mix(color, LAND, 0.7);
            if self.window(shaken, mirrored, headland) {
                color = mix(color, WINDOW, 0.35);
            }
        }
        // The path is narrow far off and widens toward the shore.
        let half = 0.01 * self.wide + 0.06 * self.wide * near;
        let path = smoothstep(half, 0.3 * half, (x - self.moon.0).abs());
        // Ripples: short streaks along each row, sliding to and fro.
        let slide = (t * 0.7 + row * 1.7).sin() + row * 3.1;
        let ripple = noise(x / (2.0 + 6.0 * near) + slide, row as u64);
        let glint = smoothstep(0.55, 0.85, ripple) * path;
        mix(color, MOONLIGHT, (0.85 * glint + 0.08 * path) as f32)
    }
}

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let start = Instant::now();
    let result = loop {
        let seconds = start.elapsed().as_secs_f64();
        let drawn = terminal.draw(|frame| {
            let area = frame.area();
            let bay = moonlit_bay(area.width, 2 * area.height, seconds);
            frame.render_widget(&bay, area);
        });
        if let Err(error) = drawn {
            break Err(error);
        }
        match event::poll(Duration::from_millis(45)) {
            Ok(true) => match event::read() {
                Ok(Event::Key(key)) if key.kind == KeyEventKind::Press => break Ok(()),
                Ok(_) => {}
                Err(error) => break Err(error),
            },
            Ok(false) => {}
            Err(error) => break Err(error),
        }
    };
    ratatui::restore();
    result
}
