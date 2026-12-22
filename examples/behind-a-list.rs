//! A theme behind a list, as an app's opening screen might have it: the
//! view above, the list standing on the water or the roofs below.
//!
//! Each theme is one file in `themes/`, taken in here as a module of its
//! own, and its `panorama` gives the view as a widget.
//!
//! Run it with `cargo run --example behind-a-list`; the arrow keys choose a
//! theme, and Enter or q leaves.

use std::{io, time::Instant};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    layout::{Constraint, Rect},
    style::{Color, Style},
    widgets::{Block, BorderType, Clear, List, ListState},
};
use yozakura_gallery::Pixels;

#[allow(dead_code)]
#[path = "../themes/midnight-tokyo.rs"]
mod midnight_tokyo;
#[allow(dead_code)]
#[path = "../themes/mount-fuji.rs"]
mod mount_fuji;
#[allow(dead_code)]
#[path = "../themes/venice.rs"]
mod venice;
#[allow(dead_code)]
#[path = "../themes/yozakura.rs"]
mod yozakura;

/// A theme to choose in the list.
struct Theme {
    title: &'static str,
    /// The view, as wide as the screen and two pixels to a row.
    panorama: fn(u16, u16, u16, f64) -> Pixels,
    /// The dark ground of its colours, for the list to stand on.
    ground: Color,
}

const THEMES: [Theme; 4] = [
    Theme {
        title: "Mount Fuji in spring",
        panorama: mount_fuji::panorama,
        ground: mount_fuji::PALETTE[1],
    },
    Theme {
        title: "Venice under thin cloud",
        panorama: venice::panorama,
        ground: venice::PALETTE[1],
    },
    Theme {
        title: "Tokyo at midnight",
        panorama: midnight_tokyo::panorama,
        ground: midnight_tokyo::PALETTE[1],
    },
    Theme {
        title: "Cherry blossom at night",
        panorama: yozakura::panorama,
        ground: yozakura::PALETTE[1],
    },
];

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let start = Instant::now();
    let mut chosen = ListState::default().with_selected(Some(0));
    let result = loop {
        let theme = &THEMES[chosen.selected().unwrap_or(0)];
        let drawn = terminal.draw(|frame| {
            let area = frame.area();
            // The list takes the middle of the lower part; the horizon a
            // little over a third of the way down leaves the view above it.
            let horizon = area.height * 7 / 20;
            let seconds = start.elapsed().as_secs_f64();
            frame.render_widget(
                (theme.panorama)(area.width, area.height * 2, horizon * 2, seconds),
                area,
            );
            let height = (THEMES.len() as u16 + 2).min(area.height);
            let top = (horizon * 17 / 11).min(area.height - height);
            let list = Rect::new(area.x, area.y + top, area.width, height)
                .centered_horizontally(Constraint::Length(48));
            let names = THEMES.iter().map(|theme| theme.title);
            frame.render_widget(Clear, list);
            frame.render_stateful_widget(
                List::new(names)
                    .block(
                        Block::bordered()
                            .border_type(BorderType::Rounded)
                            .title(" Themes "),
                    )
                    .style(Style::new().bg(theme.ground).fg(Color::Rgb(214, 207, 195)))
                    .highlight_style(Style::new().fg(Color::Rgb(250, 200, 120)))
                    .highlight_symbol("› "),
                list,
                &mut chosen,
            );
        });
        if let Err(error) = drawn {
            break Err(error);
        }
        match event::poll(std::time::Duration::from_millis(45)) {
            Ok(true) => match event::read() {
                Ok(Event::Key(key)) if key.kind == KeyEventKind::Press => match key.code {
                    KeyCode::Down | KeyCode::Char('j') => chosen.select_next(),
                    KeyCode::Up | KeyCode::Char('k') => chosen.select_previous(),
                    KeyCode::Enter | KeyCode::Char('q') | KeyCode::Esc => break Ok(()),
                    _ => {}
                },
                Ok(_) => {}
                Err(error) => break Err(error),
            },
            Ok(false) => {}
            Err(error) => break Err(error),
        }
        // Going down past the last theme stays on it.
        if chosen.selected().is_some_and(|i| i >= THEMES.len()) {
            chosen.select(Some(THEMES.len() - 1));
        }
    };
    ratatui::restore();
    result
}
