//! `yozakura`: the scenes of yozakura-terminal, full screen.

use std::{
    env,
    io::{self, Write as _},
    process::ExitCode,
    time::{Duration, Instant},
};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Widget,
};
use yozakura_terminal::{Panorama, Scene, Sketch};

const HELP: &str = "\
Let Yozakura bloom in your terminal.

Usage: yozakura [SCENE] [OPTIONS]

Scenes:
  mont-saint-michel, edinburgh, venice, dubrovnik, midnight-tokyo,
  mount-fuji and yozakura, which is shown unless another is named

Options:
  --sketch           Show the scene in faint lines, as drawn behind text
  --still            Hold the scene still
  --cycle SECONDS    Move on to the next scene every SECONDS
  --list             List the scenes
  -h, --help         Show this help
  -V, --version      Show the version

Keys:
  Right l n / Left h p    the next or the previous scene
  1 to 7                  a scene by its number
  s                       the scene in colour or in faint lines
  Space                   hold the scene still, or set it moving again
  i                       show or hide the caption
  q Esc Ctrl+C            quit

The scenes need a terminal that shows 24-bit colour.";

/// How long a caption stays after a scene comes up.
const CAPTION: Duration = Duration::from_secs(4);
/// How often the scene is drawn while it moves.
const FRAME: Duration = Duration::from_millis(45);

/// What the command line asks for.
#[derive(Debug)]
struct Options {
    scene: Scene,
    sketch: bool,
    still: bool,
    cycle: Option<Duration>,
}

/// What to do once the command line is read.
#[derive(Debug)]
enum Command {
    Show(Options),
    Print(String),
}

fn main() -> ExitCode {
    match parse(env::args().skip(1)) {
        Ok(Command::Show(options)) => {
            let terminal = ratatui::init();
            let result = Viewer::new(options).run(terminal);
            ratatui::restore();
            match result {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("yozakura: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Ok(Command::Print(text)) => {
            // A closed pipe is not worth an error.
            let _ = writeln!(io::stdout(), "{text}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!(
                "yozakura: {message}\n\nUsage: yozakura [SCENE] [OPTIONS]; see yozakura --help"
            );
            ExitCode::from(2)
        }
    }
}

fn parse(args: impl Iterator<Item = String>) -> Result<Command, String> {
    let mut options = Options {
        scene: Scene::default(),
        sketch: false,
        still: false,
        cycle: None,
    };
    let mut named = false;
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Print(HELP.to_owned())),
            "-V" | "--version" => {
                return Ok(Command::Print(format!(
                    "yozakura {}",
                    env!("CARGO_PKG_VERSION")
                )));
            }
            "--list" => {
                let lines: Vec<String> = Scene::ALL
                    .iter()
                    .map(|scene| format!("{:<18} {}", scene.name(), scene.title()))
                    .collect();
                return Ok(Command::Print(lines.join("\n")));
            }
            "--sketch" => options.sketch = true,
            "--still" => options.still = true,
            "--cycle" => {
                let value = args.next().ok_or("--cycle needs a number of seconds")?;
                let seconds: f64 = value
                    .parse()
                    .ok()
                    .filter(|seconds: &f64| seconds.is_finite() && *seconds >= 1.0)
                    .ok_or_else(|| format!("--cycle needs at least 1 second, not `{value}`"))?;
                options.cycle = Some(Duration::from_secs_f64(seconds));
            }
            flag if flag.starts_with('-') => return Err(format!("unknown option `{flag}`")),
            name if !named => {
                options.scene = name.parse().map_err(|error| format!("{error}"))?;
                named = true;
            }
            extra => return Err(format!("one scene at a time, not `{extra}` as well")),
        }
    }
    Ok(Command::Show(options))
}

/// The local time of day, in seconds since midnight: the scenes' clock
/// starts there, so that the clock on Edinburgh's tower shows the hour it
/// is. After a long pause the clock runs on from where it stopped rather
/// than leaping, so the tower then falls a little behind.
fn seconds_since_midnight() -> f64 {
    let now = time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    f64::from(now.hour()) * 3600.0
        + f64::from(now.minute()) * 60.0
        + f64::from(now.second())
        + f64::from(now.nanosecond()) / 1e9
}

/// The scene on the screen, and how it is shown.
struct Viewer {
    scene: Scene,
    sketch: bool,
    moving: bool,
    /// The scene's clock, in seconds; it stands still while the scene does.
    clock: f64,
    cycle: Option<Duration>,
    /// When the scene came up, for the next one in a cycle.
    since: Instant,
    /// Until when the caption shows, or whether it stays.
    caption: Caption,
}

#[derive(Clone, Copy, PartialEq)]
enum Caption {
    Until(Instant),
    Always,
    Never,
}

impl Viewer {
    fn new(options: Options) -> Self {
        let now = Instant::now();
        Self {
            scene: options.scene,
            sketch: options.sketch,
            moving: !options.still,
            clock: seconds_since_midnight(),
            cycle: options.cycle,
            since: now,
            caption: Caption::Until(now + CAPTION),
        }
    }

    fn run(mut self, mut terminal: DefaultTerminal) -> io::Result<()> {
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
                self.show(self.scene.next(), now);
            }
            terminal.draw(|frame| self.draw(frame))?;
            if event::poll(self.wait(now))?
                && let Event::Key(key) = event::read()?
                && key.kind != KeyEventKind::Release
                && !self.press(key, Instant::now())
            {
                return Ok(());
            }
        }
    }

    /// How long to wait for a key before drawing again.
    fn wait(&self, now: Instant) -> Duration {
        if self.moving {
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

    /// Acts on a key; false when it asks to quit.
    fn press(&mut self, key: KeyEvent, now: Instant) -> bool {
        match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return false,
            KeyCode::Char('q') | KeyCode::Esc => return false,
            KeyCode::Right | KeyCode::Char('l' | 'n') => self.show(self.scene.next(), now),
            KeyCode::Left | KeyCode::Char('h' | 'p') => self.show(self.scene.previous(), now),
            KeyCode::Char(digit @ '1'..='9') => {
                let index = digit as usize - '1' as usize;
                if let Some(&scene) = Scene::ALL.get(index) {
                    self.show(scene, now);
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
        true
    }

    fn show(&mut self, scene: Scene, now: Instant) {
        self.scene = scene;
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
        if self.sketch {
            buf.set_style(area, Style::new().bg(self.scene.ground()));
            Sketch::new(self.scene).clock(self.clock).render(area, buf);
        } else {
            Panorama::new(self.scene)
                .clock(self.clock)
                .render(area, buf);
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

    /// The scene's number, name and title, and the keys, along the foot.
    fn caption(&self, area: Rect, buf: &mut ratatui::buffer::Buffer) {
        let ground = self.scene.ground();
        let number = Scene::ALL
            .iter()
            .position(|&scene| scene == self.scene)
            .unwrap_or(0)
            + 1;
        let quiet = Style::new().fg(Color::Rgb(150, 146, 140));
        let mut spans = vec![
            Span::styled(format!(" {number}/{} ", Scene::ALL.len()), quiet),
            Span::styled(
                self.scene.name(),
                Style::new()
                    .fg(Color::Rgb(236, 228, 214))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("  {}", self.scene.title()),
                Style::new().fg(Color::Rgb(206, 198, 186)),
            ),
        ];
        let keys = "   ←/→ scene  s lines  space hold  i caption  q quit";
        let used: usize = spans.iter().map(Span::width).sum();
        if used + keys.chars().count() <= usize::from(area.width) {
            spans.push(Span::styled(keys, quiet));
        }
        // A plain bar, not the halves of the scene's pixels.
        for position in area.positions() {
            buf[position].reset();
        }
        buf.set_style(area, Style::new().bg(ground));
        Line::from(spans).render(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Result<Command, String> {
        parse(line.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn the_command_line_names_a_scene_and_how_to_show_it() {
        let Ok(Command::Show(options)) = read("edinburgh --still --cycle 30") else {
            panic!("not shown");
        };
        assert_eq!(options.scene, Scene::Edinburgh);
        assert!(options.still && !options.sketch);
        assert_eq!(options.cycle, Some(Duration::from_secs(30)));
        let Ok(Command::Show(options)) = read("--sketch") else {
            panic!("not shown");
        };
        assert_eq!(options.scene, Scene::Yozakura);
        assert!(options.sketch);
        assert!(matches!(
            read("--list"),
            Ok(Command::Print(list)) if list.lines().count() == Scene::ALL.len()
        ));
        assert!(read("atlantis").unwrap_err().contains("unknown scene"));
        assert!(read("venice dubrovnik").is_err());
        assert!(read("--cycle 0.5").is_err());
        assert!(read("--fast").is_err());
    }

    #[test]
    fn the_help_names_every_scene_and_its_number_key() {
        let (_, rest) = HELP
            .split_once("Scenes:")
            .expect("the help lists the scenes");
        let (scenes, _) = rest.split_once("Options:").expect("the options follow");
        for scene in Scene::ALL {
            assert!(scenes.contains(scene.name()), "the help leaves out {scene}");
        }
        let keys = format!("1 to {}", Scene::ALL.len().min(9));
        assert!(
            HELP.contains(&keys),
            "the help should give the keys as {keys}"
        );
    }

    #[test]
    fn keys_move_between_scenes_and_quit() {
        let now = Instant::now();
        let mut viewer = Viewer::new(Options {
            scene: Scene::Yozakura,
            sketch: false,
            still: false,
            cycle: None,
        });
        let key = |code| KeyEvent::new(code, KeyModifiers::NONE);
        assert!(viewer.press(key(KeyCode::Right), now));
        assert_eq!(viewer.scene, Scene::MontSaintMichel);
        assert!(viewer.press(key(KeyCode::Char('h')), now));
        assert_eq!(viewer.scene, Scene::Yozakura);
        assert!(viewer.press(key(KeyCode::Char('2')), now));
        assert_eq!(viewer.scene, Scene::Edinburgh);
        assert!(viewer.press(key(KeyCode::Char('9')), now));
        assert_eq!(viewer.scene, Scene::Edinburgh);
        assert!(viewer.press(key(KeyCode::Char(' ')), now));
        assert!(!viewer.moving);
        assert!(!viewer.press(key(KeyCode::Char('q')), now));
        assert!(!viewer.press(
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
            now
        ));
    }
}
