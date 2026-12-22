//! One theme full screen, or anything else on a shelf, and the keys to
//! move between them.

use std::{
    io,
    time::{Duration, Instant},
};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Widget,
};

use crate::{FRAME, catalog::Entry};

/// How long a caption stays after a theme comes up.
const CAPTION: Duration = Duration::from_secs(4);

/// How it is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Look {
    /// In faint lines rather than in colour.
    pub(crate) sketch: bool,
    pub(crate) still: bool,
    /// How long each one stays before the next comes up, if they move on.
    pub(crate) cycle: Option<Duration>,
}

/// Why the viewer stopped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Leave {
    /// Back to the gallery, at the one last shown.
    Back(usize),
    Quit,
}

/// The one on the screen, and how it is shown.
pub(crate) struct Viewer {
    entries: Vec<Entry>,
    /// Which of them is shown.
    index: usize,
    sketch: bool,
    moving: bool,
    /// The clock, in seconds; it stands still while the scene does.
    pub(crate) clock: f64,
    cycle: Option<Duration>,
    /// When the theme came up, for the next one in a cycle.
    since: Instant,
    /// Until when the caption shows, or whether it stays.
    caption: Caption,
    /// Whether q and Esc go back to the gallery rather than quit.
    from_gallery: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Caption {
    Until(Instant),
    Always,
    Never,
}

impl Viewer {
    pub(crate) fn new(
        entries: Vec<Entry>,
        index: usize,
        look: Look,
        clock: f64,
        from_gallery: bool,
    ) -> Self {
        let now = Instant::now();
        Self {
            index: index.min(entries.len().saturating_sub(1)),
            entries,
            sketch: look.sketch,
            moving: !look.still,
            clock,
            cycle: look.cycle,
            since: now,
            caption: Caption::Until(now + CAPTION),
            from_gallery,
        }
    }

    pub(crate) fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<Leave> {
        let mut last = Instant::now();
        loop {
            let now = Instant::now();
            if self.moving {
                // A long pause, as when the terminal is hidden, does not
                // send the clouds leaping on.
                self.clock += (now - last).as_secs_f64().min(0.1);
            }
            last = now;
            if self.cycle.is_some_and(|cycle| now - self.since >= cycle) {
                self.show((self.index + 1) % self.entries.len(), now);
            }
            terminal.draw(|frame| self.draw(frame))?;
            if event::poll(self.wait(now))?
                && let Event::Key(key) = event::read()?
                && key.kind != KeyEventKind::Release
                && let Some(leave) = self.press(key, Instant::now())
            {
                return Ok(leave);
            }
        }
    }

    /// How long to wait for a key before drawing again.
    fn wait(&self, now: Instant) -> Duration {
        if self.moving && self.entries[self.index].moves() {
            return FRAME;
        }
        let mut wait = Duration::from_secs(1);
        if let Caption::Until(until) = self.caption
            && until > now
        {
            wait = wait.min(until - now);
        }
        if let Some(cycle) = self.cycle {
            wait = wait.min((self.since + cycle).saturating_duration_since(now));
        }
        wait
    }

    /// Acts on a key; gives why to stop, if it asks to.
    fn press(&mut self, key: KeyEvent, now: Instant) -> Option<Leave> {
        let count = self.entries.len();
        match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                return Some(Leave::Quit);
            }
            KeyCode::Char('q') | KeyCode::Esc => {
                return Some(match self.from_gallery {
                    true => Leave::Back(self.index),
                    false => Leave::Quit,
                });
            }
            KeyCode::Right | KeyCode::Char('l' | 'n') => self.show((self.index + 1) % count, now),
            KeyCode::Left | KeyCode::Char('h' | 'p') => {
                self.show((self.index + count - 1) % count, now);
            }
            KeyCode::Char(digit @ '1'..='9') => {
                let index = digit as usize - '1' as usize;
                if index < count {
                    self.show(index, now);
                }
            }
            KeyCode::Char('s') => {
                self.sketch = !self.sketch;
                self.announce(now);
            }
            KeyCode::Char(' ') => self.moving = !self.moving,
            KeyCode::Char('i') => {
                self.caption = match self.caption {
                    Caption::Always => Caption::Never,
                    _ => Caption::Always,
                }
            }
            _ => {}
        }
        None
    }

    fn show(&mut self, index: usize, now: Instant) {
        self.index = index;
        self.since = now;
        self.announce(now);
    }

    /// Shows the caption for a while, unless it is shown or hidden for good.
    fn announce(&mut self, now: Instant) {
        if let Caption::Until(_) = self.caption {
            self.caption = Caption::Until(now + CAPTION);
        }
    }

    fn draw(&self, frame: &mut Frame) {
        let area = frame.area();
        let buf = frame.buffer_mut();
        let entry = self.entries[self.index];
        if self.sketch {
            entry.lines(area, buf, self.clock);
        } else {
            entry.panorama(area, buf, None, self.clock);
        }
        let shown = match self.caption {
            Caption::Always => true,
            Caption::Never => false,
            Caption::Until(until) => Instant::now() < until,
        };
        if shown && area.height >= 2 {
            self.caption(Rect::new(area.x, area.bottom() - 1, area.width, 1), buf);
        }
    }

    /// Its number, name and title, and the keys, along the foot.
    fn caption(&self, area: Rect, buf: &mut Buffer) {
        let entry = self.entries[self.index];
        let quiet = Style::new().fg(Color::Rgb(150, 146, 140));
        let mut spans = vec![
            Span::styled(
                format!(" {}/{} ", self.index + 1, self.entries.len()),
                quiet,
            ),
            Span::styled(
                entry.name(),
                Style::new()
                    .fg(Color::Rgb(236, 228, 214))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("  {}", entry.title()),
                Style::new().fg(Color::Rgb(206, 198, 186)),
            ),
        ];
        let moves = match entry.moves() {
            true => "  s lines  space hold",
            false => "",
        };
        let leave = match self.from_gallery {
            true => "q back",
            false => "q quit",
        };
        let keys = format!("   ←/→ next{moves}  i caption  {leave}");
        let used: usize = spans.iter().map(Span::width).sum();
        if used + keys.chars().count() <= usize::from(area.width) {
            spans.push(Span::styled(keys, quiet));
        }
        // A plain bar, not the halves of the scene's pixels.
        for position in area.positions() {
            buf[position].reset();
        }
        buf.set_style(area, Style::new().bg(entry.ground()));
        Line::from(spans).render(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Shelf;

    #[test]
    fn keys_move_between_them_and_leave() {
        let now = Instant::now();
        let look = Look {
            sketch: false,
            still: false,
            cycle: None,
        };
        let all = Entry::on(Shelf::Themes);
        let last = all.len() - 1;
        let mut viewer = Viewer::new(all, last, look, 0.0, false);
        let key = |code| KeyEvent::new(code, KeyModifiers::NONE);
        assert_eq!(viewer.press(key(KeyCode::Right), now), None);
        assert_eq!(viewer.index, 0);
        assert_eq!(viewer.entries[0].name(), "dubrovnik");
        assert_eq!(viewer.press(key(KeyCode::Char('h')), now), None);
        assert_eq!(viewer.index, last);
        assert_eq!(viewer.press(key(KeyCode::Char('2')), now), None);
        assert_eq!(viewer.entries[viewer.index].name(), "edinburgh");
        viewer.entries.truncate(3);
        assert_eq!(viewer.press(key(KeyCode::Char('9')), now), None);
        assert_eq!(viewer.index, 1);
        assert_eq!(viewer.press(key(KeyCode::Char(' ')), now), None);
        assert!(!viewer.moving);
        assert_eq!(
            viewer.press(key(KeyCode::Char('q')), now),
            Some(Leave::Quit)
        );
        viewer.from_gallery = true;
        assert_eq!(viewer.press(key(KeyCode::Esc), now), Some(Leave::Back(1)));
        assert_eq!(
            viewer.press(
                KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
                now
            ),
            Some(Leave::Quit)
        );
    }
}
