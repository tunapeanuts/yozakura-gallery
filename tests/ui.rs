//! Every ui in `ui/` says what it is, names the kinds of building and the
//! parts, and draws each building, note alone, miniature and figure within
//! the room notrium keeps for it.

use std::{collections::HashSet, fs};

use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};
use yozakura_gallery::{
    Braille,
    color::rgb,
    town::{BAY, COLUMN, CROWN, Ink, Kind, Part, Pen, Piece, miniature_room},
};

#[path = "../ui/european.rs"]
mod european;
#[path = "../ui/japanese.rs"]
mod japanese;

type Art = &'static [&'static str];

/// What the tests reach in one ui file.
struct Ui {
    name: &'static str,
    tags: &'static [&'static str],
    author: &'static str,
    kinds: [&'static str; 3],
    parts: [&'static str; 5],
    frame: fn(&mut Pen, Kind, &[usize], &Ink),
    piece: fn(&mut Pen, Kind, (usize, usize), Option<&Piece>, &Ink),
    alone: fn(&mut Pen, usize, usize, Color),
    miniature: fn(Option<Kind>, usize, usize) -> Art,
    street: &'static [(Art, Art)],
}

macro_rules! ui {
    ($name:literal, $file:ident) => {
        Ui {
            name: $name,
            tags: &$file::TAGS,
            author: $file::AUTHOR,
            kinds: $file::KINDS,
            parts: $file::PARTS,
            frame: $file::frame,
            piece: $file::piece,
            alone: $file::alone,
            miniature: $file::miniature,
            street: $file::STREET,
        }
    };
}

/// Every ui file, by hand: `every_ui_file_is_tested` finds any left out.
const UIS: [Ui; 2] = [ui!("european", european), ui!("japanese", japanese)];

const INK: Ink = Ink {
    frame: rgb(180, 150, 110),
    faint: rgb(70, 70, 80),
};

/// The storeys of each bay of the fronts drawn: one bay or many, level or
/// stepped.
const FRONTS: [&[usize]; 8] = [
    &[1],
    &[3],
    &[1, 1],
    &[2, 3, 2],
    &[1, 2, 3, 2, 1],
    &[3, 1, 1, 4],
    &[2, 2, 2, 2, 2, 2],
    &[4, 4, 1, 1, 1, 2, 2],
];

/// The dots of a Braille cell, by column and then row within it.
const BITS: [[u8; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];

/// The dots lit on `canvas`, `width` cells across and `height` down, as
/// dots across and down.
fn lit(canvas: &Braille, width: u16, height: u16) -> Vec<(i32, i32)> {
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    canvas.render(area, &mut buf);
    let mut dots = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let symbol = buf[(x, y)].symbol().chars().next().unwrap_or(' ');
            let Ok(bits) = u8::try_from(u32::from(symbol).wrapping_sub(0x2800)) else {
                continue;
            };
            for (column, rows) in BITS.iter().enumerate() {
                for (row, &bit) in rows.iter().enumerate() {
                    if bits & bit != 0 {
                        dots.push((
                            2 * i32::from(x) + column as i32,
                            4 * i32::from(y) + row as i32,
                        ));
                    }
                }
            }
        }
    }
    dots
}

/// A canvas with room for `across` dots and `up` dots above the ground,
/// and `margin` dots more on every side; the dots its drawing lights, in
/// dots across from the drawing's left edge and up from its ground.
fn draw(across: i32, up: i32, margin: i32, drawing: impl FnOnce(&mut Pen)) -> Vec<(i32, i32)> {
    let width = ((across + 2 * margin + 2) / 2) as u16;
    let height = ((up + 2 * margin + 4) / 4) as u16;
    let ground = margin + up;
    let mut canvas = Braille::new(width, height);
    drawing(&mut Pen::new(&mut canvas, margin, ground));
    lit(&canvas, width, height)
        .into_iter()
        .map(|(x, y)| (x - margin, ground - y))
        .collect()
}

#[test]
fn every_ui_file_is_tested() {
    let mut files: Vec<String> = fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/ui"))
        .expect("ui/ can be read")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .filter_map(|path| Some(path.file_stem()?.to_str()?.to_owned()))
        .collect();
    files.sort();
    let mut tested: Vec<String> = UIS.iter().map(|ui| ui.name.to_owned()).collect();
    tested.sort();
    assert_eq!(files, tested, "list every file in ui/ in UIS");
}

#[test]
fn each_ui_says_what_it_is_and_names_everything() {
    for ui in &UIS {
        let path = format!("{}/ui/{}.rs", env!("CARGO_MANIFEST_DIR"), ui.name);
        let text = fs::read_to_string(&path).expect("the ui file can be read");
        assert!(
            text.starts_with("//! ") && text.lines().next().is_some_and(|line| line.len() > 8),
            "{}: begin it with `//!` lines that say what it draws",
            ui.name
        );
        assert!(!ui.tags.is_empty(), "{}: give it tags", ui.name);
        assert!(
            !ui.author.starts_with('@'),
            "{}: leave out the `@`",
            ui.name
        );
        for tag in ui.tags {
            let fit = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
            assert!(
                !tag.is_empty() && tag.chars().all(fit),
                "{}: tag {tag:?}",
                ui.name
            );
        }
        for names in [&ui.kinds[..], &ui.parts[..]] {
            let distinct: HashSet<_> = names.iter().collect();
            assert_eq!(distinct.len(), names.len(), "{}: {names:?}", ui.name);
            for name in names {
                assert!(
                    !name.trim().is_empty() && name.trim() == *name,
                    "{}: {name:?}",
                    ui.name
                );
            }
        }
    }
}

#[test]
fn each_building_stands_on_the_ground_under_its_crown() {
    for ui in &UIS {
        for kind in Kind::ALL {
            for heights in FRONTS {
                let across = heights.len() as i32 * BAY;
                let up = *heights.iter().max().unwrap() as i32 * BAY + CROWN;
                let dots = draw(across, up, 2 * BAY, |pen| {
                    (ui.frame)(pen, kind, heights, &INK);
                    for (bay, &height) in heights.iter().enumerate() {
                        for storey in 0..height {
                            let part = [Part::Main, Part::Many, Part::Two, Part::One]
                                .get((bay + storey) % 5)
                                .copied();
                            let piece = part.map(|part| Piece {
                                part,
                                color: rgb(230, 220, 200),
                                depth: rgb(10, 10, 14),
                            });
                            (ui.piece)(pen, kind, (bay, storey), piece.as_ref(), &INK);
                        }
                    }
                });
                assert!(!dots.is_empty(), "{}: {kind:?} {heights:?}", ui.name);
                for (x, y) in dots {
                    assert!(
                        (0..=up).contains(&y) && (-BAY..=across + BAY).contains(&x),
                        "{}: {kind:?} {heights:?} reaches ({x}, {y})",
                        ui.name
                    );
                }
            }
        }
    }
}

#[test]
fn each_piece_shows_in_its_bay() {
    for ui in &UIS {
        for kind in Kind::ALL {
            let parts = [Part::Main, Part::Many, Part::Two, Part::One].map(Some);
            for part in parts.into_iter().chain([None]) {
                let piece = part.map(|part| Piece {
                    part,
                    color: rgb(230, 220, 200),
                    depth: rgb(10, 10, 14),
                });
                let dots = draw(BAY, BAY, BAY, |pen| {
                    (ui.piece)(pen, kind, (0, 0), piece.as_ref(), &INK);
                });
                assert!(!dots.is_empty(), "{}: {kind:?} {part:?}", ui.name);
                // An eave or a sill may reach a little into the next bay.
                for (x, y) in dots {
                    assert!(
                        (-BAY / 2..=BAY + BAY / 2).contains(&x) && (0..=BAY).contains(&y),
                        "{}: {kind:?} {part:?} reaches ({x}, {y})",
                        ui.name
                    );
                }
            }
        }
    }
}

#[test]
fn each_note_alone_stands_in_its_room() {
    for ui in &UIS {
        for index in 0..4 {
            for seed in 0..16 {
                let dots = draw(4 * COLUMN, BAY + CROWN, BAY, |pen| {
                    (ui.alone)(pen, index, seed, rgb(230, 220, 200));
                });
                let room = index as i32 * COLUMN..=(index as i32 + 1) * COLUMN;
                assert!(!dots.is_empty(), "{}: alone {index} {seed}", ui.name);
                for (x, y) in dots {
                    assert!(
                        room.contains(&x) && (0..=BAY + CROWN).contains(&y),
                        "{}: alone {index} {seed} reaches ({x}, {y})",
                        ui.name
                    );
                }
            }
        }
    }
}

/// Whether `art` is `rows` rows of dots `breadth` across, `#` and `.`.
fn dots(art: Art, breadth: usize, rows: usize) -> bool {
    art.len() == rows
        && art
            .iter()
            .all(|row| row.len() == breadth && row.chars().all(|c| c == '#' || c == '.'))
}

#[test]
fn each_miniature_fits_its_room_on_the_plan() {
    for ui in &UIS {
        let mut drawn = vec![(None, 1, 0), (None, 1, 3)];
        for kind in Kind::ALL {
            for notes in [1, 2, 3, 7, 8, 16, 17, 30] {
                let largest = match notes {
                    0..=2 => 0,
                    3..=7 => 1,
                    8..=16 => 2,
                    _ => 3,
                };
                drawn.extend((0..=largest).map(|tier| (Some(kind), notes, tier)));
            }
        }
        for (kind, notes, tier) in drawn {
            let art = (ui.miniature)(kind, notes, tier);
            let (across, down) = miniature_room(notes, tier);
            let breadth = art.first().map_or(0, |row| row.len());
            assert!(
                (1..=across).contains(&breadth)
                    && art.len() <= down
                    && dots(art, breadth, art.len())
                    && art.last().is_some_and(|row| row.contains('#')),
                "{}: {kind:?} of {notes} at tier {tier}: {art:?}",
                ui.name
            );
        }
    }
}

#[test]
fn each_figure_in_the_street_takes_two_cells_and_one() {
    for ui in &UIS {
        assert!(!ui.street.is_empty(), "{}: no figures", ui.name);
        for &(full, cell) in ui.street {
            assert!(dots(full, 4, 8), "{}: {full:?}", ui.name);
            assert!(dots(cell, 2, 4), "{}: {cell:?}", ui.name);
        }
    }
}
