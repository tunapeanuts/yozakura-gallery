//! Gothic, Baroque and Romanesque buildings of stone, with portals,
//! windows and statues in their niches, and columns for the notes alone.
//!
//! notrium comes with it, and draws its Graph with it unless the theme or
//! you choose another.
//!
//! Close up, a building is a frame of walls, cornices and storeys with a
//! crown on top, and in each bay of each storey one piece: a portal, a
//! window, a statue in its niche, or, where no note stands, a blind arch.
//! Each kind draws its own: Gothic in pointed arches under gables and a
//! spire, Baroque in round arches and pediments under a dome, Romanesque
//! in plain round arches under a low gable. A note alone stands as a
//! column, whole or broken off. On the town plan, a building is a
//! miniature with its spire, its dome or its squat tower, a building of
//! one note a monument, and in the streets stand townsfolk, trees,
//! cypresses, lamps, stalls, benches, wells, fountains and flags.

use std::f64::consts::PI;

use ratatui::style::Color;
use yozakura_gallery::town::{BAY, COLUMN, Ink, Kind, Part, Pen, Piece};

/// What the gallery finds it by.
pub const TAGS: [&str; 4] = ["europe", "stone", "gothic", "baroque"];

/// Who made it, by their name on GitHub.
pub const AUTHOR: &str = "tunapeanuts";

/// What each kind of building is called: one whose notes gather round a
/// hub, one whose notes run in chains, and any other.
pub const KINDS: [&str; 3] = ["Baroque", "Gothic", "Romanesque"];

/// What each part is called: the most linked note, a note of three links
/// or more, of two, of one, and a note alone.
pub const PARTS: [&str; 5] = ["Portal", "Great window", "Window", "Statue", "Column"];

type Point = (f64, f64);

/// The frame of a building: walls, storeys, its buttresses or pilasters,
/// and its crown. `heights` holds the storeys of each bay, left to right.
pub fn frame(pen: &mut Pen, kind: Kind, heights: &[usize], ink: &Ink) {
    let bays = heights.len();
    let span = f64::from(BAY);
    let width = bays as f64 * span;
    let top = |bay: usize| heights[bay] as f64 * span;
    let middle = bays / 2;

    // Silhouette: the outer walls, the top of each bay, and the steps
    // between bays of different heights.
    pen.line((0.0, 0.0), (0.0, top(0)), ink.frame);
    pen.line((width, 0.0), (width, top(bays - 1)), ink.frame);
    for bay in 0..bays {
        let x = bay as f64 * span;
        pen.line((x, top(bay)), (x + span, top(bay)), ink.frame);
        if bay > 0 && heights[bay] != heights[bay - 1] {
            pen.line((x, top(bay - 1)), (x, top(bay)), ink.frame);
        }
        for storey in 1..heights[bay] {
            let y = storey as f64 * span;
            pen.line((x, y), (x + span, y), ink.faint);
        }
    }
    // The height up to which the bays either side of a division stand.
    let shared = |division: usize| {
        let left = division.checked_sub(1).map_or(0.0, top);
        let right = if division < bays { top(division) } else { 0.0 };
        if division == 0 || division == bays {
            left.max(right)
        } else {
            left.min(right)
        }
    };

    match kind {
        Kind::Chain => {
            // Gothic. Buttresses between the bays, each carrying a
            // pinnacle.
            for division in 0..=bays {
                let (x, h) = (division as f64 * span, shared(division));
                pen.line((x, 0.0), (x, h), ink.frame);
                pen.path(&[(x - 1.5, h), (x, h + 6.0), (x + 1.5, h)], ink.frame);
            }
            for bay in 0..bays {
                let (x, y) = (bay as f64 * span, top(bay));
                if bay == middle {
                    // The spire, with crockets up its edges and a cross.
                    let peak = y + 13.0;
                    pen.path(&[(x + 2.0, y), (x + 8.0, peak), (x + 14.0, y)], ink.frame);
                    pen.line((x + 8.0, y), (x + 8.0, peak), ink.faint);
                    for step in [3.0, 6.0, 9.0] {
                        let reach = 6.0 * (1.0 - step / 13.0) + 1.0;
                        pen.dot((x + 8.0 - reach - 0.5, y + step), ink.frame);
                        pen.dot((x + 8.0 + reach + 0.5, y + step), ink.frame);
                    }
                    pen.line((x + 8.0, peak), (x + 8.0, peak + 3.0), ink.frame);
                    pen.line((x + 7.0, peak + 2.0), (x + 9.0, peak + 2.0), ink.frame);
                } else {
                    pen.path(
                        &[(x + 1.5, y), (x + 8.0, y + 7.0), (x + 14.5, y)],
                        ink.frame,
                    );
                    pen.dot((x + 8.0, y + 9.0), ink.frame);
                }
            }
        }
        Kind::Hub => {
            // Baroque. Paired pilasters at every division, with a capital
            // under each storey's cornice.
            for division in 0..=bays {
                let (x, h) = (division as f64 * span, shared(division));
                pen.line((x - 1.0, 0.0), (x - 1.0, h - 1.0), ink.frame);
                pen.line((x + 1.0, 0.0), (x + 1.0, h - 1.0), ink.frame);
                for storey in 1..=(h / span).round() as usize {
                    let y = storey as f64 * span - 1.0;
                    pen.line((x - 2.0, y), (x + 2.0, y), ink.frame);
                }
            }
            for bay in 0..bays {
                let (x, y) = (bay as f64 * span, top(bay));
                pen.line((x - 1.0, y + 1.0), (x + span + 1.0, y + 1.0), ink.frame);
                if bay == middle {
                    // The dome, its lantern and finial; scrolls ease the
                    // raised middle down to the wings.
                    let dome: Vec<Point> = (0..=16)
                        .map(|i| {
                            let angle = PI - PI * f64::from(i) / 16.0;
                            (x + 8.0 + 7.0 * angle.cos(), y + 1.0 + 8.0 * angle.sin())
                        })
                        .collect();
                    pen.path(&dome, ink.frame);
                    pen.line((x + 8.0, y + 2.0), (x + 8.0, y + 8.0), ink.faint);
                    pen.line((x + 7.0, y + 9.0), (x + 7.0, y + 11.0), ink.frame);
                    pen.line((x + 9.0, y + 9.0), (x + 9.0, y + 11.0), ink.frame);
                    pen.line((x + 6.0, y + 12.0), (x + 10.0, y + 12.0), ink.frame);
                    pen.line((x + 8.0, y + 12.0), (x + 8.0, y + 15.0), ink.frame);
                    for (side, edge) in [(-1.0, x), (1.0, x + span)] {
                        let wing = if side < 0.0 {
                            bay.checked_sub(1).map(top)
                        } else {
                            (bay + 1 < bays).then(|| top(bay + 1))
                        };
                        if let Some(wing) = wing.filter(|&wing| wing < y) {
                            pen.path(
                                &curve(
                                    (edge + side * 6.0, wing + 2.0),
                                    (edge + side * 0.5, wing + 2.0),
                                    (edge, wing + 9.0),
                                ),
                                ink.frame,
                            );
                            pen.dot((edge + side * 6.0, wing + 3.5), ink.frame);
                        }
                    }
                } else {
                    // A balustrade along the roof, an urn over each pilaster.
                    pen.line((x, y + 4.0), (x + span, y + 4.0), ink.frame);
                    for post in (1..16).step_by(2) {
                        let px = x + f64::from(post);
                        pen.line((px, y + 2.0), (px, y + 3.0), ink.faint);
                    }
                    for urn in [x, x + span] {
                        pen.line((urn, y + 5.0), (urn, y + 7.0), ink.frame);
                        pen.dot((urn - 1.0, y + 6.0), ink.frame);
                        pen.dot((urn + 1.0, y + 6.0), ink.frame);
                    }
                }
            }
        }
        Kind::Other => {
            // Romanesque. Flat pilaster strips between the bays and a
            // frieze of small arches under the eaves.
            for division in 1..bays {
                let x = division as f64 * span;
                pen.line((x, 0.0), (x, shared(division)), ink.frame);
            }
            for bay in 0..bays {
                let (x, y) = (bay as f64 * span, top(bay));
                for k in 0..4 {
                    let left = x + f64::from(k) * 4.0;
                    pen.path(&round(left, left + 4.0, y - 3.0), ink.faint);
                }
            }
            // A low gable over the whole front, or over its middle when it
            // is long; a cross at the apex.
            let (from, to, y) = if bays <= 3 {
                (0.0, width, top(middle))
            } else {
                let x = middle as f64 * span;
                (x - 2.0, x + span + 2.0, top(middle))
            };
            let apex = ((to - from) * 0.25).min(12.0);
            let centre = (from + to) / 2.0;
            pen.path(&[(from, y), (centre, y + apex), (to, y)], ink.frame);
            pen.line((centre, y + apex), (centre, y + apex + 3.0), ink.frame);
            pen.line(
                (centre - 1.0, y + apex + 2.0),
                (centre + 1.0, y + apex + 2.0),
                ink.frame,
            );
        }
    }
}

/// One piece in the bay `bay`, storey `storey` of a building; `None` is a
/// blind arch where no note stands.
pub fn piece(
    pen: &mut Pen,
    kind: Kind,
    (bay, storey): (usize, usize),
    piece: Option<&Piece>,
    ink: &Ink,
) {
    let (ox, oy) = (bay as f64 * f64::from(BAY), storey as f64 * f64::from(BAY));
    let p = |x: f64, y: f64| (ox + x, oy + y);
    let Some(piece) = piece else {
        match kind {
            Kind::Chain => {
                let mut arch = vec![p(6.0, 4.0)];
                arch.extend(pointed(ox + 6.0, ox + 10.0, oy + 9.0, 3.0));
                arch.push(p(10.0, 4.0));
                pen.path(&arch, ink.faint);
            }
            Kind::Hub => pen.path(
                &[
                    p(6.0, 5.0),
                    p(10.0, 5.0),
                    p(10.0, 11.0),
                    p(6.0, 11.0),
                    p(6.0, 5.0),
                ],
                ink.faint,
            ),
            Kind::Other => {
                let mut arch = vec![p(6.0, 5.0)];
                arch.extend(round(ox + 6.0, ox + 10.0, oy + 8.0));
                arch.push(p(10.0, 5.0));
                pen.path(&arch, ink.faint);
            }
        }
        return;
    };
    let (color, depth) = (piece.color, piece.depth);
    // An opening: straight jambs up from `foot` to the ends of its arch.
    let opening = |pen: &mut Pen, left: f64, right: f64, foot: f64, arch: Vec<Point>| {
        let mut outline = vec![p(left, foot)];
        outline.extend(arch);
        outline.push(p(right, foot));
        pen.path(&outline, color);
    };
    // A figure standing on a pedestal.
    let figure = |pen: &mut Pen, foot: f64| {
        pen.line(p(6.5, foot - 1.0), p(9.5, foot - 1.0), color);
        pen.line(p(7.0, foot), p(9.0, foot), color);
        pen.line(p(8.0, foot), p(8.0, foot + 4.0), color);
        pen.line(p(7.0, foot + 4.0), p(9.0, foot + 4.0), color);
        pen.dot(p(8.0, foot + 5.5), color);
    };
    match (kind, piece.part) {
        (_, Part::Alone) => {}
        (Kind::Chain, Part::Main) => {
            pen.shade(p(5.5, 0.0), p(10.5, 9.0), depth);
            opening(
                pen,
                5.0,
                11.0,
                0.0,
                pointed(ox + 5.0, ox + 11.0, oy + 7.0, 5.5),
            );
            opening(
                pen,
                3.0,
                13.0,
                0.0,
                pointed(ox + 3.0, ox + 13.0, oy + 7.0, 7.5),
            );
            pen.line(p(8.0, 0.0), p(8.0, 6.0), color);
        }
        (Kind::Chain, Part::Many) => {
            pen.shade(p(4.5, 2.0), p(11.5, 9.0), depth);
            opening(
                pen,
                4.0,
                12.0,
                2.0,
                pointed(ox + 4.0, ox + 12.0, oy + 8.0, 6.5),
            );
            pen.line(p(8.0, 2.0), p(8.0, 10.0), color);
            pen.path(&pointed(ox + 4.0, ox + 8.0, oy + 8.0, 3.0), color);
            pen.path(&pointed(ox + 8.0, ox + 12.0, oy + 8.0, 3.0), color);
            pen.line(p(3.0, 1.0), p(13.0, 1.0), color);
        }
        (Kind::Chain, Part::Two) => {
            pen.shade(p(6.5, 3.0), p(9.5, 10.0), depth);
            opening(
                pen,
                6.0,
                10.0,
                3.0,
                pointed(ox + 6.0, ox + 10.0, oy + 9.0, 3.5),
            );
            pen.path(&pointed(ox + 4.5, ox + 11.5, oy + 9.0, 5.5), color);
            pen.line(p(5.0, 2.0), p(11.0, 2.0), color);
        }
        (Kind::Chain, Part::One) => {
            pen.shade(p(5.5, 2.0), p(10.5, 9.0), depth);
            opening(
                pen,
                5.0,
                11.0,
                2.0,
                pointed(ox + 5.0, ox + 11.0, oy + 9.0, 3.0),
            );
            pen.path(&[p(4.0, 12.5), p(8.0, 15.5), p(12.0, 12.5)], color);
            figure(pen, 3.0);
        }
        (Kind::Hub, Part::Main) => {
            pen.shade(p(5.5, 0.0), p(10.5, 8.0), depth);
            opening(pen, 5.0, 11.0, 0.0, round(ox + 5.0, ox + 11.0, oy + 7.5));
            for x in [3.0, 13.0] {
                pen.line(p(x, 0.0), p(x, 10.0), color);
                pen.line(p(x - 1.0, 10.0), p(x + 1.0, 10.0), color);
            }
            pen.line(p(2.0, 11.0), p(14.0, 11.0), color);
            // A broken pediment, its two halves curling back from the gap.
            pen.path(&curve(p(2.0, 12.0), p(3.0, 15.5), p(6.5, 14.5)), color);
            pen.path(&curve(p(14.0, 12.0), p(13.0, 15.5), p(9.5, 14.5)), color);
            pen.line(p(8.0, 12.0), p(8.0, 15.0), color);
        }
        (Kind::Hub, Part::Many) => {
            pen.shade(p(5.5, 2.0), p(10.5, 10.0), depth);
            opening(pen, 5.0, 11.0, 2.0, round(ox + 5.0, ox + 11.0, oy + 9.0));
            pen.path(
                &[p(3.5, 13.0), p(8.0, 15.5), p(12.5, 13.0), p(3.5, 13.0)],
                color,
            );
            pen.line(p(4.0, 1.0), p(12.0, 1.0), color);
        }
        (Kind::Hub, Part::Two) => {
            pen.shade(p(5.5, 3.5), p(10.5, 10.5), depth);
            pen.path(
                &[
                    p(5.0, 3.0),
                    p(11.0, 3.0),
                    p(11.0, 11.0),
                    p(5.0, 11.0),
                    p(5.0, 3.0),
                ],
                color,
            );
            pen.path(&curve(p(4.0, 12.0), p(8.0, 16.0), p(12.0, 12.0)), color);
            pen.line(p(4.0, 2.0), p(12.0, 2.0), color);
            for x in [5.0, 7.0, 9.0, 11.0] {
                pen.dot(p(x, 1.0), color);
            }
        }
        (Kind::Hub, Part::One) => {
            pen.shade(p(6.0, 4.0), p(10.0, 11.0), depth);
            pen.path(&ellipse(p(8.0, 8.0), 3.5, 5.5), color);
            pen.path(&curve(p(6.5, 11.0), p(8.0, 12.5), p(9.5, 11.0)), color);
            figure(pen, 4.0);
        }
        (Kind::Other, Part::Main) => {
            pen.shade(p(5.5, 0.0), p(10.5, 6.5), depth);
            opening(pen, 5.0, 11.0, 0.0, round(ox + 5.0, ox + 11.0, oy + 7.0));
            pen.line(p(5.0, 7.0), p(11.0, 7.0), color);
            opening(pen, 3.0, 13.0, 0.0, round(ox + 3.0, ox + 13.0, oy + 7.0));
        }
        (Kind::Other, Part::Many) => {
            pen.shade(p(5.0, 4.0), p(11.0, 9.0), depth);
            opening(pen, 4.0, 12.0, 4.0, round(ox + 4.0, ox + 12.0, oy + 9.0));
            pen.line(p(8.0, 4.0), p(8.0, 9.0), color);
            pen.path(&round(ox + 5.0, ox + 8.0, oy + 8.0), color);
            pen.path(&round(ox + 8.0, ox + 11.0, oy + 8.0), color);
        }
        (Kind::Other, Part::Two) => {
            pen.shade(p(7.0, 5.0), p(9.0, 10.0), depth);
            opening(pen, 7.0, 9.0, 5.0, round(ox + 7.0, ox + 9.0, oy + 9.0));
            opening(pen, 5.0, 11.0, 4.0, round(ox + 5.0, ox + 11.0, oy + 9.0));
        }
        (Kind::Other, Part::One) => {
            pen.shade(p(5.5, 2.0), p(10.5, 8.0), depth);
            opening(pen, 5.0, 11.0, 2.0, round(ox + 5.0, ox + 11.0, oy + 8.0));
            figure(pen, 3.0);
        }
    }
}

/// A note alone at `index` along the row of notes alone: a column, whole
/// or broken off at a height of its own. `seed` is the same for the same
/// note each time.
pub fn alone(pen: &mut Pen, index: usize, seed: usize, color: Color) {
    let x = index as f64 * f64::from(COLUMN);
    let p = |dx: f64, y: f64| (x + dx, y);
    let grain = seed.wrapping_mul(2_654_435_761) % 4;
    let height = 10.0 + 2.0 * grain as f64;
    pen.line(p(1.0, 0.0), p(9.0, 0.0), color);
    pen.line(p(2.0, 1.0), p(8.0, 1.0), color);
    if grain == 3 {
        pen.line(p(3.0, 2.0), p(3.0, height), color);
        pen.line(p(7.0, 2.0), p(7.0, height), color);
        pen.line(p(2.0, height + 1.0), p(8.0, height + 1.0), color);
        pen.line(p(1.0, height + 2.0), p(9.0, height + 2.0), color);
        pen.dot(p(1.0, height + 1.0), color);
        pen.dot(p(9.0, height + 1.0), color);
    } else {
        // Broken: one side standing taller, the break running across.
        pen.line(p(3.0, 2.0), p(3.0, height), color);
        pen.line(p(7.0, 2.0), p(7.0, height - 3.0), color);
        pen.path(
            &[p(3.0, height), p(5.0, height - 2.0), p(7.0, height - 3.0)],
            color,
        );
    }
}

/// The miniature of a building of `notes` notes and of `kind` on the town
/// plan, at the size `tier`, from 0 to 3; with no kind, a note alone, as
/// it grows into its column when notrium goes in to it.
pub fn miniature(kind: Option<Kind>, notes: usize, tier: usize) -> &'static [&'static str] {
    let Some(kind) = kind else {
        return PERSON;
    };
    if notes == 1 {
        return MONUMENT;
    }
    match (kind, tier) {
        (Kind::Chain, 0) => GOTHIC0,
        (Kind::Chain, 1) => GOTHIC1,
        (Kind::Chain, 2) => GOTHIC2,
        (Kind::Chain, _) => GOTHIC3,
        (Kind::Hub, 0) => BAROQUE0,
        (Kind::Hub, 1) => BAROQUE1,
        (Kind::Hub, 2) => BAROQUE2,
        (Kind::Hub, _) => BAROQUE3,
        (Kind::Other, 0) => ROMAN0,
        (Kind::Other, 1) => ROMAN1,
        (Kind::Other, 2) => ROMAN2,
        (Kind::Other, _) => ROMAN3,
    }
}

/// The figures in the streets of the town plan, where the notes alone
/// stand, each in Braille dots four across and eight down, and in a
/// single cell, two across and four down, for when the town is drawn
/// small. notrium picks one for each note alone, the same each time.
pub const STREET: &[(&[&str], &[&str])] = &[
    (PERSON, &["#.", "##", "#.", "#."]),
    (PERSON, &[".#", "##", ".#", ".#"]),
    (PERSON, &["#.", "##", "#.", "#."]),
    (PERSON, &[".#", "##", ".#", "#."]),
    (WALKER, &[".#", "##", "#.", "#."]),
    (WALKER, &["#.", "##", ".#", ".#"]),
    (WALKER, &[".#", "##", "#.", "#."]),
    (TREE, &["##", "##", "##", ".#"]),
    (TREE, &["##", "##", "##", "#."]),
    (TREE, &["##", "##", "##", ".#"]),
    (CYPRESS, &[".#", "##", "##", ".#"]),
    (LAMP, &["##", ".#", ".#", "##"]),
    (STALL, &["##", "##", "##", "#."]),
    (BENCH, &["..", "##", "..", "##"]),
    (WELL, &["##", "..", "##", "##"]),
    (FOUNTAIN, &["#.", "##", "##", "##"]),
    (FLAG, &["##", "#.", "#.", "#."]),
];

/// A pointed arch over `left..right` springing at `spring`, `rise` high:
/// two arcs, each struck from a centre on the springing line.
fn pointed(left: f64, right: f64, spring: f64, rise: f64) -> Vec<Point> {
    let span = right - left;
    let radius = (span * span / 4.0 + rise * rise) / span;
    let steps = 12;
    let half: Vec<Point> = (0..=steps)
        .map(|i| {
            let y = rise * f64::from(i) / f64::from(steps);
            (
                left + radius - (radius * radius - y * y).max(0.0).sqrt(),
                spring + y,
            )
        })
        .collect();
    let mut points = half.clone();
    points.extend(half.iter().rev().map(|&(x, y)| (left + right - x, y)));
    points
}

/// A round arch over `left..right` springing at `spring`.
fn round(left: f64, right: f64, spring: f64) -> Vec<Point> {
    let (middle, radius) = ((left + right) / 2.0, (right - left) / 2.0);
    (0..=16)
        .map(|i| {
            let angle = PI - PI * f64::from(i) / 16.0;
            (middle + radius * angle.cos(), spring + radius * angle.sin())
        })
        .collect()
}

/// A curve from `a` to `c`, drawn toward `b`.
fn curve(a: Point, b: Point, c: Point) -> Vec<Point> {
    (0..=12)
        .map(|i| {
            let t = f64::from(i) / 12.0;
            let u = 1.0 - t;
            (
                u * u * a.0 + 2.0 * u * t * b.0 + t * t * c.0,
                u * u * a.1 + 2.0 * u * t * b.1 + t * t * c.1,
            )
        })
        .collect()
}

fn ellipse(centre: Point, rx: f64, ry: f64) -> Vec<Point> {
    (0..=24)
        .map(|i| {
            let angle = 2.0 * PI * f64::from(i) / 24.0;
            (centre.0 + rx * angle.cos(), centre.1 + ry * angle.sin())
        })
        .collect()
}

// The figures, in Braille dots: `#` a dot, rows from the top, two cells
// across and two rows down.

const PERSON: &[&str] = &[
    ".##.", ".##.", "#..#", "####", ".##.", ".##.", "#..#", "#..#",
];
const WALKER: &[&str] = &[
    "..##", "..##", ".##.", "####", ".##.", ".##.", ".#.#", "#..#",
];
const TREE: &[&str] = &[
    ".##.", "####", "####", "####", ".##.", ".##.", ".##.", ".##.",
];
const LAMP: &[&str] = &[
    ".##.", "####", "####", ".##.", ".##.", ".##.", ".##.", "####",
];
const STALL: &[&str] = &[
    "####", "####", "#..#", "#..#", "####", "####", "#..#", "#..#",
];
const FLAG: &[&str] = &[
    "####", "###.", "##..", "#...", "#...", "#...", "#...", "#...",
];
const WELL: &[&str] = &[
    ".##.", "####", "#..#", "#..#", "####", "####", "####", "....",
];
const BENCH: &[&str] = &[
    "....", "....", "....", "####", "#..#", "####", "#..#", "#..#",
];
const FOUNTAIN: &[&str] = &[
    ".##.", "#..#", ".##.", ".##.", "####", "####", ".##.", "####",
];
const CYPRESS: &[&str] = &[
    ".##.", ".##.", "####", "####", "####", "####", ".##.", ".##.",
];

// The miniatures, in Braille dots: `#` a dot, rows from the top, every one
// standing on its bottom row.

const GOTHIC3: &[&str] = &[
    ".....#..............#.....",
    ".....##.............##....",
    "....#.#.....##.....#.#....",
    "....#..#....##.....#..#...",
    "...#...#....##....#...#...",
    "...#....#...##....#....#..",
    "..#######..#..#..#######..",
    "..#.....#.#....#.#.....#..",
    "..#..#..##......##..#..#..",
    "..#..#..#........#..#..#..",
    "..#..#..#...##...#..#..#..",
    "..#.....#..#..#..#.....#..",
    "..#..#..#.#....#.#..#..#..",
    "..#..#..#.#....#.#..#..#..",
    "..#.....#.#....#.#.....#..",
    "##########################",
];

const GOTHIC2: &[&str] = &[
    "........##........",
    "........##........",
    ".......#..#.......",
    ".......#..#.......",
    ".......#..#.......",
    "......#....#......",
    "......######......",
    "......#....#......",
    ".....##.##.##.....",
    "...##.#.##.#.##...",
    ".##...#....#...##.",
    ".#....#....#....#.",
    ".#.#..#.##.#..#.#.",
    ".#.#..##..##..#.#.",
    ".#....##..##....#.",
    "##################",
];

const GOTHIC1: &[&str] = &[
    ".....##.....",
    ".....##.....",
    ".....##.....",
    "....#..#....",
    "...#....#...",
    "..#......#..",
    ".#........#.",
    ".#...##...#.",
    ".#..#..#..#.",
    ".#..#..#..#.",
    ".#..#..#..#.",
    "############",
];

const GOTHIC0: &[&str] = &[
    "...##...", "...##...", "..#..#..", "..#..#..", ".#....#.", ".#....#.", ".#....#.", "########",
];

const BAROQUE3: &[&str] = &[
    "............##............",
    "............##............",
    "............##............",
    "...........####...........",
    "..........#....#..........",
    ".........#......#.........",
    "........#........#........",
    "........#........#........",
    "#......############......#",
    "..#.#.#.#..####..#.#.#.#..",
    "###########....###########",
    "#.......#...##...#.......#",
    "#..#.#..#..#..#..#..#.#..#",
    "#..#.#..#..#..#..#..#.#..#",
    "#.......#..#..#..#.......#",
    "##########################",
];

const BAROQUE2: &[&str] = &[
    "..................",
    "........##........",
    "........##........",
    ".......####.......",
    "......#....#......",
    ".....#......#.....",
    "....#........#....",
    "....#........#....",
    "...############...",
    "....#..####..#....",
    "#...###....###...#",
    "#####........#####",
    "#...#...##...#...#",
    "#.#.#..#..#..#.#.#",
    "#.#.#..#..#..#.#.#",
    "##################",
];

const BAROQUE1: &[&str] = &[
    ".....##.....",
    "............",
    "....####....",
    "...#....#...",
    "..#......#..",
    "..#......#..",
    ".##########.",
    ".#........#.",
    ".#...##...#.",
    ".#..#..#..#.",
    ".#..#..#..#.",
    "############",
];

const BAROQUE0: &[&str] = &[
    "...##...", "..####..", "..#..#..", ".#....#.", "########", ".#....#.", ".#....#.", "########",
];

const ROMAN3: &[&str] = &[
    "..........................",
    "............##............",
    "...........#..#...........",
    "..........#....#..........",
    "..........#.##.#..........",
    "..........#.##.#..........",
    "........##########........",
    "....####..........####....",
    ".###..................###.",
    ".#......................#.",
    ".#..#..#...####...#..#..#.",
    ".#.#.##.#.#....#.#.##.#.#.",
    ".#.#.##.#.#....#.#.##.#.#.",
    ".#........#....#........#.",
    ".#........#....#........#.",
    "##########################",
];

const ROMAN2: &[&str] = &[
    "..................",
    "........##........",
    ".......#..#.......",
    "......#....#......",
    "......#.##.#......",
    "......#.##.#......",
    "......#....#......",
    ".....########.....",
    "...##........##...",
    ".##............##.",
    ".#..............#.",
    ".#..#..####..#..#.",
    ".#.#..#....#..#.#.",
    ".#.#..#....#..#.#.",
    ".#....#....#....#.",
    "##################",
];

const ROMAN1: &[&str] = &[
    ".....##.....",
    ".....##.....",
    ".....##.....",
    "...##..#....",
    "..#.....##..",
    ".#........#.",
    ".#........#.",
    ".#...##...#.",
    ".#..#..#..#.",
    ".#..#..#..#.",
    ".#..#..#..#.",
    "############",
];

const ROMAN0: &[&str] = &[
    "........", "...##...", "..#..#..", ".#....#.", ".#....#.", ".#....#.", ".#....#.", "########",
];

const MONUMENT: &[&str] = &[
    "..##..", "..##..", "..##..", "..##..", "..##..", "..##..", ".####.", "######",
];
