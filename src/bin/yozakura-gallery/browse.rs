//! The gallery: a list of what is on one of its shelves to search, the
//! themes first, over a theme chosen at random.

use std::{
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hasher},
    io,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Position, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph, Widget, Wrap},
};

use crate::{
    FRAME,
    catalog::{Entry, STONE, Shelf, braille},
    view::{Leave, Look, Viewer},
};

/// The width of the list of names.
const LIST: u16 = 26;

/// What a key asks of the gallery.
#[derive(Debug, PartialEq)]
enum Ask {
    Nothing,
    Watch,
    Quit,
}

/// The gallery on the screen.
pub(crate) struct Gallery {
    /// The shelf searched.
    shelf: Shelf,
    /// What is on it.
    entries: Vec<Entry>,
    /// The themes, one of which stands behind whichever shelf is searched.
    themes: Vec<Entry>,
    /// What is typed in the search.
    query: String,
    typing: bool,
    /// Those that match the search, as places in `entries`.
    found: Vec<usize>,
    /// Which of `found` is chosen.
    chosen: usize,
    /// Which of `themes` stands behind.
    behind: usize,
    clock: f64,
    /// The still picture of the chosen one, kept while it stays chosen.
    picture: Option<Picture>,
}

struct Picture {
    entry: Entry,
    cells: Buffer,
}

impl Gallery {
    /// The gallery, open at `shelf`.
    pub(crate) fn new(shelf: Shelf, clock: f64) -> Self {
        let themes = Entry::on(Shelf::Themes);
        let behind = random(themes.len());
        let mut gallery = Self {
            shelf,
            entries: Vec::new(),
            themes,
            query: String::new(),
            typing: false,
            found: Vec::new(),
            chosen: 0,
            behind,
            clock,
            picture: None,
        };
        gallery.open(shelf);
        gallery
    }

    /// Searches `shelf` instead, for what is typed already. Among the
    /// themes the one behind is chosen first.
    fn open(&mut self, shelf: Shelf) {
        self.shelf = shelf;
        self.entries = Entry::on(shelf);
        self.found.clear();
        self.search();
        let behind = self.themes.get(self.behind).copied();
        self.chosen = self
            .found
            .iter()
            .position(|&i| Some(self.entries[i]) == behind)
            .unwrap_or(0);
    }

    pub(crate) fn run(mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        let mut last = Instant::now();
        loop {
            let now = Instant::now();
            self.clock += (now - last).as_secs_f64().min(0.1);
            last = now;
            terminal.draw(|frame| self.draw(frame))?;
            if !event::poll(FRAME)? {
                continue;
            }
            let Event::Key(key) = event::read()? else {
                continue;
            };
            if key.kind == KeyEventKind::Release {
                continue;
            }
            match self.press(key) {
                Ask::Nothing => {}
                Ask::Quit => return Ok(()),
                Ask::Watch => {
                    let shown = self.found.iter().map(|&i| self.entries[i]).collect();
                    let look = Look {
                        sketch: false,
                        still: false,
                        cycle: None,
                    };
                    let mut viewer = Viewer::new(shown, self.chosen, look, self.clock, true);
                    let leave = viewer.run(terminal)?;
                    self.clock = viewer.clock;
                    last = Instant::now();
                    match leave {
                        Leave::Back(index) => self.chosen = index,
                        Leave::Quit => return Ok(()),
                    }
                }
            }
        }
    }

    /// Acts on a key.
    fn press(&mut self, key: KeyEvent) -> Ask {
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            return Ask::Quit;
        }
        match key.code {
            KeyCode::Tab => self.open(self.shelf.next()),
            KeyCode::Up => self.choose(-1),
            KeyCode::Down => self.choose(1),
            KeyCode::PageUp => self.choose(-10),
            KeyCode::PageDown => self.choose(10),
            KeyCode::Enter if !self.found.is_empty() => {
                self.typing = false;
                return Ask::Watch;
            }
            _ if self.typing => match key.code {
                KeyCode::Esc => self.typing = false,
                KeyCode::Backspace => {
                    self.query.pop();
                    self.search();
                }
                KeyCode::Char(c) => {
                    self.query.push(c);
                    self.search();
                }
                _ => {}
            },
            KeyCode::Char('q') => return Ask::Quit,
            KeyCode::Esc if self.query.is_empty() => return Ask::Quit,
            KeyCode::Esc => {
                self.query.clear();
                self.search();
            }
            KeyCode::Char('/') => self.typing = true,
            KeyCode::Char('k') => self.choose(-1),
            KeyCode::Char('j') => self.choose(1),
            KeyCode::Char('g') | KeyCode::Home => self.chosen = 0,
            KeyCode::Char('G') | KeyCode::End => {
                self.chosen = self.found.len().saturating_sub(1);
            }
            KeyCode::Char('b') => {
                let chosen = self.found.get(self.chosen).map(|&i| self.entries[i]);
                if let Some(theme) = self.themes.iter().position(|&t| Some(t) == chosen) {
                    self.behind = theme;
                }
            }
            KeyCode::Char('r') => {
                let count = self.themes.len();
                if count > 1 {
                    // Any but the one behind now.
                    self.behind = (self.behind + 1 + random(count - 1)) % count;
                }
            }
            _ => {}
        }
        Ask::Nothing
    }

    /// Moves the choice up or down the list, stopping at its ends.
    fn choose(&mut self, by: isize) {
        let last = self.found.len().saturating_sub(1);
        self.chosen = self.chosen.saturating_add_signed(by).min(last);
    }

    /// Finds those that match the search, keeping the one chosen if it is
    /// among them.
    fn search(&mut self) {
        let chosen = self.found.get(self.chosen).copied();
        self.found = (0..self.entries.len())
            .filter(|&i| self.entries[i].matches(&self.query))
            .collect();
        self.chosen = chosen
            .and_then(|entry| self.found.iter().position(|&i| i == entry))
            .unwrap_or(0);
    }

    fn draw(&mut self, frame: &mut Frame) {
        let area = frame.area();
        let behind = self.themes[self.behind];
        let ink = Ink::of(behind);
        let small = area.width < 48 || area.height < 16;
        let panel = if small {
            area
        } else {
            // The panel covers the water and the ground, below what is
            // worth seeing, which stands above a horizon a quarter down.
            let top = area.height * 2 / 5;
            let width = area.width.saturating_sub(4).min(108);
            Rect::new(
                area.x + (area.width - width) / 2,
                area.y + top,
                width,
                area.height - top - 1,
            )
        };
        let buf = frame.buffer_mut();
        if !small {
            behind.panorama(area, buf, Some(area.height / 4), self.clock);
        }
        let cursor = self.panel(panel, buf, &ink);
        if let Some(cursor) = cursor {
            frame.set_cursor_position(cursor);
        }
    }

    /// Draws the panel: the search, the list and the chosen one. Gives
    /// where the cursor goes while a search is typed.
    fn panel(&mut self, area: Rect, buf: &mut Buffer, ink: &Ink) -> Option<Position> {
        Clear.render(area, buf);
        let count = format!(
            " {} of {} in {}/ · behind: {} ",
            self.found.len(),
            self.entries.len(),
            self.shelf.folder(),
            self.themes[self.behind].name()
        );
        let behind = if self.shelf == Shelf::Themes {
            "b behind · "
        } else {
            ""
        };
        let room = usize::from(area.width.saturating_sub(4));
        // The next shelf is named if there is room to.
        let tab = format!("tab {}/ · ", self.shelf.next().folder());
        let keys = match self.typing {
            true => [
                format!(" type to search · ↑↓ choose · enter watch · {tab}esc done "),
                " type to search · ↑↓ choose · enter watch · esc done ".to_owned(),
            ],
            false => [
                format!(" ↑↓ choose · / search · enter watch · {behind}r random · {tab}q quit "),
                format!(" ↑↓ choose · / search · enter watch · {behind}r random · q quit "),
            ],
        };
        let keys = keys
            .into_iter()
            .find(|keys| keys.chars().count() <= room)
            .unwrap_or_default();
        let mut block = Block::bordered()
            .border_style(Style::new().fg(ink.border))
            .style(Style::new().bg(ink.ground))
            .title(Line::styled(
                " yozakura-gallery ",
                Style::new().fg(ink.bright).add_modifier(Modifier::BOLD),
            ));
        if count.chars().count() + 20 <= room {
            block =
                block.title_top(Line::styled(count, Style::new().fg(ink.quiet)).right_aligned());
        }
        if !keys.is_empty() {
            block = block.title_bottom(Line::styled(keys, Style::new().fg(ink.quiet)));
        }
        let inner = block.inner(area);
        block.render(area, buf);
        let inner = Rect {
            x: inner.x + 1,
            width: inner.width.saturating_sub(2),
            ..inner
        };
        if inner.height < 3 || inner.width < 10 {
            return None;
        }

        // The search.
        let search = Rect { height: 1, ..inner };
        let line = if self.typing || !self.query.is_empty() {
            Line::from(vec![
                Span::styled("/ ", Style::new().fg(ink.accent)),
                Span::styled(self.query.as_str(), Style::new().fg(ink.bright)),
            ])
        } else {
            Line::from(vec![
                Span::styled("/ ", Style::new().fg(ink.accent)),
                Span::styled(
                    "search by name, by what it shows, or by #tag",
                    Style::new().fg(ink.quiet),
                ),
            ])
        };
        let cursor = self.typing.then(|| {
            let typed = u16::try_from(Line::raw(self.query.as_str()).width()).unwrap_or(u16::MAX);
            Position::new(
                (search.x + 2).saturating_add(typed).min(search.right() - 1),
                search.y,
            )
        });
        line.render(search, buf);

        // The list, and the chosen one beside it.
        let below = Rect {
            y: inner.y + 2,
            height: inner.height - 2,
            ..inner
        };
        let list = Rect {
            width: LIST.min(below.width),
            ..below
        };
        self.list(list, buf, ink);
        let gap = 3;
        if below.width > LIST + gap + 10 {
            let details = Rect {
                x: below.x + LIST + gap,
                width: below.width - LIST - gap,
                ..below
            };
            self.details(details, buf, ink);
        }
        cursor
    }

    fn list(&self, area: Rect, buf: &mut Buffer, ink: &Ink) {
        let rows = usize::from(area.height);
        if rows == 0 {
            return;
        }
        // The first one shown, so that the chosen one is always in sight.
        let first = (self.chosen + 1).saturating_sub(rows);
        for (row, &entry) in self.found.iter().skip(first).take(rows).enumerate() {
            let entry = self.entries[entry];
            let chosen = first + row == self.chosen;
            let line = Rect {
                y: area.y + row as u16,
                height: 1,
                ..area
            };
            let (marker, name, ground) = match chosen {
                true => (
                    Style::new().fg(ink.accent),
                    Style::new().fg(ink.accent).add_modifier(Modifier::BOLD),
                    ink.chosen,
                ),
                false => (Style::new(), Style::new().fg(ink.text), ink.ground),
            };
            buf.set_style(line, Style::new().bg(ground));
            let room = usize::from(area.width).saturating_sub(3);
            let mut shown: String = entry.name().chars().take(room).collect();
            if shown.len() < entry.name().len() {
                shown.pop();
                shown.push('…');
            }
            Line::from(vec![
                Span::styled(if chosen { "▸ " } else { "  " }, marker),
                Span::styled(shown, name),
            ])
            .render(line, buf);
        }
    }

    /// A still picture of the chosen one, what it shows, its tags and how
    /// to use it.
    fn details(&mut self, area: Rect, buf: &mut Buffer, ink: &Ink) {
        let Some(&index) = self.found.get(self.chosen) else {
            let nothing = format!("Nothing matches “{}”.", self.query);
            Paragraph::new(vec![
                Line::styled(nothing, Style::new().fg(ink.text)),
                Line::raw(""),
                Line::styled(
                    "Change the search, or press Esc twice to clear it.",
                    Style::new().fg(ink.quiet),
                ),
            ])
            .wrap(Wrap { trim: true })
            .render(area, buf);
            return;
        };
        let entry = self.entries[index];
        let mut title = vec![Span::styled(
            entry.name(),
            Style::new().fg(ink.accent).add_modifier(Modifier::BOLD),
        )];
        if !entry.mark().is_empty() {
            title.push(Span::styled(
                format!("  {}", braille(entry.mark())),
                Style::new().fg(ink.accent),
            ));
        }
        let tags: Vec<Span> = entry
            .tags()
            .iter()
            .flat_map(|tag| {
                [
                    Span::styled(format!("#{tag}"), Style::new().fg(ink.tag)),
                    Span::raw("  "),
                ]
            })
            .collect();
        let label =
            |name: &'static str| Span::styled(format!("{name:<9}"), Style::new().fg(ink.quiet));
        let value = |text: String| Span::styled(text, Style::new().fg(ink.text));
        let mut lines = vec![
            Line::from(title),
            Line::styled(entry.about(), Style::new().fg(ink.bright)),
            Line::from(tags),
            Line::raw(""),
            Line::from(vec![label("file"), value(entry.file().to_owned())]),
        ];
        if let Some(ui) = entry.architecture() {
            lines.push(Line::from(vec![label("ui"), value(ui.to_owned())]));
        }
        if let Some(ui) = entry.ui() {
            lines.push(Line::from(vec![label("kinds"), value(ui.kinds.join(", "))]));
            lines.push(Line::from(vec![label("parts"), value(ui.parts.join(", "))]));
        }
        for (taker, how) in entry.uses() {
            lines.push(Line::from(vec![label(taker), value(how)]));
        }
        // The picture takes what room the words leave, if it is enough.
        let words: u16 = lines
            .iter()
            .map(|line| {
                let text: String = line
                    .spans
                    .iter()
                    .map(|span| span.content.as_ref())
                    .collect();
                rows(text.trim_end(), usize::from(area.width))
            })
            .sum();
        let tall = area.height.saturating_sub(words + 1).min(10);
        let mut text = area;
        if area.width >= 24 && tall >= 6 {
            let frame = Rect {
                height: tall,
                ..area
            };
            self.picture(entry, frame, buf);
            text.y += tall + 1;
            text.height -= tall + 1;
        }
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .render(text, buf);
    }

    /// Draws the chosen one still, as it was when it was chosen.
    fn picture(&mut self, entry: Entry, area: Rect, buf: &mut Buffer) {
        let size = Rect::new(0, 0, area.width, area.height);
        let fresh = self
            .picture
            .as_ref()
            .is_none_or(|picture| picture.entry != entry || picture.cells.area != size);
        if fresh {
            let mut cells = Buffer::empty(size);
            entry.panorama(size, &mut cells, None, self.clock);
            self.picture = Some(Picture { entry, cells });
        }
        let Some(picture) = &self.picture else {
            return;
        };
        for position in size.positions() {
            let at = Position::new(area.x + position.x, area.y + position.y);
            if let Some(cell) = buf.cell_mut(at) {
                *cell = picture.cells[position].clone();
            }
        }
    }
}

/// How many rows `text` takes when it is broken at spaces to `width`.
fn rows(text: &str, width: usize) -> u16 {
    if width == 0 {
        return 1;
    }
    let (mut rows, mut used) = (1, 0);
    for word in text.split(' ').filter(|word| !word.is_empty()) {
        let wide = word.chars().count();
        if used > 0 && used + 1 + wide > width {
            rows += 1;
            used = wide;
        } else {
            used += usize::from(used > 0) + wide;
        }
        // A word wider than a row runs on into the next.
        while used > width {
            rows += 1;
            used -= width;
        }
    }
    rows
}

/// The colours of the panel, from the palette of the one behind.
struct Ink {
    ground: Color,
    chosen: Color,
    border: Color,
    quiet: Color,
    text: Color,
    bright: Color,
    accent: Color,
    tag: Color,
}

impl Ink {
    fn of(entry: Entry) -> Self {
        let palette = entry.palette();
        let stone = |i: usize| palette.get(i).copied().unwrap_or(STONE[i]);
        Self {
            ground: entry.ground(),
            chosen: stone(2),
            border: stone(3),
            quiet: stone(4),
            text: stone(6),
            bright: stone(5),
            accent: stone(7),
            tag: stone(9),
        }
    }
}

/// A number below `below`, different each time.
fn random(below: usize) -> usize {
    if below == 0 {
        return 0;
    }
    let mut hasher = RandomState::new().build_hasher();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    hasher.write_u128(now);
    (hasher.finish() % below as u64) as usize
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn typed(gallery: &mut Gallery, text: &str) {
        for c in text.chars() {
            assert_eq!(gallery.press(key(KeyCode::Char(c))), Ask::Nothing);
        }
    }

    #[test]
    fn a_search_narrows_the_list_and_keys_choose_from_it() {
        let mut gallery = Gallery::new(Shelf::Themes, 0.0);
        gallery.chosen = 0;
        assert_eq!(gallery.found.len(), gallery.entries.len());
        typed(&mut gallery, "/japan night");
        assert!(gallery.typing);
        let names: Vec<&str> = gallery
            .found
            .iter()
            .map(|&i| gallery.entries[i].name())
            .collect();
        assert!(names.contains(&"midnight-tokyo") && names.contains(&"yozakura"));
        assert!(!names.contains(&"venice"));
        // While the search is typed, letters go into it.
        typed(&mut gallery, "q");
        assert!(gallery.found.is_empty());
        assert_eq!(gallery.press(key(KeyCode::Enter)), Ask::Nothing);
        assert_eq!(gallery.press(key(KeyCode::Backspace)), Ask::Nothing);
        assert_eq!(gallery.press(key(KeyCode::Esc)), Ask::Nothing);
        assert!(!gallery.typing);
        assert_eq!(gallery.press(key(KeyCode::Char('j'))), Ask::Nothing);
        let chosen = gallery.entries[gallery.found[gallery.chosen]];
        assert_eq!(gallery.press(key(KeyCode::Char('b'))), Ask::Nothing);
        assert_eq!(gallery.themes[gallery.behind], chosen);
        assert_eq!(gallery.press(key(KeyCode::Enter)), Ask::Watch);
        // Esc clears the search first, and then quits.
        assert_eq!(gallery.press(key(KeyCode::Esc)), Ask::Nothing);
        assert_eq!(gallery.found.len(), gallery.entries.len());
        assert_eq!(gallery.entries[gallery.found[gallery.chosen]], chosen);
        assert_eq!(gallery.press(key(KeyCode::Esc)), Ask::Quit);
    }

    #[test]
    fn tab_searches_the_next_shelf_and_a_theme_stays_behind() {
        let mut gallery = Gallery::new(Shelf::Themes, 0.0);
        let behind = gallery.behind;
        assert_eq!(
            gallery.entries[gallery.found[gallery.chosen]],
            gallery.themes[behind]
        );
        typed(&mut gallery, "/japan");
        let themes = gallery.found.len();
        assert!(themes > 1);
        // Tab goes on to the next shelf while the search is typed, and the
        // search goes with it.
        assert_eq!(gallery.press(key(KeyCode::Tab)), Ask::Nothing);
        assert!(gallery.typing);
        assert_eq!(gallery.shelf, Shelf::Ui);
        let found: Vec<&str> = gallery
            .found
            .iter()
            .map(|&i| gallery.entries[i].name())
            .collect();
        assert!(found.contains(&"japanese") && !found.contains(&"european"));
        assert_eq!(gallery.chosen, 0);
        assert_eq!(gallery.press(key(KeyCode::Esc)), Ask::Nothing);
        // A ui cannot stand behind.
        assert_eq!(gallery.press(key(KeyCode::Char('b'))), Ask::Nothing);
        assert_eq!(gallery.behind, behind);
        assert_eq!(gallery.press(key(KeyCode::Enter)), Ask::Watch);
        assert_eq!(gallery.press(key(KeyCode::Tab)), Ask::Nothing);
        assert_eq!(gallery.shelf, Shelf::Themes);
        assert_eq!(gallery.found.len(), themes);
    }

    #[test]
    fn words_are_counted_in_the_rows_they_take() {
        assert_eq!(rows("", 10), 1);
        assert_eq!(rows("aaaa bbbb", 9), 1);
        assert_eq!(rows("aaaa bbbb", 8), 2);
        assert_eq!(rows("aaaaaaaaaaaa", 5), 3);
    }

    #[test]
    fn another_one_goes_behind_at_random() {
        for shelf in Shelf::ALL {
            let mut gallery = Gallery::new(shelf, 0.0);
            for _ in 0..20 {
                let before = gallery.behind;
                gallery.press(key(KeyCode::Char('r')));
                assert_ne!(gallery.behind, before);
                assert!(gallery.behind < gallery.themes.len());
            }
        }
    }

    #[test]
    fn the_gallery_draws_at_any_size() {
        for (width, height) in [(20, 6), (47, 15), (80, 24), (140, 44)] {
            let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("a terminal");
            let mut gallery = Gallery::new(Shelf::Themes, 100.0);
            gallery.behind = 0;
            gallery.chosen = gallery
                .entries
                .iter()
                .position(|entry| entry.name() == "yozakura")
                .expect("yozakura is in the gallery");
            terminal
                .draw(|frame| gallery.draw(frame))
                .expect("it draws");
            let shown: String = terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect();
            if width >= 80 {
                assert!(shown.contains("yozakura-gallery"));
                assert!(shown.contains("Cherry blossom at night"));
                assert!(shown.contains("#cherry-blossom"));
                assert!(shown.contains("in themes/"));
            }
            if width >= 140 {
                assert!(shown.contains("tab ui/"));
                assert!(shown.contains("notrium --theme yozakura"));
            }
            // The uis, as a ui is shown.
            gallery.press(key(KeyCode::Tab));
            gallery.chosen = gallery
                .found
                .iter()
                .position(|&i| gallery.entries[i].name() == "japanese")
                .expect("japanese is among the uis");
            terminal
                .draw(|frame| gallery.draw(frame))
                .expect("it draws a ui");
            let shown: String = terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect();
            if width >= 80 {
                assert!(shown.contains("in ui/"));
                assert!(shown.contains("#castle"));
            }
            if width >= 140 {
                assert!(shown.contains("Hall, Castle, House"));
                assert!(shown.contains("notrium --ui japanese"));
                assert!(shown.contains("tab themes/") && !shown.contains("b behind"));
            }
            gallery.press(key(KeyCode::Tab));
            typed(&mut gallery, "/zzz");
            terminal
                .draw(|frame| gallery.draw(frame))
                .expect("it draws with nothing found");
        }
    }
}
