//! What the gallery holds: the files on each of its shelves, the themes in
//! `themes/` and the uis in `ui/`, and how to find them.

use std::fmt;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
};
use yozakura_gallery::town::{Ink, Kind, Pen, Piece};

use crate::preview;

/// A shelf of the gallery: one of its folders, and the files in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Shelf {
    /// Scenes that fill the terminal, in `themes/`.
    #[default]
    Themes,
    /// The looks of a program's screens, in `ui/`.
    Ui,
}

impl Shelf {
    /// Every shelf, in the order Tab goes through them.
    pub(crate) const ALL: [Self; 2] = [Self::Themes, Self::Ui];

    /// Its folder, by which the gallery and `--in` name it.
    pub(crate) fn folder(self) -> &'static str {
        match self {
            Self::Themes => "themes",
            Self::Ui => "ui",
        }
    }

    /// The shelf of the folder `folder`, with or without its `/`.
    pub(crate) fn named(folder: &str) -> Option<Self> {
        let folder = folder.trim().trim_end_matches('/').to_ascii_lowercase();
        Self::ALL.into_iter().find(|shelf| shelf.folder() == folder)
    }

    /// The shelf after this one.
    pub(crate) fn next(self) -> Self {
        let at = Self::ALL
            .iter()
            .position(|&shelf| shelf == self)
            .unwrap_or(0);
        Self::ALL[(at + 1) % Self::ALL.len()]
    }
}

/// A theme from `themes/`, built into the app by `build.rs`. What it leaves
/// out comes from [`defaults`].
pub(crate) struct Theme {
    pub(crate) name: &'static str,
    /// Its file, from the top of the repository.
    pub(crate) file: &'static str,
    /// The first paragraph of the file's `//!` lines.
    pub(crate) about: &'static str,
    pub(crate) tags: fn() -> &'static [&'static str],
    pub(crate) author: fn() -> &'static str,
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

/// A figure in the streets of a town plan: at full size, and in one cell.
pub(crate) type Figure = (&'static [&'static str], &'static [&'static str]);

/// A ui from `ui/`, built into the app by `build.rs`: everything its file
/// gives (see `docs/making-ui.md`).
pub(crate) struct Ui {
    pub(crate) name: &'static str,
    /// Its file, from the top of the repository.
    pub(crate) file: &'static str,
    /// The first paragraph of the file's `//!` lines.
    pub(crate) about: &'static str,
    pub(crate) tags: &'static [&'static str],
    pub(crate) author: &'static str,
    pub(crate) kinds: [&'static str; 3],
    pub(crate) parts: [&'static str; 5],
    pub(crate) frame: fn(&mut Pen, Kind, &[usize], &Ink),
    pub(crate) piece: fn(&mut Pen, Kind, (usize, usize), Option<&Piece>, &Ink),
    pub(crate) alone: fn(&mut Pen, usize, usize, Color),
    pub(crate) miniature: fn(Option<Kind>, usize, usize) -> &'static [&'static str],
    pub(crate) street: &'static [Figure],
}

include!(concat!(env!("OUT_DIR"), "/uis.rs"));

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

/// A program that takes files from the gallery.
struct Taker {
    name: &'static str,
    /// What it takes from each shelf it takes from.
    takes: &'static [Takes],
}

/// How a program takes the files on one shelf.
struct Takes {
    shelf: Shelf,
    /// The command that takes one it does not come with from the gallery,
    /// given the file's name.
    adds: &'static str,
    /// The option that tells it to use one.
    option: &'static str,
    /// Those it comes with: it builds these files in when it is built, and
    /// turns away a file in its folder named as one of them.
    comes_with: &'static [&'static str],
}

/// How a program uses one file.
pub(crate) struct Way {
    pub(crate) taker: &'static str,
    /// The command that takes the file from here, unless the program comes
    /// with it.
    pub(crate) adds: Option<String>,
    /// The command that starts the program with it.
    pub(crate) starts: String,
}

impl Way {
    /// The commands to run, in their order, to start the program with it.
    pub(crate) fn commands(&self) -> impl Iterator<Item = &str> {
        self.adds
            .as_deref()
            .into_iter()
            .chain([self.starts.as_str()])
    }
}

/// The programs that take files from the gallery.
const TAKERS: [Taker; 1] = [Taker {
    name: "notrium",
    takes: &[
        Takes {
            shelf: Shelf::Themes,
            adds: "notrium --add-theme",
            option: "--theme",
            comes_with: &[
                "dubrovnik",
                "edinburgh",
                "kiyomizu",
                "midnight-tokyo",
                "mont-saint-michel",
                "mount-fuji",
                "venice",
                "yozakura",
            ],
        },
        Takes {
            shelf: Shelf::Ui,
            adds: "notrium --add-ui",
            option: "--ui",
            comes_with: &["european", "japanese"],
        },
    ],
}];

/// What a theme file may leave out, as notrium fills it in. Each is used
/// only while some theme leaves it out.
#[allow(dead_code)]
pub(crate) mod defaults {
    use ratatui::style::Color;
    use yozakura_gallery::Braille;

    pub(crate) const TAGS: [&str; 0] = [];

    pub(crate) const AUTHOR: &str = "";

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

/// One file in the gallery: a theme or a ui.
#[derive(Clone, Copy)]
pub(crate) struct Entry(File);

#[derive(Clone, Copy)]
enum File {
    Theme(&'static Theme),
    Ui(&'static Ui),
}

impl Entry {
    /// Every one on `shelf`, in the order of their names.
    pub(crate) fn on(shelf: Shelf) -> Vec<Self> {
        match shelf {
            Shelf::Themes => THEMES
                .iter()
                .map(|theme| Self(File::Theme(theme)))
                .collect(),
            Shelf::Ui => UIS.iter().map(|ui| Self(File::Ui(ui))).collect(),
        }
    }

    /// The one on `shelf` with this name, in any case, with hyphens,
    /// underscores or spaces between its words; or else the only one whose
    /// name holds it, so that `fuji` will do for mount-fuji.
    pub(crate) fn find(shelf: Shelf, name: &str) -> Option<Self> {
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
        let all = Self::on(shelf);
        if let Some(&entry) = all.iter().find(|entry| entry.name() == name) {
            return Some(entry);
        }
        let mut holding = all.into_iter().filter(|entry| entry.name().contains(&name));
        match (holding.next(), holding.next()) {
            (Some(entry), None) => Some(entry),
            _ => None,
        }
    }

    /// The shelf it is on.
    pub(crate) fn shelf(self) -> Shelf {
        match self.0 {
            File::Theme(_) => Shelf::Themes,
            File::Ui(_) => Shelf::Ui,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self.0 {
            File::Theme(theme) => theme.name,
            File::Ui(ui) => ui.name,
        }
    }

    /// Its file, from the top of the repository.
    pub(crate) fn file(self) -> &'static str {
        match self.0 {
            File::Theme(theme) => theme.file,
            File::Ui(ui) => ui.file,
        }
    }

    /// What it shows, in full.
    pub(crate) fn about(self) -> &'static str {
        match self.0 {
            File::Theme(theme) => theme.about,
            File::Ui(ui) => ui.about,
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
        match self.0 {
            File::Theme(theme) => (theme.tags)(),
            File::Ui(ui) => ui.tags,
        }
    }

    /// Who made it, by their name on GitHub, if its file says.
    pub(crate) fn author(self) -> Option<&'static str> {
        let author = match self.0 {
            File::Theme(theme) => (theme.author)(),
            File::Ui(ui) => ui.author,
        };
        (!author.is_empty()).then_some(author)
    }

    /// A theme's mark; a ui has none.
    pub(crate) fn mark(self) -> &'static [&'static str] {
        match self.0 {
            File::Theme(theme) => (theme.mark)(),
            File::Ui(_) => &[],
        }
    }

    /// The colours to draw the gallery in while it stands behind, in the
    /// order of [`STONE`]: a ui's are the stone's.
    pub(crate) fn palette(self) -> &'static [Color] {
        match self.0 {
            File::Theme(theme) => (theme.palette)(),
            File::Ui(_) => &STONE,
        }
    }

    /// The ui a theme names for notrium's Graph, the name of a file in
    /// `ui/`; none for a ui.
    pub(crate) fn architecture(self) -> Option<&'static str> {
        match self.0 {
            File::Theme(theme) => Some((theme.architecture)()),
            File::Ui(_) => None,
        }
    }

    /// The ui it is, if it is one.
    pub(crate) fn ui(self) -> Option<&'static Ui> {
        match self.0 {
            File::Theme(_) => None,
            File::Ui(ui) => Some(ui),
        }
    }

    /// Whether it moves with the clock, as a theme does, and so can be held
    /// still and drawn in faint lines.
    pub(crate) fn moves(self) -> bool {
        matches!(self.0, File::Theme(_))
    }

    /// How each program that takes the files on its shelf uses it: the
    /// program's name, and what to do.
    pub(crate) fn uses(self) -> Vec<(&'static str, String)> {
        self.ways()
            .into_iter()
            .map(|way| {
                let what = match way.adds {
                    Some(adds) => format!("add it: {adds}"),
                    None => format!("comes with it: {}", way.starts),
                };
                (way.taker, what)
            })
            .collect()
    }

    /// How each program that takes the files on its shelf uses it.
    pub(crate) fn ways(self) -> Vec<Way> {
        let name = self.name();
        TAKERS
            .iter()
            .flat_map(|taker| {
                taker
                    .takes
                    .iter()
                    .filter(|takes| takes.shelf == self.shelf())
                    .map(move |takes| Way {
                        taker: taker.name,
                        adds: (!takes.comes_with.contains(&name))
                            .then(|| format!("{} {name}", takes.adds)),
                        starts: format!("{} {} {name}", taker.name, takes.option),
                    })
            })
            .collect()
    }

    /// The dark ground its faint lines stand on.
    pub(crate) fn ground(self) -> Color {
        self.palette().get(1).copied().unwrap_or(STONE[1])
    }

    /// Draws it in colour, filling the area; a theme's horizon is a third of
    /// the way down unless it is given. A ui draws what it draws, laid out
    /// to be looked at.
    pub(crate) fn panorama(self, area: Rect, buf: &mut Buffer, horizon: Option<u16>, clock: f64) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }
        match self.0 {
            File::Theme(theme) => {
                let horizon = horizon.unwrap_or(area.height / 3);
                (theme.panorama)(area, buf, horizon, clock);
                shown_as_drawn(buf);
            }
            File::Ui(ui) => preview::draw(ui, area, buf),
        }
    }

    /// Draws the lines a theme puts behind the page, on its ground, filling
    /// the area; a ui, drawn in lines already, as it always is.
    pub(crate) fn lines(self, area: Rect, buf: &mut Buffer, clock: f64) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }
        let File::Theme(theme) = self.0 else {
            return self.panorama(area, buf, None, clock);
        };
        for position in area.positions() {
            buf[position].reset();
        }
        buf.set_style(area, Style::new().bg(self.ground()));
        (theme.page)(area, buf, clock);
        shown_as_drawn(buf);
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
        self.shelf() == other.shelf() && self.name() == other.name()
    }
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Blanks each cell a theme has put a control character in, anywhere in
/// `buf`: a terminal would act on it rather than show it, and the cells
/// after it would not stand where they are drawn.
fn shown_as_drawn(buf: &mut Buffer) {
    for cell in &mut buf.content {
        if cell.symbol().contains(char::is_control) {
            cell.set_symbol(" ");
        }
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

    fn themes() -> Vec<Entry> {
        Entry::on(Shelf::Themes)
    }

    fn named(name: &str) -> Entry {
        themes()
            .into_iter()
            .find(|entry| entry.name() == name)
            .expect("it is in the gallery")
    }

    #[test]
    fn every_name_is_its_own_and_found_again() {
        for shelf in Shelf::ALL {
            let all = Entry::on(shelf);
            assert!(!all.is_empty(), "{shelf:?} is empty");
            for (i, entry) in all.iter().enumerate() {
                assert!(
                    all[..i].iter().all(|other| other.name() != entry.name()),
                    "two are named {}",
                    entry.name()
                );
                assert_eq!(entry.shelf(), shelf);
                assert_eq!(Entry::find(shelf, entry.name()), Some(*entry));
            }
        }
        assert_eq!(themes().len(), THEMES.len());
        let find = |name| Entry::find(Shelf::Themes, name);
        assert_eq!(find("Mount_Fuji"), Some(named("mount-fuji")));
        // A word that only one name holds will do for it.
        assert_eq!(find("fuji"), Some(named("mount-fuji")));
        assert_eq!(find("Tokyo"), Some(named("midnight-tokyo")));
        assert_eq!(find("o"), None);
        assert_eq!(find(" "), None);
        assert_eq!(find("atlantis"), None);
        // Each shelf holds only its own.
        assert_eq!(find("european"), None);
        let japanese = Entry::find(Shelf::Ui, "jap").expect("a ui is found by a part of its name");
        assert_eq!(japanese.name(), "japanese");
        assert_eq!(japanese.file(), "ui/japanese.rs");
    }

    #[test]
    fn a_shelf_is_named_by_its_folder() {
        for shelf in Shelf::ALL {
            assert_eq!(Shelf::named(shelf.folder()), Some(shelf));
            assert_eq!(Shelf::named(&format!("{}/", shelf.folder())), Some(shelf));
        }
        assert_eq!(Shelf::named(" UI "), Some(Shelf::Ui));
        assert_eq!(Shelf::named("scenes"), None);
        assert_eq!(Shelf::Themes.next(), Shelf::Ui);
        assert_eq!(Shelf::Ui.next(), Shelf::Themes);
    }

    #[test]
    fn what_a_program_comes_with_is_here_and_how_to_use_each_is_said() {
        for taker in &TAKERS {
            for takes in taker.takes {
                let here = Entry::on(takes.shelf);
                for name in takes.comes_with {
                    assert!(
                        here.iter().any(|entry| entry.name() == *name),
                        "{} comes with {name}, which is not in {}/",
                        taker.name,
                        takes.shelf.folder()
                    );
                }
            }
        }
        let uses = |entry: Entry| entry.uses();
        assert_eq!(
            uses(named("yozakura")),
            [(
                "notrium",
                "comes with it: notrium --theme yozakura".to_owned()
            )]
        );
        assert_eq!(
            uses(named("moonlit-bay")),
            [(
                "notrium",
                "add it: notrium --add-theme moonlit-bay".to_owned()
            )]
        );
        let european = Entry::find(Shelf::Ui, "european").expect("it is here");
        assert_eq!(
            uses(european),
            [("notrium", "comes with it: notrium --ui european".to_owned())]
        );
    }

    #[test]
    fn every_ui_says_what_it_draws_and_names_its_kinds_and_parts() {
        for entry in Entry::on(Shelf::Ui) {
            let name = entry.name();
            let ui = entry.ui().expect("it is a ui");
            assert!(!entry.about().is_empty() && !entry.title().is_empty());
            assert!(!entry.tags().is_empty(), "{name}: give it tags");
            assert!(
                ui.kinds
                    .iter()
                    .chain(&ui.parts)
                    .all(|named| !named.is_empty())
            );
            assert!(!entry.moves() && entry.mark().is_empty());
            assert_eq!(entry.palette(), STONE);
            assert!(entry.matches(name) && entry.matches(&format!("#{}", entry.tags()[0])));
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
        for entry in themes() {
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
            let architecture = entry.architecture().unwrap_or_default();
            assert!(
                Entry::find(Shelf::Ui, architecture).is_some_and(|ui| ui.name() == architecture),
                "{name}: name a file in ui/ as the architecture"
            );
        }
    }

    #[test]
    fn every_author_is_a_name_github_could_have() {
        for entry in Entry::on(Shelf::Themes)
            .into_iter()
            .chain(Entry::on(Shelf::Ui))
        {
            if let Some(author) = entry.author() {
                assert!(
                    author.len() <= 39
                        && !author.starts_with('-')
                        && author
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '-'),
                    "{}: give AUTHOR a GitHub name, without `@`, not `{author}`",
                    entry.name()
                );
            }
        }
    }

    #[test]
    fn every_one_fills_its_area_at_any_size() {
        for entry in Entry::on(Shelf::Themes)
            .into_iter()
            .chain(Entry::on(Shelf::Ui))
        {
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
        for entry in themes() {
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
        for theme in THEMES {
            let entry = Entry(File::Theme(theme));
            let area = Rect::new(0, 0, 100, 30);
            let mut buf = Buffer::empty(area);
            buf[(50, 15)].set_symbol("x");
            (theme.page)(area, &mut buf, 3.0);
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
        for entry in themes() {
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

    #[test]
    fn a_control_character_a_theme_draws_is_not_shown() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 5, 1));
        for (x, symbol) in ["\u{1b}[1m", "\u{7}", "a", "\u{28ff}", "東"]
            .into_iter()
            .enumerate()
        {
            buf[(x as u16, 0)].set_symbol(symbol);
        }
        shown_as_drawn(&mut buf);
        let shown: Vec<&str> = buf.content.iter().map(|cell| cell.symbol()).collect();
        assert_eq!(shown, [" ", " ", "a", "\u{28ff}", "東"]);
    }
}
