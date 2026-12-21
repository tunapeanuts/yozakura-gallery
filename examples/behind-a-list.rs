//! A scene behind a list, as an app's opening screen might have it: the
//! view above, the list standing on the water or the roofs below.
//!
//! Run it with `cargo run --example behind-a-list`; the arrow keys choose a
//! scene, and Enter or q leaves.

use std::{io, time::Instant};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    layout::{Constraint, Rect},
    style::{Color, Style},
    widgets::{Block, BorderType, Clear, List, ListState},
};
use yozakura_terminal::{Panorama, Scene};

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let start = Instant::now();
    let mut chosen = ListState::default().with_selected(Some(0));
    let result = loop {
        let scene = Scene::ALL[chosen.selected().unwrap_or(0)];
        let drawn = terminal.draw(|frame| {
            let area = frame.area();
            // The list takes the middle of the lower part; the horizon a
            // little over a third of the way down leaves the view above it.
            let horizon = area.height * 7 / 20;
            let seconds = start.elapsed().as_secs_f64();
            frame.render_widget(Panorama::new(scene).horizon(horizon).clock(seconds), area);
            let height = (Scene::ALL.len() as u16 + 2).min(area.height);
            let top = (horizon * 17 / 11).min(area.height - height);
            let list = Rect::new(area.x, area.y + top, area.width, height)
                .centered_horizontally(Constraint::Length(48));
            let names = Scene::ALL.iter().map(|scene| scene.title());
            frame.render_widget(Clear, list);
            frame.render_stateful_widget(
                List::new(names)
                    .block(
                        Block::bordered()
                            .border_type(BorderType::Rounded)
                            .title(" Scenes "),
                    )
                    .style(
                        Style::new()
                            .bg(scene.ground())
                            .fg(Color::Rgb(214, 207, 195)),
                    )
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
        // Going down past the last scene stays on it.
        if chosen.selected().is_some_and(|i| i >= Scene::ALL.len()) {
            chosen.select(Some(Scene::ALL.len() - 1));
        }
    };
    ratatui::restore();
    result
}
