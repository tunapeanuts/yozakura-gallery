//! What a ui draws, laid out to be looked at: each kind of building close
//! up with every part in it and a row of notes alone, and below them the
//! miniatures and the figures it draws for a town plan, each under its
//! name; where there is no room for the buildings close up, the town plan
//! alone. It is drawn in the stone colours, as notrium draws its Graph
//! before a theme recolours it.

use ratatui::{buffer::Buffer, layout::Rect, style::Style, widgets::Widget};
use yozakura_gallery::{
    Braille,
    color::mix,
    town::{BAY, COLUMN, CROWN, Ink, Kind, Part, Pen, Piece},
};

use crate::catalog::{STONE, Ui};

/// Cells between two things drawn side by side, and before the first.
const GAP: u16 = 4;
/// Rows of a storey, and of the crown above the top one.
const STOREY: u16 = (BAY / 4) as u16;
const CROWN_ROWS: u16 = (CROWN / 4) as u16;
/// Rows the town plan takes: a row between, the largest miniature, and the
/// names beneath.
const PLAN: u16 = 1 + 4 + 1;
/// The notes alone in a row, each by a number the same each time.
const ALONE: [usize; 4] = [3, 14, 25, 36];
/// The miniatures shown of each kind, how many notes at which size: all
/// four sizes if there is room, or else fewer.
const SIZES: [&[(usize, usize)]; 3] = [
    &[(2, 0), (5, 1), (12, 2), (20, 3)],
    &[(5, 1), (20, 3)],
    &[(20, 3)],
];

/// Draws `ui` over `area`, on the stone's dark ground.
pub(crate) fn draw(ui: &Ui, area: Rect, buf: &mut Buffer) {
    for position in area.positions() {
        buf[position].reset();
    }
    buf.set_style(area, Style::new().bg(STONE[1]));
    if area.height < PLAN {
        return;
    }
    // The fronts so many storeys high that the most of them stand above
    // the plan, the tallest of those; or, if none do, the plan alone.
    let (storeys, lines) = (1..=3)
        .map(|storeys| (storeys, lay(storeys, area.width, area.height - PLAN)))
        .max_by_key(|(storeys, lines)| (lines.iter().map(Vec::len).sum::<usize>(), *storeys))
        .filter(|(_, lines)| !lines.is_empty())
        .unwrap_or_default();
    let tall = tall(storeys);
    let plan = PLAN;
    // All of it in the middle, from top to bottom; the plan alone has no
    // row above it.
    let high = (lines.len() as u16 * (tall + 1) + plan).saturating_sub(1);
    let mut top = (area.height - high) / 2;
    let mut canvas = Braille::new(area.width, area.height);
    let mut names = Vec::new();
    for line in lines {
        let ground = top + tall - 2;
        for (x, front) in line {
            front.draw(ui, &mut canvas, (x, ground));
            names.push((x, ground + 1, front.width(), front.name(ui)));
        }
        canvas.line(
            (0, 4 * i32::from(ground)),
            (2 * i32::from(area.width) - 1, 4 * i32::from(ground)),
            mix(STONE[3], STONE[1], 0.2),
        );
        top += tall + 1;
    }
    town_plan(ui, &mut canvas, (area.width, top + plan - 2), &mut names);
    canvas.render(area, buf);
    for (x, y, width, name) in names {
        let wide = name.chars().count() as u16;
        let left = area.x + x + width.saturating_sub(wide) / 2;
        let room = usize::from(area.right().saturating_sub(left));
        if y < area.height && room > 0 {
            buf.set_stringn(left, area.y + y, name, room, Style::new().fg(STONE[4]));
        }
    }
}

/// Rows a line of fronts so many storeys high takes, from the top of the
/// crown down to the names under the ground.
fn tall(storeys: u16) -> u16 {
    storeys * STOREY + CROWN_ROWS + 2
}

/// The fronts so many storeys high in lines across `width`, as many lines
/// as stand a row apart in `height`, each by how far across it stands. One
/// too wide for any line stands first in its own, cut off.
fn lay(storeys: u16, width: u16, height: u16) -> Vec<Vec<(u16, Front)>> {
    let left = GAP.min(width / 8);
    let mut lines: Vec<Vec<(u16, Front)>> = Vec::new();
    let mut fronts = fronts(usize::from(storeys)).into_iter().peekable();
    while fronts.peek().is_some() && (lines.len() as u16 + 1) * (tall(storeys) + 1) <= height + 1 {
        let mut line = Vec::new();
        let mut x = left;
        while let Some(front) =
            fronts.next_if(|front| line.is_empty() || x + front.width() <= width)
        {
            let wide = front.width();
            line.push((x, front));
            x += wide + GAP;
        }
        lines.push(line);
    }
    lines
}

/// Something drawn close up.
enum Front {
    /// A building of a kind, its bays so many storeys high.
    Building(Kind, Vec<usize>),
    /// Notes alone, in a row.
    Alone,
}

/// Each kind of building, and the notes alone, no more than `storeys` high.
fn fronts(storeys: usize) -> Vec<Front> {
    let low = |by: usize| storeys.saturating_sub(by).max(1);
    vec![
        Front::Building(Kind::Hub, vec![low(1), storeys, storeys, storeys, low(1)]),
        Front::Building(Kind::Chain, vec![low(2), low(1), storeys, low(1)]),
        Front::Building(Kind::Other, vec![1, storeys.min(2), 1]),
        Front::Alone,
    ]
}

impl Front {
    /// Cells across.
    fn width(&self) -> u16 {
        let dots = match self {
            Front::Building(_, heights) => heights.len() as i32 * BAY,
            Front::Alone => ALONE.len() as i32 * COLUMN,
        };
        (dots / 2) as u16
    }

    fn name(&self, ui: &Ui) -> &'static str {
        match self {
            Front::Building(kind, _) => ui.kinds[*kind as usize],
            Front::Alone => ui.parts[Part::Alone as usize],
        }
    }

    /// Draws it with its left edge `x` cells across and standing on the row
    /// above `ground`, with the most linked note gilded as if chosen.
    fn draw(&self, ui: &Ui, canvas: &mut Braille, (x, ground): (u16, u16)) {
        let mut pen = Pen::new(canvas, 2 * i32::from(x), 4 * i32::from(ground) - 1);
        let plain = mix(STONE[4], STONE[5], 0.2);
        let lit = STONE[5];
        match self {
            Front::Alone => {
                for (index, &seed) in ALONE.iter().enumerate() {
                    let color = if index == 1 { lit } else { plain };
                    (ui.alone)(&mut pen, index, seed, color);
                }
            }
            Front::Building(kind, heights) => {
                let ink = Ink {
                    frame: mix(STONE[3], STONE[6], 0.6),
                    faint: mix(STONE[3], STONE[1], 0.3),
                };
                (ui.frame)(&mut pen, *kind, heights, &ink);
                let middle = heights.len() / 2;
                let others = [
                    Some(Part::Many),
                    Some(Part::Two),
                    Some(Part::One),
                    None,
                    Some(Part::Two),
                    Some(Part::One),
                    Some(Part::Many),
                    None,
                ];
                let mut next = others.iter().cycle();
                for (bay, &height) in heights.iter().enumerate() {
                    for storey in 0..height {
                        let main = bay == middle && storey == 0;
                        let part = if main {
                            Some(Part::Main)
                        } else {
                            *next.next().unwrap_or(&None)
                        };
                        let piece = part.map(|part| Piece {
                            part,
                            color: if main {
                                STONE[7]
                            } else if (bay + storey) % 3 == 0 {
                                lit
                            } else {
                                plain
                            },
                            depth: if main {
                                mix(STONE[0], STONE[7], 0.12)
                            } else {
                                STONE[0]
                            },
                        });
                        (ui.piece)(&mut pen, *kind, (bay, storey), piece.as_ref(), &ink);
                    }
                }
            }
        }
    }
}

/// Draws the miniatures of each kind, from the smallest, and the figures
/// in the streets, standing on the row of cells `base`, and names each
/// group beneath it.
fn town_plan(
    ui: &Ui,
    canvas: &mut Braille,
    (width, base): (u16, u16),
    names: &mut Vec<(u16, u16, u16, &'static str)>,
) {
    let across = |art: &[&str]| art.iter().map(|row| row.len()).max().unwrap_or(0) as u16;
    let wide = |arts: &[&[&str]]| {
        arts.iter()
            .map(|art| across(art).div_ceil(2) + 1)
            .sum::<u16>()
    };
    let mut x = GAP.min(width / 8);
    let kinds = |sizes: &[(usize, usize)]| -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
        Kind::ALL
            .iter()
            .map(|&kind| {
                let arts = sizes
                    .iter()
                    .map(|&(notes, tier)| (ui.miniature)(Some(kind), notes, tier))
                    .collect();
                (ui.kinds[kind as usize], arts)
            })
            .collect()
    };
    // The most sizes of each kind that leave room for some of the street.
    let mut groups = SIZES
        .iter()
        .map(|sizes| kinds(sizes))
        .find(|groups| {
            let all: u16 = groups.iter().map(|(_, arts)| wide(arts) + GAP - 1).sum();
            x + all + 6 <= width
        })
        .unwrap_or_else(|| kinds(SIZES[SIZES.len() - 1]));
    // A note alone, and each other figure once.
    let mut figures = vec![(ui.miniature)(None, 1, 0)];
    for &(full, _) in ui.street {
        if !figures.contains(&full) {
            figures.push(full);
        }
    }
    groups.push(("street", figures));
    for (name, arts) in groups {
        // As many as there is room for, or none of them.
        let mut wide = 0;
        let fitting = arts
            .iter()
            .take_while(|art| {
                wide += across(art).div_ceil(2) + 1;
                x + wide <= width + 1
            })
            .count();
        if fitting == 0 || name.chars().count() as u16 > wide {
            break;
        }
        let start = x;
        for art in &arts[..fitting] {
            let bottom = 4 * i32::from(base) - 1;
            let high = art.len() as i32;
            for (row, line) in art.iter().enumerate() {
                for (column, dot) in line.bytes().enumerate() {
                    if dot == b'#' {
                        let y = bottom - (high - 1 - row as i32);
                        canvas.dot(
                            2 * i32::from(x) + column as i32,
                            y,
                            mix(STONE[4], STONE[5], 0.3),
                        );
                    }
                }
            }
            x += across(art).div_ceil(2) + 1;
        }
        names.push((start, base, x - start - 1, name));
        x += GAP - 1;
    }
}

#[cfg(test)]
mod tests {
    use ratatui::style::Color;

    use super::*;
    use crate::catalog::{Entry, Shelf};

    fn shown(ui: &Ui, width: u16, height: u16) -> (Buffer, String) {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        draw(ui, area, &mut buf);
        let text = buf.content().iter().map(|cell| cell.symbol()).collect();
        (buf, text)
    }

    #[test]
    fn a_ui_is_drawn_whole_on_a_large_screen_and_in_part_on_a_small_one() {
        for entry in Entry::on(Shelf::Ui) {
            let ui = entry.ui().expect("it is a ui");
            let (buf, text) = shown(ui, 160, 40);
            for name in ui.kinds.iter().chain([&ui.parts[4], &"street"]) {
                assert!(text.contains(name), "{}: {name} is not named", ui.name);
            }
            let dots = |buf: &Buffer| {
                buf.content()
                    .iter()
                    .filter(|cell| {
                        let first = cell.symbol().chars().next().unwrap_or(' ');
                        ('\u{2801}'..='\u{28ff}').contains(&first)
                    })
                    .count()
            };
            assert!(dots(&buf) > 1000, "{}: {}", ui.name, dots(&buf));
            // A picture ten rows high has room for the town plan alone,
            // and one of 30 for every front above it, low.
            let (small, text) = shown(ui, 72, 10);
            assert!(dots(&small) > 50, "{}", ui.name);
            for name in ui.kinds.iter().chain([&"street"]) {
                assert!(text.contains(name), "{}: {name} is not named", ui.name);
            }
            assert!(!text.contains(ui.parts[4]));
            let (_, text) = shown(ui, 120, 30);
            assert!(text.contains(ui.parts[4]) && text.contains("street"));
            for (width, height) in [(1, 1), (5, 3), (20, 7), (39, 12), (80, 24)] {
                let (buf, _) = shown(ui, width, height);
                assert!(buf.content().iter().all(|cell| cell.bg != Color::Reset));
            }
        }
    }
}
