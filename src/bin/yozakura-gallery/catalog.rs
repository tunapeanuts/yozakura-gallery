//! What the gallery holds: the themes in `themes/`, and how to find them.

use std::fmt;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
};

/// A theme from `themes/`, built into the app by `build.rs`. What it leaves
/// out comes from [`defaults`].
pub(crate) struct Theme {
    pub(crate) name: &'static str,
    /// Its file, from the top of the repository.
    pub(crate) file: &'static str,
    /// The first paragraph of the file's `//!` lines.
    pub(crate) about: &'static str,
    pub(crate) tags: fn() -> &'static [&'static str],
    pub(crate) mark: fn() -> &'static [&'static str],
    pub(crate) palette: fn() -> &'static [Color],
    pub(crate) architecture: fn() -> &'static str,
    /// Draws the scene in an area, its horizon so many rows down, at so
    /// many seconds on the clock.
    pub(crate) panorama: fn(Rect, &mut Buffer, u16, f64),
    /// Draws the faint lines behind the page in an area.
    pub(crate) page: fn(Rect, &mut Buffer, f64),
}

include!(concat!(env!("OUT_DIR"), "/themes.rs"));

/// The stone colours notrium draws its screens in, in the order a theme's
/// `PALETTE` gives them: shadow, nave, apse, mortar, granite, ivory, tawny,
/// gold, slate, sea, sand, rust and rubric.
pub(crate) const STONE: [Color; 13] = [
    Color::Rgb(18, 17, 16),
    Color::Rgb(26, 25, 23),
    Color::Rgb(40, 38, 35),
    Color::Rgb(72, 69, 65),
    Color::Rgb(146, 141, 133),
    Color::Rgb(214, 207, 195),
    Color::Rgb(178, 165, 146),
    Color::Rgb(198, 162, 108),
    Color::Rgb(124, 136, 150),
    Color::Rgb(124, 146, 136),
    Color::Rgb(172, 158, 134),
    Color::Rgb(168, 98, 86),
    Color::Rgb(192, 124, 104),
];

/// The themes here that notrium comes with: it builds these files in when
/// it is built, and turns away a file in its themes folder named as one of
/// them.
const IN_NOTRIUM: [&str; 7] = [
    "dubrovnik",
    "edinburgh",
    "midnight-tokyo",
    "mont-saint-michel",
    "mount-fuji",
    "venice",
    "yozakura",
];

/// What a theme file may leave out, as notrium fills it in. Each is used
/// only while some theme leaves it out.
#[allow(dead_code)]
pub(crate) mod defaults {
    use ratatui::style::Color;
    use yozakura_gallery::Braille;

    pub(crate) const TAGS: [&str; 0] = [];

    pub(crate) const MARK: [&str; 4] = [
        ".........#..",
        "...##...###.",
        ".######..#..",
        "############",
    ];

    pub(crate) const PALETTE: [Color; 13] = super::STONE;

    pub(crate) const ARCHITECTURE: &str = "european";

    /// No lines behind the page.
    pub(crate) fn page(width: u16, height: u16, _seconds: f64) -> Braille {
        Braille::new(width, height)
    }
}

/// One theme in the gallery.
#[derive(Clone, Copy)]
pub(crate) struct Entry(&'static Theme);

impl Entry {
    /// Every theme, in the order of their names.
    pub(crate) fn all() -> Vec<Self> {
        THEMES.iter().map(Self).collect()
    }

    /// The theme with this name, in any case, with hyphens, underscores or
    /// spaces between its words; or else the only one whose name holds it,
    /// so that `fuji` will do for mount-fuji.
    pub(crate) fn find(name: &str) -> Option<Self> {
        let name: String = name
            .trim()
            .chars()
            .map(|c| match c {
                '_' | ' ' => '-',
                c => c.to_ascii_lowercase(),
            })
            .collect();
        if name.is_empty() {
            return None;
        }
        if let Some(theme) = THEMES.iter().find(|theme| theme.name == name) {
            return Some(Self(theme));
        }
        let mut holding = THEMES.iter().filter(|theme| theme.name.contains(&name));
        match (holding.next(), holding.next()) {
            (Some(theme), None) => Some(Self(theme)),
            _ => None,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        self.0.name
    }

    /// Its file, from the top of the repository.
    pub(crate) fn file(self) -> &'static str {
        self.0.file
    }

    /// What it shows, in full.
    pub(crate) fn about(self) -> &'static str {
        self.0.about
    }

    /// What it shows, in a few words: its first sentence.
    pub(crate) fn title(self) -> &'static str {
        let about = self.about();
        about
            .find(". ")
            .map_or(about.trim_end_matches('.'), |end| &about[..end])
    }

    pub(crate) fn tags(self) -> &'static [&'static str] {
        (self.0.tags)()
    }

    pub(crate) fn mark(self) -> &'static [&'static str] {
        (self.0.mark)()
    }

    /// The colours to draw the gallery in while it stands behind, in the
    /// order of [`STONE`].
    pub(crate) fn palette(self) -> &'static [Color] {
        (self.0.palette)()
    }

    /// The ui notrium draws its Graph with under this theme: the name of a
    /// file in `ui/`.
    pub(crate) fn architecture(self) -> &'static str {
        (self.0.architecture)()
    }

    /// Whether notrium comes with it, so that it needs no file there.
    pub(crate) fn in_notrium(self) -> bool {
        IN_NOTRIUM.contains(&self.name())
    }

    /// The dark ground its faint lines stand on.
    pub(crate) fn ground(self) -> Color {
        self.palette().get(1).copied().unwrap_or(STONE[1])
    }

    /// Draws it in colour, filling the area; its horizon is a third of the
    /// way down unless it is given.
    pub(crate) fn panorama(self, area: Rect, buf: &mut Buffer, horizon: Option<u16>, clock: f64) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }
        let horizon = horizon.unwrap_or(area.height / 3);
        (self.0.panorama)(area, buf, horizon, clock);
    }

    /// Draws the lines it puts behind the page, on its ground, filling the
    /// area.
    pub(crate) fn lines(self, area: Rect, buf: &mut Buffer, clock: f64) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }
        for position in area.positions() {
            buf[position].reset();
        }
        buf.set_style(area, Style::new().bg(self.ground()));
        (self.0.page)(area, buf, clock);
    }

    /// Whether it answers every word of a search: a word is looked for in
    /// its name, what it shows and its tags, and a word that begins with
    /// `#` only at the start of a tag.
    pub(crate) fn matches(self, query: &str) -> bool {
        let tags = self.tags();
        let about = self.about().to_lowercase();
        query.split_whitespace().all(|word| {
            let word = word.to_lowercase();
            if let Some(tag) = word.strip_prefix('#') {
                return tags.iter().any(|t| t.starts_with(tag));
            }
            self.name().contains(&word)
                || about.contains(&word)
                || tags.iter().any(|t| t.contains(&word))
        })
    }
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.name() == other.name()
    }
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A theme's mark as Braille characters on one line, two dots across and
/// four down to each.
pub(crate) fn braille(mark: &[&str]) -> String {
    let rows: Vec<Vec<bool>> = mark
        .iter()
        .take(4)
        .map(|row| row.chars().map(|c| c == '#').collect())
        .collect();
    let wide = rows.iter().map(Vec::len).max().unwrap_or(0);
    let dot = |x: usize, y: usize| rows.get(y).and_then(|row| row.get(x)) == Some(&true);
    // The bit of each dot, by row, left then right.
    const BITS: [[u32; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];
    (0..wide.div_ceil(2))
        .map(|column| {
            let mut bits = 0;
            for (y, pair) in BITS.iter().enumerate() {
                for (side, bit) in pair.iter().enumerate() {
                    if dot(2 * column + side, y) {
                        bits |= bit;
                    }
                }
            }
            char::from_u32(0x2800 + bits).unwrap_or(' ')
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str) -> Entry {
        Entry::all()
            .into_iter()
            .find(|entry| entry.name() == name)
            .expect("it is in the gallery")
    }

    #[test]
    fn every_name_is_its_own_and_found_again() {
        let all = Entry::all();
        assert_eq!(all.len(), THEMES.len());
        for (i, entry) in all.iter().enumerate() {
            assert!(
                all[..i].iter().all(|other| other.name() != entry.name()),
                "two are named {}",
                entry.name()
            );
            assert_eq!(Entry::find(entry.name()), Some(*entry));
        }
        assert_eq!(Entry::find("Mount_Fuji"), Some(named("mount-fuji")));
        // A word that only one name holds will do for it.
        assert_eq!(Entry::find("fuji"), Some(named("mount-fuji")));
        assert_eq!(Entry::find("Tokyo"), Some(named("midnight-tokyo")));
        assert_eq!(Entry::find("o"), None);
        assert_eq!(Entry::find(" "), None);
        assert_eq!(Entry::find("atlantis"), None);
        for name in IN_NOTRIUM {
            assert!(
                all.iter().any(|entry| entry.name() == name),
                "{name} is not here"
            );
        }
    }

    #[test]
    fn every_theme_says_what_it_shows_and_gives_what_notrium_reads() {
        let fit = |tag: &str| {
            !tag.is_empty()
                && tag
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        };
        for entry in Entry::all() {
            let name = entry.name();
            assert!(!entry.about().is_empty(), "{name}: say what it shows");
            assert!(!entry.title().is_empty());
            assert!(!entry.tags().is_empty(), "{name}: give it tags");
            for tag in entry.tags() {
                assert!(
                    fit(tag),
                    "{name}: write the tag `{tag}` in lower case, with hyphens"
                );
            }
            assert_eq!(entry.palette().len(), 13, "{name}: give 13 colours");
            let mark = entry.mark();
            assert_eq!(mark.len(), 4, "{name}: give the mark four rows");
            assert!(
                mark.iter()
                    .all(|row| row.chars().all(|c| c == '#' || c == '.')),
                "{name}: draw the mark in `#` and `.`"
            );
            let wide = mark.first().map_or(0, |row| row.len());
            assert!(
                wide % 2 == 0 && mark.iter().all(|row| row.len() == wide),
                "{name}: make the mark's rows as wide as each other, and even"
            );
            let ui = format!(
                "{}/ui/{}.rs",
                env!("CARGO_MANIFEST_DIR"),
                entry.architecture()
            );
            assert!(
                std::path::Path::new(&ui).is_file(),
                "{name}: name a file in ui/ as the architecture"
            );
        }
    }

    #[test]
    fn every_one_fills_its_area_at_any_size() {
        for entry in Entry::all() {
            for (width, height) in [(1, 1), (3, 2), (23, 5), (24, 6), (80, 24), (161, 47)] {
                let area = Rect::new(2, 1, width, height);
                let mut buf = Buffer::empty(Rect::new(0, 0, width + 4, height + 2));
                entry.panorama(area, &mut buf, None, 1234.5);
                entry.lines(area, &mut buf, 1234.5);
                let mut buf = Buffer::empty(area);
                entry.panorama(area, &mut buf, Some(height / 4), 61.0);
                for position in area.positions() {
                    assert!(
                        matches!(buf[position].bg, Color::Rgb(..)),
                        "{entry:?} leaves {position:?} empty at {width}x{height}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_one_is_the_same_each_time_and_moves_only_a_little() {
        let draw = |entry: Entry, clock| {
            let area = Rect::new(0, 0, 120, 36);
            let mut buf = Buffer::empty(area);
            entry.panorama(area, &mut buf, None, clock);
            buf
        };
        for entry in Entry::all() {
            let (a, b) = (draw(entry, 30.0), draw(entry, 30.0));
            assert_eq!(a, b, "{entry:?}");
            let later = draw(entry, 30.05);
            let changed = a
                .content()
                .iter()
                .zip(later.content())
                .filter(|(a, b)| a != b)
                .count();
            // Water shimmers and petals fall, but the scene is not drawn
            // anew: most of it holds still from one frame to the next.
            assert!(changed < a.content().len() / 2, "{entry:?}: {changed}");
        }
    }

    #[test]
    fn the_lines_behind_the_page_are_dots_alone() {
        for entry in Entry::all() {
            let area = Rect::new(0, 0, 100, 30);
            let mut buf = Buffer::empty(area);
            buf[(50, 15)].set_symbol("x");
            (entry.0.page)(area, &mut buf, 3.0);
            for cell in buf.content() {
                let braille = cell
                    .symbol()
                    .chars()
                    .all(|c| ('\u{2800}'..='\u{28ff}').contains(&c));
                assert!(
                    [" ", "x"].contains(&cell.symbol()) || braille,
                    "{entry:?} draws {}",
                    cell.symbol()
                );
                assert_eq!(cell.bg, Color::Reset, "{entry:?}");
            }
        }
    }

    #[test]
    fn a_search_looks_at_the_name_what_it_shows_and_the_tags() {
        let yozakura = named("yozakura");
        assert!(yozakura.matches(""));
        assert!(yozakura.matches("Yoza"));
        assert!(yozakura.matches("moat"));
        assert!(yozakura.matches("#cherry night"));
        assert!(!yozakura.matches("#blossom"));
        assert!(!yozakura.matches("night europe"));
        for entry in Entry::all() {
            assert!(entry.matches(entry.name()));
            for tag in entry.tags() {
                assert!(entry.matches(&format!("#{tag}")));
            }
        }
    }

    #[test]
    fn a_mark_becomes_braille() {
        assert_eq!(braille(&["#.", ".#", "#.", ".#"]), "\u{2895}");
        assert_eq!(braille(&["###", "...", "...", "..."]), "\u{2809}\u{2801}");
        assert_eq!(braille(&[]), "");
    }
}
