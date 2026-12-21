# yozakura-terminal

[English](README.md) | [日本語](README.ja.md)

[![CI](https://github.com/tunapeanuts/yozakura-terminal/actions/workflows/ci.yml/badge.svg)](https://github.com/tunapeanuts/yozakura-terminal/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)
[![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-orange)](https://www.rust-lang.org)

Famous places drawn in the terminal, in colour, half a cell at a time, and slowly moving.
Watch them full screen with the `yozakura` command, or put them behind your own [ratatui](https://ratatui.rs) app as widgets.

![Cherry trees in bloom at night over a moat, with festival stalls along both banks and Tokyo Tower lit orange far off](docs/images/yozakura.png)

Every scene is drawn from geometry alone, with no images or assets: each pixel asks what stands there, nearest first.
The clouds drift, the water shimmers, a flag stirs and petals fall, but nothing blinks.
[How the scenes are drawn](docs/techniques.md) explains the layout, the light, the motion and how it stays cheap, for anyone who wants to draw scenes of their own.

## Install

With Rust:

```sh
cargo install yozakura-terminal
```

With [cargo-binstall](https://github.com/cargo-bins/cargo-binstall), which fetches a prebuilt binary instead of compiling:

```sh
cargo binstall yozakura-terminal
```

Without Rust, download an archive for Linux, macOS or Windows from the [releases](https://github.com/tunapeanuts/yozakura-terminal/releases), unpack it and put `yozakura` on your `PATH`.

The scenes need a terminal that shows 24-bit colour, and the sketches a font with the Braille patterns.

## Watch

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

## Scenes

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

## Use in your app

Add the crate without the viewer and its terminal:

```toml
[dependencies]
yozakura-terminal = { version = "0.1", default-features = false }
```

A `Panorama` fills its area with a scene; run its clock on with the time and the scene moves.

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

The scenes were first drawn as the backgrounds of [notrium](https://github.com/tunapeanuts/notrium), a Markdown editor for the terminal, and are gathered here to be watched and reused on their own.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
