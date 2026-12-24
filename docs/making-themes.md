# Making a theme

[日本語](making-themes.ja.md)

A theme is one Rust file in [`themes/`](../themes/): a scene that fills the terminal, drawn with [Ratatui](https://ratatui.rs) and this crate, and, if you like, the colours, the mark and the buildings that [notrium](https://github.com/tunapeanuts/notrium) takes from it.
The gallery builds every file there into its app, and notrium loads the same file as it is.
[`themes/moonlit-bay.rs`](../themes/moonlit-bay.rs) is a whole theme to start from, and the other files there, the places notrium comes with, show how far the same form goes.

## The basic form

This is a whole theme: a lake at dawn, with mist drifting over the water.

```rust
//! A lake at dawn under a sky going from blue to gold. Mist drifts over
//! the water, and nothing blinks.

use yozakura_gallery::{
    Pixels,
    color::{mix, rgb},
    noise::noise2,
    shape::smoothstep,
};

/// What the gallery finds it by.
const TAGS: [&str; 3] = ["dawn", "lake", "mist"];

/// The scene: `width` pixels across and `rows` down, its horizon `horizon`
/// pixels down, at `seconds` on the clock.
fn panorama(width: u16, rows: u16, horizon: u16, seconds: f64) -> Pixels {
    let horizon = f64::from(horizon.max(1));
    Pixels::from_fn(width, rows, |x, row| {
        // The middle of the pixel, so that shapes sit evenly on it.
        let (x, y) = (f64::from(x) + 0.5, f64::from(row) + 0.5);
        // Nearest first: the water below the horizon, with mist over it.
        if y > horizon {
            let mist = smoothstep(0.5, 0.8, noise2(x / 20.0 + seconds * 0.03, y / 4.0, 1));
            return mix(rgb(40, 52, 70), rgb(170, 176, 184), (0.4 * mist) as f32);
        }
        // Then the sky, blue at the top and gold at the horizon.
        mix(rgb(70, 90, 140), rgb(240, 190, 140), (y / horizon) as f32)
    })
}
```

Saved as `themes/lake-at-dawn.rs`, it is the theme `lake-at-dawn`: the file's name without `.rs`, in lower-case letters, digits and hyphens, and not the name of another theme there.
The file needs no `Cargo.toml` and no `main`, as the gallery and notrium both bring Ratatui and this crate, and its items need not be `pub`.
`cargo run -- --new lake-at-dawn` writes this lake to `themes/lake-at-dawn.rs`, to start from.

| Item | What it gives | Left out |
| --- | --- | --- |
| `//!` lines | what it shows; the first sentence is its title in the gallery | (needed) |
| `fn panorama(width: u16, rows: u16, horizon: u16, seconds: f64) -> Pixels` | the scene | (needed) |
| `const TAGS: [&str; N]` | the words the gallery finds it by | (needed in the gallery) |
| `const AUTHOR: &str` | who made it, by their GitHub name without `@`, which the gallery's page shows and links to | no name |
| `fn page(width: u16, height: u16, seconds: f64) -> Braille` | faint lines behind notrium's page | nothing |
| `const MARK: [&str; 4]` | the mark beside the name in notrium's header | a hill under a star |
| `const PALETTE: [Color; 13]` | what notrium's thirteen stone colours become | the stone colours |
| `const ARCHITECTURE: &str` | the [ui](making-ui.md) notrium draws its Graph with: the name of a file in [`ui/`](../ui/), such as `"european"` or `"japanese"` | `"european"` |

The gallery shows `page` with `s` and draws its own panel in the theme's `PALETTE` while the theme stands behind it.
`panorama` and `page` may also give any other Ratatui widget, which is then drawn over the whole area, as in [`themes/mont-saint-michel.rs`](../themes/mont-saint-michel.rs).
notrium's [Writing a theme](https://github.com/tunapeanuts/notrium/blob/main/docs/themes.md) says where it uses each of them.

## Drawing it well

### The three rules

Every theme here is drawn by the same three rules, and anything drawn by them comes out with the same calm look.

1. Ask each pixel what stands there, nearest first, and take the colour of the first one there.
   In the lake, the water comes before the sky.
2. Move everything with one clock, `seconds`.
   The same clock always draws the same picture, so that holding the clock holds the picture; things drift and shimmer, but nothing blinks.
3. Use `noise::hash` where you would use random numbers.
   The same windows are then lit and the same stars shine in every frame, and nothing flickers.

### Lay it out around the horizon

`rows` and `horizon` count pixels, two to a row of the terminal.
notrium puts the horizon about a quarter of the way down, and the gallery a third of the way down full screen and a quarter behind its list.
What is worth seeing stands above about half again as far down as the horizon, as lists and panels cover what lies below.
Place everything as a share of the sky or of the picture, never at a fixed pixel, so that the theme keeps its look from 60 × 20 cells to 240 × 66.

### Keep it quick

notrium and the gallery ask for the panorama about twenty times a second while it moves.
A sum of a few `noise` calls for each pixel is cheap; what holds still and costs more, such as the shape of a town, is better worked out once for each size and kept.
[How the themes are drawn](techniques.md#keeping-it-cheap) shows how the themes here do it.

### Faint lines behind the page

`page` draws in Braille dots over notrium's page, whose ground is `PALETTE[1]`.
Lines a little lighter than that colour stay faint behind the text; `color::mix(PALETTE[1], light, 0.2)` is a good start.

### Tags

Give three to six tags: the time of day, the season, what is in it and where it is, such as `night`, `spring`, `cherry-blossom` or `japan`.
Write them in lower case, with hyphens between words, and reuse the tags the other themes have, so that a search for `#night` finds them together.

## What a theme may use

notrium builds a theme with Ratatui and this crate alone, and draws it in a terminal, so a theme keeps to what draws:

- From Ratatui, the modules `buffer`, `layout`, `style`, `symbols`, `text` and `widgets`; all of this crate; and from `std`, the modules that only compute, such as `f64::consts`, `cell`, `rc`, `ops`, `iter`, `cmp` and `collections`.
  A path begins with one of these crates, a type, `self` or `super`, so bring in a function or a constant by its own name.
- The macros `vec!`, `matches!`, `format!`, `write!`, `thread_local!`, and `assert!`, `panic!` and their kin.
- The attributes for documents, lints and tests, `#[derive]` of the standard traits, and `#[inline]`.
- Nothing beyond its own file: no `mod` that brings in another, no `unsafe` or `extern`, and no characters that do not show, such as control characters.

`build.rs` checks every file in `themes/` and `ui/` before the gallery is built, and names the line of anything else.

## Watching it

```sh
cargo run -- lake-at-dawn                  # full screen
cargo run -- lake-at-dawn --sketch         # the lines behind notrium's page
cargo run -- lake-at-dawn --png lake.png   # a picture of it, as a PNG
cargo run                                  # in the gallery: search for it, and b puts it behind
```

A picture shows how the theme lays out at a size without a terminal that size: `--size 80x24` draws it as a small terminal shows it, and `--scale 4` makes each pixel four across.

The compiler reports mistakes in a copy of the file under `target/`, with the line numbers of the file itself.
`cargo test` checks every theme: that it says what it shows, has tags, gives notrium what it reads, and fills its area at any size without panicking.
Before a pull request, also run `rustfmt --edition 2024 themes/lake-at-dawn.rs` and `cargo clippy --all-targets`.

## Using it in notrium

Put the file in `~/.config/notrium/themes/` (the `themes` folder beside notrium's `config.toml`) and start notrium.
notrium builds it the first time, which can take a minute, and `t` or `Ctrl+T` then comes to it after the themes notrium has; `--theme lake-at-dawn` starts with it.
notrium's [Writing a theme](https://github.com/tunapeanuts/notrium/blob/main/docs/themes.md#building-and-mistakes) says what happens when the file does not build.

## Adding it to the gallery

Open a pull request that adds the file to `themes/`.
The gallery lists it among the others and shows it at random behind its list, and CI checks it as above.
Once it is in the gallery, `notrium --add-theme lake-at-dawn` takes it into notrium.
[The gallery's page](https://tunapeanuts.github.io/yozakura-gallery/) is written again from `themes/` whenever main changes, so the theme is on it from then, with a picture drawn from the file; nothing else needs adding.
It also gets a discussion on GitHub, where a ❤️ on the post counts as a like on the page.
