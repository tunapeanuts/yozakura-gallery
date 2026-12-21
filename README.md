# yozakura-terminal

[English](README.md) | [日本語](README.ja.md)

[![CI](https://github.com/tunapeanuts/yozakura-terminal/actions/workflows/ci.yml/badge.svg)](https://github.com/tunapeanuts/yozakura-terminal/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)
[![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-orange)](https://www.rust-lang.org)

Let Yozakura bloom in your terminal.

![The yozakura command typed in a terminal window, which then fills with cherry trees in bloom at night over a moat, festival stalls along both banks and Tokyo Tower lit orange far off](docs/images/yozakura.gif)

Tools for drawing scenes that move in the terminal, as [ratatui](https://ratatui.rs) widgets.
A scene is drawn from geometry alone, with no images or assets.

## Draw your own

Follow the way the scenes here are drawn, and any view you like, whether mountains, a town or the sea, comes out with the same calm look.
There are three rules:

1. **Ask each pixel what stands there, nearest first.**
   A pixel asks the ridge, then the moon, then the sky, and takes the colour of the first one there.
2. **Move everything with one clock.**
   Where the clouds are and how the water ripples are worked out from the clock, so holding the clock holds the scene.
   Things drift and shimmer, but nothing blinks.
3. **Use `hash` where you would use random numbers.**
   Which windows are lit and where the stars are come out the same in every frame, so nothing flickers.

```toml
[dependencies]
yozakura-terminal = { version = "0.1", default-features = false }
```

```rust
use ratatui::Frame;
use yozakura_terminal::{
    Pixels,
    color::{mix, rgb},
    noise::{hash, noise, noise2},
    shape::smoothstep,
};

/// A moon over a dark ridge, with stars and thin cloud drifting past.
fn night(width: u16, rows: u16, seconds: f64) -> Pixels {
    let (wide, high) = (f64::from(width), f64::from(rows));
    let moon = (0.7 * wide, 0.3 * high);
    Pixels::from_fn(width, rows, |x, row| {
        let (x, y) = (f64::from(x) + 0.5, f64::from(row) + 0.5);
        // 1. Nearest first: the ridge, then the moon, then the sky.
        if y > high * (0.6 + 0.15 * noise(x / 16.0, 1)) {
            return rgb(12, 12, 24);
        }
        let distance = (x - moon.0).hypot(y - moon.1);
        if distance < 4.0 {
            return rgb(246, 238, 212);
        }
        // 2. The clock moves the clouds.
        let cloud = smoothstep(0.6, 0.8, noise2(x / 14.0 + seconds * 0.05, y / 3.0, 2));
        // 3. The same stars in every frame, where there is no cloud.
        let star = hash(x as i64, y as i64, 3) < 0.005 && cloud == 0.0;
        let sky = mix(rgb(10, 12, 40), rgb(70, 52, 96), (y / high) as f32);
        let sky = if star { rgb(214, 214, 236) } else { sky };
        let glow = 1.0 - smoothstep(4.0, 30.0, distance);
        mix(sky, rgb(200, 190, 214), (0.5 * glow + 0.3 * cloud) as f32)
    })
}

fn draw(frame: &mut Frame, seconds: f64) {
    let area = frame.area();
    frame.render_widget(night(area.width, 2 * area.height, seconds), area);
}
```

Each terminal cell shows two of these pixels, one above the other, so the terminal needs to show 24-bit colour.

| Tool | |
| --- | --- |
| `Pixels` | square pixels, two to a cell |
| `Braille` | fine lines in Braille dots, eight to a cell, to stand behind text |
| `color` | `rgb`, `mix` for skies, haze and glow, and `recolor` to move a drawing into another palette |
| `noise` | `hash`, `noise` and `noise2`: numbers that look random but are the same each time, so that nothing flickers |
| `shape` | `smoothstep` for soft edges, and `profile` for ridges and roofs |

<p align="center"><img src="docs/images/moonlit-bay.png" alt="A bay under the moon, with a village lit on the headland and the moon's path on the water"></p>

[`examples/moonlit-bay.rs`](examples/moonlit-bay.rs) draws a whole scene this way, a bay under the moon: `cargo run --example moonlit-bay`.
[How the scenes are drawn](docs/techniques.md) goes further, from laying out a view that holds at any size to keeping each frame cheap.

## The scenes

Seven scenes drawn with these tools show what they can do.

<table>
  <tr>
    <td width="50%" align="center"><img src="docs/images/mont-saint-michel.png" alt="Mont-Saint-Michel across its still bay at dusk"><br><code>mont-saint-michel</code>: the Mount across its bay at dusk</td>
    <td width="50%" align="center"><img src="docs/images/edinburgh.png" alt="Edinburgh Castle lit gold on its crag beyond the roofs of the town after sunset"><br><code>edinburgh</code>: the castle beyond the roofs after sunset</td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="docs/images/venice.png" alt="The Grand Canal in Venice with the dome of the Salute at its end"><br><code>venice</code>: the Grand Canal under thin cloud</td>
    <td width="50%" align="center"><img src="docs/images/dubrovnik.png" alt="The old town of Dubrovnik and its harbour seen from the hill above"><br><code>dubrovnik</code>: the old town and its harbour on a summer afternoon</td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="docs/images/midnight-tokyo.png" alt="Tokyo Tower lit orange among the lights of the city at midnight, seen from high above"><br><code>midnight-tokyo</code>: Tokyo Tower and the city at midnight</td>
    <td width="50%" align="center"><img src="docs/images/mount-fuji.png" alt="Mount Fuji under snow beyond cherry trees in bloom, with a five-storied pagoda on the right"><br><code>mount-fuji</code>: Mount Fuji beyond cherry blossom on a spring morning</td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="docs/images/yozakura.png" alt="Cherry trees in bloom at night over a moat, with Tokyo Tower far off"><br><code>yozakura</code>: cherry blossom at night along a moat in Tokyo</td>
    <td width="50%"></td>
  </tr>
</table>

A scene of your own can join them: [Adding a scene](docs/techniques.md#adding-a-scene) shows where it goes.

### Watch them

The `yozakura` command shows them full screen.

```sh
cargo install yozakura-terminal
```

[cargo-binstall](https://github.com/cargo-bins/cargo-binstall) fetches a prebuilt binary instead (`cargo binstall yozakura-terminal`).
Without Rust, download an archive for Linux, macOS or Windows from the [releases](https://github.com/tunapeanuts/yozakura-terminal/releases), unpack it and put `yozakura` on your `PATH`.

```sh
yozakura              # cherry blossom at night
yozakura edinburgh    # or any scene by name
yozakura --cycle 60   # a new scene every minute
yozakura --list       # the scenes
```

| Key | |
| --- | --- |
| `→` `l` `n` / `←` `h` `p` | the next or the previous scene |
| `1` to `7` | a scene by its number |
| `s` | the scene in colour or in faint lines |
| `Space` | hold the scene still, or set it moving again |
| `i` | show or hide the caption |
| `q` `Esc` `Ctrl+C` | quit |

`--sketch` starts in faint lines, `--still` starts with the scene held still, and `yozakura --help` lists everything.
The sketches need a font with the Braille patterns.

### Use them in your app

A `Panorama` fills its area with a scene; run its clock on with the time and the scene moves.
The same clock always draws the same picture; the clock on Edinburgh's tower reads it as the time of day, in seconds since midnight.

```rust
use ratatui::Frame;
use yozakura_terminal::{Panorama, Scene};

fn draw(frame: &mut Frame, seconds: f64) {
    let view = Panorama::new(Scene::Edinburgh).clock(seconds);
    frame.render_widget(view, frame.area());
}
```

Each scene is composed around a horizon, by default a third of the way down.
What is worth seeing stands above about `horizon × 17 / 11` rows down, and below that lie water, roofs or ground that a list or a dialog can cover.
Set it with `.horizon(rows)` to fit your layout; [`examples/behind-a-list.rs`](examples/behind-a-list.rs) puts a list over the foreground this way (`cargo run --example behind-a-list`).

A `Sketch` draws a few of the same landmarks in faint Braille lines, meant to stand behind text on the scene's dark ground, `Scene::ground()`.
It draws only its dots and leaves every other cell as it is.

```rust
use ratatui::{Frame, style::Style};
use yozakura_terminal::{Scene, Sketch};

fn draw(frame: &mut Frame, seconds: f64) {
    let area = frame.area();
    frame.buffer_mut().set_style(area, Style::new().bg(Scene::Venice.ground()));
    frame.render_widget(Sketch::new(Scene::Venice).clock(seconds), area);
    // ... then the text over it
}
```

What holds still in a panorama is worked out once for each size and kept, so after the first frame each costs a millisecond or two.
Redraw about every 45 ms to keep the motion smooth.

## Where the scenes come from

The scenes were first drawn as the backgrounds of [notrium](https://github.com/tunapeanuts/notrium), a Markdown editor for the terminal, and the tools here were taken out of them.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
