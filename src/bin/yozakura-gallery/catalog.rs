//! What the gallery holds: the scenes the library draws, the themes in
//! `themes/`, and how to find them.

use std::fmt;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::Widget,
};
use yozakura_gallery::{Panorama, Scene, Sketch};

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

/// One thing in the gallery: a scene of the library, or a theme.
#[derive(Clone, Copy)]
pub(crate) enum Entry {
    Scene(Scene),
    Theme(&'static Theme),
}

impl Entry {
    /// The scenes, then the themes.
    pub(crate) fn all() -> Vec<Self> {
        Scene::ALL
            .into_iter()
            .map(Self::Scene)
            .chain(THEMES.iter().map(Self::Theme))
            .collect()
    }

    /// The scene or theme with this name, in any case, with hyphens,
    /// underscores or spaces between its words.
    pub(crate) fn find(name: &str) -> Option<Self> {
        if let Ok(scene) = name.parse() {
            return Some(Self::Scene(scene));
        }
        let name: String = name
            .trim()
            .chars()
            .map(|c| match c {
                '_' | ' ' => '-',
                c => c.to_ascii_lowercase(),
            })
            .collect();
        THEMES
            .iter()
            .find(|theme| theme.name == name)
            .map(Self::Theme)
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Scene(scene) => scene.name(),
            Self::Theme(theme) => theme.name,
        }
    }

    pub(crate) fn kind(self) -> &'static str {
        match self {
            Self::Scene(_) => "scene",
            Self::Theme(_) => "theme",
        }
    }

    /// What it shows, in full.
    pub(crate) fn about(self) -> &'static str {
        match self {
            Self::Scene(scene) => scene.title(),
            Self::Theme(theme) => theme.about,
        }
    }

    /// What it shows, in a few words: its first sentence.
    pub(crate) fn title(self) -> &'static str {
        let about = self.about();
        about
            .find(". ")
            .map_or(about.trim_end_matches('.'), |end| &about[..end])
    }

    pub(crate) fn tags(self) -> &'static [&'static str] {
        match self {
            Self::Scene(scene) => scene_tags(scene),
            Self::Theme(theme) => (theme.tags)(),
        }
    }

    /// The colours to draw the gallery in while it stands behind, in the
    /// order of [`STONE`]: a theme's own, or stone for a scene.
    pub(crate) fn palette(self) -> &'static [Color] {
        match self {
            Self::Scene(_) => &STONE,
            Self::Theme(theme) => (theme.palette)(),
        }
    }

    /// The dark ground its faint lines stand on.
    pub(crate) fn ground(self) -> Color {
        match self {
            Self::Scene(scene) => scene.ground(),
            Self::Theme(theme) => (theme.palette)().get(1).copied().unwrap_or(STONE[1]),
        }
    }

    /// Draws it in colour, filling the area; its horizon is a third of the
    /// way down unless it is given.
    pub(crate) fn panorama(self, area: Rect, buf: &mut Buffer, horizon: Option<u16>, clock: f64) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }
        let horizon = horizon.unwrap_or(area.height / 3);
        match self {
            Self::Scene(scene) => Panorama::new(scene)
                .clock(clock)
                .horizon(horizon)
                .render(area, buf),
            Self::Theme(theme) => (theme.panorama)(area, buf, horizon, clock),
        }
    }

    /// Draws it in faint lines on its ground, filling the area: a scene's
    /// sketch, or the lines a theme draws behind the page.
    pub(crate) fn lines(self, area: Rect, buf: &mut Buffer, clock: f64) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }
        for position in area.positions() {
            buf[position].reset();
        }
        buf.set_style(area, Style::new().bg(self.ground()));
        match self {
            Self::Scene(scene) => Sketch::new(scene).clock(clock).render(area, buf),
            Self::Theme(theme) => (theme.page)(area, buf, clock),
        }
    }

    /// Whether it answers every word of a search: a word is looked for in
    /// its name, its kind, what it shows and its tags, and a word that
    /// begins with `#` only at the start of a tag.
    pub(crate) fn matches(self, query: &str) -> bool {
        let tags = self.tags();
        let about = self.about().to_lowercase();
        query.split_whitespace().all(|word| {
            let word = word.to_lowercase();
            if let Some(tag) = word.strip_prefix('#') {
                return tags.iter().any(|t| t.starts_with(tag));
            }
            self.name().contains(&word)
                || self.kind() == word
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
        write!(f, "{} {}", self.kind(), self.name())
    }
}

/// What the gallery finds a scene by.
fn scene_tags(scene: Scene) -> &'static [&'static str] {
    match scene {
        Scene::MontSaintMichel => &["europe", "france", "dusk", "sea", "island"],
        Scene::Edinburgh => &["europe", "scotland", "evening", "castle", "town"],
        Scene::Venice => &["europe", "italy", "day", "canal", "cloud"],
        Scene::Dubrovnik => &["europe", "croatia", "afternoon", "sea", "harbour", "town"],
        Scene::MidnightTokyo => &["japan", "tokyo", "night", "city", "tower"],
        Scene::MountFuji => &["japan", "morning", "spring", "mountain", "cherry-blossom"],
        Scene::Yozakura => &["japan", "tokyo", "night", "spring", "cherry-blossom"],
        _ => &[],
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

    #[test]
    fn every_name_is_its_own_and_found_again() {
        let all = Entry::all();
        assert_eq!(all.len(), Scene::ALL.len() + THEMES.len());
        for (i, entry) in all.iter().enumerate() {
            assert!(
                all[..i].iter().all(|other| other.name() != entry.name()),
                "two are named {}",
                entry.name()
            );
            assert_eq!(Entry::find(entry.name()), Some(*entry));
        }
        assert_eq!(
            Entry::find("Mount_Fuji"),
            Some(Entry::Scene(Scene::MountFuji))
        );
        assert_eq!(Entry::find("atlantis"), None);
    }

    #[test]
    fn every_theme_says_what_it_shows_and_gives_what_notrium_reads() {
        let fit = |tag: &str| {
            !tag.is_empty()
                && tag
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        };
        for theme in THEMES {
            let entry = Entry::Theme(theme);
            assert!(!theme.about.is_empty(), "{}: say what it shows", theme.name);
            assert!(!entry.title().is_empty());
            assert!(!entry.tags().is_empty(), "{}: give it tags", theme.name);
            for tag in entry.tags() {
                assert!(
                    fit(tag),
                    "{}: write the tag `{tag}` in lower case, with hyphens",
                    theme.name
                );
            }
            assert_eq!(
                (theme.palette)().len(),
                13,
                "{}: give 13 colours",
                theme.name
            );
            let mark = (theme.mark)();
            assert_eq!(mark.len(), 4, "{}: give the mark four rows", theme.name);
            assert!(
                mark.iter()
                    .all(|row| row.chars().all(|c| c == '#' || c == '.')),
                "{}: draw the mark in `#` and `.`",
                theme.name
            );
            let wide = mark.first().map_or(0, |row| row.len());
            assert!(
                wide % 2 == 0 && mark.iter().all(|row| row.len() == wide),
                "{}: make the mark's rows as wide as each other, and even",
                theme.name
            );
            assert!(
                ["european", "japanese"].contains(&(theme.architecture)()),
                "{}: the architecture is \"european\" or \"japanese\"",
                theme.name
            );
        }
    }

    #[test]
    fn every_one_fills_its_area_at_any_size() {
        for entry in Entry::all() {
            for (width, height) in [(1, 1), (3, 2), (24, 6), (80, 24), (161, 47)] {
                let area = Rect::new(2, 1, width, height);
                let mut buf = Buffer::empty(Rect::new(0, 0, width + 4, height + 2));
                entry.panorama(area, &mut buf, None, 1234.5);
                entry.lines(area, &mut buf, 1234.5);
                if entry.kind() == "theme" || (width >= 24 && height >= 6) {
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
    }

    #[test]
    fn a_search_looks_at_the_name_what_it_shows_and_the_tags() {
        let yozakura = Entry::Scene(Scene::Yozakura);
        assert!(yozakura.matches(""));
        assert!(yozakura.matches("Yoza"));
        assert!(yozakura.matches("moat"));
        assert!(yozakura.matches("#cherry night"));
        assert!(yozakura.matches("scene"));
        assert!(!yozakura.matches("theme"));
        assert!(!yozakura.matches("#blossom"));
        assert!(!yozakura.matches("night europe"));
        for theme in THEMES {
            let entry = Entry::Theme(theme);
            assert!(entry.matches(theme.name));
            assert!(entry.matches("theme"));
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
