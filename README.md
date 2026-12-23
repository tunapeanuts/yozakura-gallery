# yozakura-gallery

[English](README.md) | [日本語](README.ja.md)

[![CI](https://github.com/tunapeanuts/yozakura-gallery/actions/workflows/ci.yml/badge.svg)](https://github.com/tunapeanuts/yozakura-gallery/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)
[![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-orange)](https://www.rust-lang.org)

A gallery of themes that move in the terminal.
Every theme here is on [the gallery's page](https://tunapeanuts.github.io/yozakura-gallery/), which grows as themes are added.

![The yozakura-gallery app in a terminal: yozakura-gallery is typed at the prompt, and the gallery opens over Tokyo Tower and the lights of the city at midnight. The choice moves up the list through Edinburgh to Dubrovnik, a search for night leaves three, and moonlit-bay is shown full screen, a bay under the moon; the right arrow brings cherry blossom at night in Tokyo. q goes back to the gallery, b puts the blossom behind it, and q brings the prompt back](docs/images/gallery.gif)

Everything here is drawn from geometry alone, with no images or assets:

- **Themes**, in [`themes/`](themes/): one Rust file each, a scene that fills the terminal, from Mont-Saint-Michel at dusk to cherry blossom at night in Tokyo. [notrium](https://github.com/tunapeanuts/notrium) can take each of them as its theme.
- **The app**, `yozakura-gallery`: search the themes by name, by what they show or by tag, and watch any of them full screen, while one of them, chosen at random, stands behind the list.
- **The tools** they are drawn with, as [ratatui](https://ratatui.rs) widgets, and [a guide to making a theme](docs/making-themes.md).

## The app

```sh
cargo install yozakura-gallery
```

[cargo-binstall](https://github.com/cargo-bins/cargo-binstall) fetches a prebuilt binary instead (`cargo binstall yozakura-gallery`).
Without Rust, download an archive for Linux, macOS or Windows from the [releases](https://github.com/tunapeanuts/yozakura-gallery/releases), unpack it and put `yozakura-gallery` on your `PATH`.

```sh
yozakura-gallery                   # the gallery
yozakura-gallery moonlit-bay       # one of them full screen
yozakura-gallery --cycle 60        # full screen, the next one every minute
yozakura-gallery --search night    # list those that match
yozakura-gallery --list            # list them all, with their tags
```

In the gallery:

| Key | |
| --- | --- |
| `↑` `↓` `k` `j` | choose |
| `/` | search by name, by what it shows, or by `#tag` |
| `Enter` | watch it full screen |
| `b` | put it behind the list |
| `r` | put another behind, at random |
| `q` `Esc` `Ctrl+C` | quit |

Full screen:

| Key | |
| --- | --- |
| `→` `l` `n` / `←` `h` `p` | the next or the previous |
| `1` to `9` | one by its number |
| `s` | in colour or in faint lines |
| `Space` | hold it still, or set it moving again |
| `i` | show or hide the caption |
| `q` `Esc` | back to the gallery |

`--sketch` and `--still` start full screen in faint lines or held still, `--png FILE` writes a picture of it instead, and `yozakura-gallery --help` lists everything.
The app needs a terminal that shows 24-bit colour, and the faint lines a font with the Braille patterns.

## Themes

[The gallery's page](https://tunapeanuts.github.io/yozakura-gallery/) shows every theme here, with what it shows and its tags, and is written again whenever a theme is added.
These are the eight notrium comes with:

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
    <td width="50%" align="center"><img src="docs/images/kiyomizu.png" alt="The great hall of Kiyomizu and its wooden stage, lit up at night over red and orange maples, with a gold maple on the left and the lights of the city far off"><br><code>kiyomizu</code>: the wooden stage of Kiyomizu over autumn maples at night</td>
  </tr>
</table>

notrium comes with these eight, built in from the files here when notrium itself is built, so they need no file in its themes folder: `notrium --theme mount-fuji` starts with one of them.
[`moonlit-bay`](themes/moonlit-bay.rs), a bay under the moon, is the example in [Draw with the library](#draw-with-the-library) below.
To use moonlit-bay or another theme notrium does not come with, run `notrium --add-theme moonlit-bay`: notrium puts its file in `~/.config/notrium/themes/` and builds it, which can take a minute the first time, and `t` or `Ctrl+T` then comes to it after notrium's own themes.
`notrium --add-theme` alone lists the themes here.

A theme of your own is one Rust file with a function that gives the colour of each pixel.
[Making a theme](docs/making-themes.md) gives the basic form, the tips for drawing it well, and how to watch it in the app.
To add it to the gallery, open a pull request that adds it to `themes/`.

<details>
<summary>For notrium users: the uis of the Graph</summary>

The files in [`ui/`](ui/) draw notrium's Graph, the screen where it shows a vault as a town: [`european.rs`](ui/european.rs), Gothic, Baroque and Romanesque fronts of stone, and [`japanese.rs`](ui/japanese.rs), castles, halls and houses under wide roofs.
notrium comes with both, and draws the Graph with the one the theme names in its `ARCHITECTURE`; `u` on the Graph, or `notrium --ui japanese`, chooses another.
To use a ui of your own, put its file in `~/.config/notrium/ui/`: notrium builds it as it does a theme, and `u` then comes to it after its own two.
A ui here that notrium does not come with is taken with `notrium --add-ui NAME`.
[Making a ui](docs/making-ui.md) says what a ui file holds and how to check it.

In the app, `Tab` turns from the themes to the uis, and `yozakura-gallery --in ui` opens among them.
Each ui is shown with its buildings close up and the town plan it draws.

</details>

## Draw with the library

Follow the way the themes here are drawn, and any view you like, whether mountains, a town or the sea, comes out with the same calm look.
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
yozakura-gallery = { version = "0.1", default-features = false }
```

```rust
use ratatui::Frame;
use yozakura_gallery::{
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

A fuller example is [`themes/moonlit-bay.rs`](themes/moonlit-bay.rs), a bay under the moon drawn with these tools alone.
[How the themes are drawn](docs/techniques.md) goes further, from laying out a view that holds at any size to keeping each frame cheap.

### Use a theme in your app

A theme file is a module like any other: copy it into your app, take it in with `#[path]`, and draw its `panorama` with the time.
It needs only `ratatui` and this crate.

```rust
use ratatui::Frame;

#[allow(dead_code)] // what only notrium and the gallery read
#[path = "themes/edinburgh.rs"]
mod edinburgh;

fn draw(frame: &mut Frame, seconds: f64) {
    let area = frame.area();
    let horizon = area.height / 3;
    // Pixels, two to a cell: twice as many rows, and the horizon twice as far down.
    let view = edinburgh::panorama(area.width, 2 * area.height, 2 * horizon, seconds);
    frame.render_widget(view, area);
}
```

The same clock always draws the same picture; the clock on Edinburgh's tower reads it as the time of day, in seconds since midnight.

Each theme is composed around its horizon.
What is worth seeing stands above about `horizon × 17 / 11` rows down, and below that lie water, roofs or ground that a list or a dialog can cover.
[`examples/behind-a-list.rs`](examples/behind-a-list.rs) puts a list over the foreground this way (`cargo run --example behind-a-list`).

A theme's `page` draws a few of the same landmarks in faint Braille lines, meant to stand behind text on its dark ground, `PALETTE[1]`.
It draws only its dots and leaves every other cell as it is.

```rust
use ratatui::{Frame, style::Style};

#[allow(dead_code)]
#[path = "themes/venice.rs"]
mod venice;

fn draw(frame: &mut Frame, seconds: f64) {
    let area = frame.area();
    frame.buffer_mut().set_style(area, Style::new().bg(venice::PALETTE[1]));
    frame.render_widget(venice::page(area.width, area.height, seconds), area);
    // ... then the text over it
}
```

What holds still in a panorama is worked out once for each size and kept, so after the first frame each costs a millisecond or two.
Redraw about every 45 ms to keep the motion smooth.

## Where the themes come from

The themes of places were first drawn as the backgrounds of [notrium](https://github.com/tunapeanuts/notrium), a Markdown editor for the terminal, and the tools here were taken out of them.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

The font the gallery's page is set in, [Fira Code](https://github.com/tonsky/FiraCode) in `site/fonts/`, is not part of the crate: it is under the [SIL Open Font License 1.1](site/fonts/OFL.txt).
