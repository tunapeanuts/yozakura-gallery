# Making a ui

[日本語](making-ui.ja.md)

A ui is one Rust file in [`ui/`](../ui/): the look of the Graph of [notrium](https://github.com/tunapeanuts/notrium), the screen where it shows a vault as a town, drawn with the tools in this crate's `town` module.
[`ui/european.rs`](../ui/european.rs) and [`ui/japanese.rs`](../ui/japanese.rs), the two notrium comes with, are whole uis to start from.

## What a ui draws

On the Graph, notes that link closely stand together as one building, and each note is one part of its building, by how many links it has; a note with no links stands alone.
notrium works out which notes make which building, what kind of building it is, where each note stands in it, where everything stands on the town plan, and in what colour.
The ui draws, in those colours:

- each kind of building close up: its frame of walls, storeys and crown, and in each bay of each storey the part that stands there;
- the notes alone, in a row;
- each building again as a miniature on the town plan;
- the figures in the streets of the plan, where the notes alone stand.

It also names the kinds and the parts, for the legends.

| Kind | Its notes | `european.rs` | `japanese.rs` |
| --- | --- | --- | --- |
| `Kind::Hub` | gather round one hub | Baroque | Hall |
| `Kind::Chain` | run in chains | Gothic | Castle |
| `Kind::Other` | anything between, or only a few | Romanesque | House |

| Part | The note | `european.rs` | `japanese.rs` |
| --- | --- | --- | --- |
| `Part::Main` | the most linked in its building | Portal | Gate |
| `Part::Many` | three links or more | Great window | Lattice window |
| `Part::Two` | two links | Window | Window |
| `Part::One` | one link, the end of a path | Statue | Lantern |
| `Part::Alone` | no links | Column | Pillar |

## The items

Saved as `ui/harbour.rs`, a file is the ui `harbour`: the file's name without `.rs`, in lower-case letters, digits and hyphens.
It needs no `Cargo.toml` and no `main`, and every item below, each `pub`.

| Item | What it gives |
| --- | --- |
| `//!` lines | what it draws; the first sentence is its title |
| `const TAGS: [&str; N]` | the words the gallery will find it by |
| `const AUTHOR: &str` | who made it, by their GitHub name without `@`, for the gallery's page; `""` shows no name |
| `const KINDS: [&str; 3]` | the names of the kinds, in the order of the table above |
| `const PARTS: [&str; 5]` | the names of the parts, in the order of the table above |
| `fn frame(pen: &mut Pen, kind: Kind, heights: &[usize], ink: &Ink)` | a building's walls, storeys and crown; `heights` holds the storeys of each bay, left to right |
| `fn piece(pen: &mut Pen, kind: Kind, (bay, storey): (usize, usize), piece: Option<&Piece>, ink: &Ink)` | what stands in one bay of one storey, `None` where no note stands |
| `fn alone(pen: &mut Pen, index: usize, seed: usize, color: Color)` | a note alone, `index` along the row; `seed` is the same for the same note each time |
| `fn miniature(kind: Option<Kind>, notes: usize, tier: usize) -> &'static [&'static str]` | a building of `notes` notes on the town plan, at the size `tier`; with no kind, a note alone, as it grows into its place when notrium goes in to it |
| `const STREET: &[(&[&str], &[&str])]` | the figures in the streets |

`Pen`, `Kind`, `Part`, `Ink` and `Piece` come from `yozakura_gallery::town`, and `Color` from `ratatui::style`.

## Drawing a building

The pen draws in Braille dots, two across and four down in a cell: `dot`, `line` and `path` light dots, and `shade` darkens the cells under a rectangle.
A point is `(x, y)`: `x` dots across from the building's left edge and `y` dots up from the ground it stands on, rounded to the nearest dot.

- A bay is `BAY` (16) dots across, and a storey `BAY` dots up: bay `b`, storey `s` takes `x` from `16 * b` to `16 * (b + 1)` and `y` from `16 * s` to `16 * (s + 1)`.
  `frame` draws first, and then `piece` once for each bay of each storey.
- The crown may rise `CROWN` (16) dots above the top storey, and nothing goes below the ground.
  Eaves and cornices may reach a little past a building's sides; notrium keeps two cells clear on either side of a building that fits on the screen.
- A note alone has `COLUMN` (10) dots across, from `10 * index`, and a storey and a crown up.
- Draw in the colours the ui is given: `ink.frame` and `ink.faint` for the frame and for the bays where no note stands, `piece.color` for a part, and `piece.depth` to shade its openings.
  notrium gilds the chosen note and lights the notes it links with, and the theme recolours them all with its palette, so a ui need not choose colours of its own.

## Drawing the town plan

- A miniature is rows of Braille dots from the top, `#` for a dot and `.` for none, every row as wide as the others, standing on its bottom row.
  It may be no larger than `town::miniature_room(notes, tier)`: at most 8 × 8 dots at tier 0, 12 × 12 at 1, 18 × 16 at 2 and 26 × 16 at 3, and 6 × 8 for a building of one note.
  notrium gives a building the tier its notes call for, and a smaller one when it draws the town smaller.
- Each figure in `STREET` comes twice: 4 dots across and 8 down, and in one cell, 2 across and 4 down, for a town drawn small.
  notrium picks one for each note alone, the same each time.
- notrium draws the plan in its own colours.

## Checking it

```sh
cargo run -- --in ui harbour   # full screen: each kind close up, the notes alone, and the town plan
cargo run -- --in ui           # in the gallery, among the uis; Tab turns to the themes
```

The app builds in every file in `ui/`, and draws a ui in the stone colours notrium draws its Graph in before a theme recolours it.
A ui keeps to [what a theme may use](making-themes.md#what-a-theme-may-use), which `build.rs` checks before the app is built.
Add the file to `UIS` in [`tests/ui.rs`](../tests/ui.rs) with a `#[path]` module, as the two there are, and run `cargo test --test ui`.
It checks that the file says what it draws, has tags, names every kind and part, and draws each building, note alone, miniature and figure within the room above.
Before a pull request, also run `cargo fmt` and `cargo clippy --all-targets`.

## Using it in notrium

notrium comes with the two uis here, and draws its Graph with the one the theme names in its `ARCHITECTURE`; `u` on the Graph, or `notrium --ui NAME`, chooses another.
To use a ui of your own, put its file in `~/.config/notrium/ui/`.
notrium builds it the first time, which can take a minute, and `u` then comes to it after European and Japanese; a theme of your own can name it in its `ARCHITECTURE` as well.
If the file does not build, the status line says so, and if the ui panics while it draws, the status line says where and the town is drawn European.
Once a ui is in the gallery's `ui/`, `notrium --add-ui NAME` takes it into notrium.
