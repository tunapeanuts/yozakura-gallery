//! `yozakura-gallery`: search the themes, and watch them full screen.

mod browse;
mod catalog;
mod view;

use std::{
    env,
    io::{self, Write as _},
    process::ExitCode,
    time::Duration,
};

use catalog::Entry;
use view::{Leave, Look, Viewer};

/// How often the screen is drawn while something moves on it.
const FRAME: Duration = Duration::from_millis(45);

/// What the command line asks for.
#[derive(Debug, PartialEq)]
enum Command {
    /// The gallery.
    Browse,
    /// One of them full screen.
    Show(Entry, Look),
    Print(String),
}

fn main() -> ExitCode {
    match parse(env::args().skip(1)) {
        Ok(Command::Print(text)) => {
            // A closed pipe is not worth an error.
            let _ = writeln!(io::stdout(), "{text}");
            ExitCode::SUCCESS
        }
        Ok(command) => {
            let mut terminal = ratatui::init();
            let clock = seconds_since_midnight();
            let result = match command {
                Command::Show(entry, look) => {
                    let all = Entry::all();
                    let index = all.iter().position(|&e| e == entry).unwrap_or(0);
                    Viewer::new(all, index, look, clock, false)
                        .run(&mut terminal)
                        .map(|_: Leave| ())
                }
                _ => browse::Gallery::new(clock).run(&mut terminal),
            };
            ratatui::restore();
            match result {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("yozakura-gallery: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Err(message) => {
            eprintln!(
                "yozakura-gallery: {message}\n\nUsage: yozakura-gallery [NAME] [OPTIONS]; see yozakura-gallery --help"
            );
            ExitCode::from(2)
        }
    }
}

fn parse(args: impl Iterator<Item = String>) -> Result<Command, String> {
    let mut entry = None;
    let mut look = Look {
        sketch: false,
        still: false,
        cycle: None,
    };
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Print(help())),
            "-V" | "--version" => {
                return Ok(Command::Print(format!(
                    "yozakura-gallery {}",
                    env!("CARGO_PKG_VERSION")
                )));
            }
            "--list" => return Ok(Command::Print(list(""))),
            "--search" => {
                let words: Vec<String> = args.collect();
                if words.is_empty() {
                    return Err("--search needs words to look for".to_owned());
                }
                return Ok(Command::Print(list(&words.join(" "))));
            }
            "--sketch" => look.sketch = true,
            "--still" => look.still = true,
            "--cycle" => {
                let value = args.next().ok_or("--cycle needs a number of seconds")?;
                let seconds: f64 = value
                    .parse()
                    .ok()
                    .filter(|seconds: &f64| seconds.is_finite() && *seconds >= 1.0)
                    .ok_or_else(|| format!("--cycle needs at least 1 second, not `{value}`"))?;
                look.cycle = Some(Duration::from_secs_f64(seconds));
            }
            flag if flag.starts_with('-') => return Err(format!("unknown option `{flag}`")),
            name if entry.is_none() => {
                let found = Entry::find(name).ok_or_else(|| {
                    format!("nothing is named `{name}`; see yozakura-gallery --list")
                })?;
                entry = Some(found);
            }
            extra => return Err(format!("one at a time, not `{extra}` as well")),
        }
    }
    let plain = Look {
        sketch: false,
        still: false,
        cycle: None,
    };
    if entry.is_none() && look == plain {
        return Ok(Command::Browse);
    }
    let entry = entry
        .or_else(|| Entry::find("yozakura"))
        .ok_or_else(|| "name one; see yozakura-gallery --list".to_owned())?;
    Ok(Command::Show(entry, look))
}

/// The help, naming every theme.
fn help() -> String {
    let all = Entry::all();
    let names: Vec<&str> = all.iter().map(|entry| entry.name()).collect();
    format!(
        "\
A gallery of themes that move in the terminal, each a scene in one Rust
file.

Usage: yozakura-gallery [NAME] [OPTIONS]

With no name the gallery opens, to search the themes and watch any of them
full screen. With a name, or with --sketch, --still or --cycle,
that one is shown full screen, yozakura unless another is named.

Themes:
{themes}

Options:
  --sketch           Show it in faint lines, as drawn behind text
  --still            Hold it still
  --cycle SECONDS    Move on to the next every SECONDS
  --list             List the themes, with their tags
  --search WORDS     List those that match all the WORDS
  -h, --help         Show this help
  -V, --version      Show the version

Keys in the gallery:
  Up Down k j             choose
  /                       search by name, by what it shows, or by #tag
  Enter                   watch it full screen
  b                       put it behind the gallery
  r                       put another behind, at random
  q Esc Ctrl+C            quit

Keys full screen:
  Right l n / Left h p    the next or the previous
  1 to {keys}                  one by its number
  s                       in colour or in faint lines
  Space                   hold it still, or set it moving again
  i                       show or hide the caption
  q Esc                   back to the gallery, or quit
  Ctrl+C                  quit

They need a terminal that shows 24-bit colour.",
        themes = wrap(&names.join(", "), 72, "  "),
        keys = all.len().min(9),
    )
}

/// The themes that match `query`, one to a line: the name, what it shows
/// and the tags.
fn list(query: &str) -> String {
    let lines: Vec<String> = Entry::all()
        .into_iter()
        .filter(|entry| entry.matches(query))
        .map(|entry| {
            let tags: Vec<String> = entry.tags().iter().map(|tag| format!("#{tag}")).collect();
            format!("{:<18} {}  {}", entry.name(), entry.title(), tags.join(" "))
        })
        .collect();
    lines.join("\n")
}

/// Breaks `text` at spaces into lines no wider than `width`, each after
/// `indent`.
fn wrap(text: &str, width: usize, indent: &str) -> String {
    let mut lines = vec![String::from(indent)];
    for word in text.split(' ') {
        let line = lines.last_mut().expect("there is a line");
        if line.len() > indent.len() && line.len() + 1 + word.len() > width {
            lines.push(format!("{indent}{word}"));
        } else {
            if line.len() > indent.len() {
                line.push(' ');
            }
            line.push_str(word);
        }
    }
    lines.join("\n")
}

/// The local time of day, in seconds since midnight: the themes' clock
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

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Result<Command, String> {
        parse(line.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn the_command_line_opens_the_gallery_or_shows_one() {
        assert_eq!(read(""), Ok(Command::Browse));
        let Ok(Command::Show(entry, look)) = read("edinburgh --still --cycle 30") else {
            panic!("not shown");
        };
        assert_eq!(entry.name(), "edinburgh");
        assert!(look.still && !look.sketch);
        assert_eq!(look.cycle, Some(Duration::from_secs(30)));
        let Ok(Command::Show(entry, look)) = read("--sketch") else {
            panic!("not shown");
        };
        assert_eq!(entry.name(), "yozakura");
        assert!(look.sketch);
        assert!(
            matches!(read("moon"), Ok(Command::Show(entry, _)) if entry.name() == "moonlit-bay")
        );
        assert!(matches!(
            read("--list"),
            Ok(Command::Print(list)) if list.lines().count() == Entry::all().len()
        ));
        assert!(matches!(
            read("--search japan night"),
            Ok(Command::Print(list)) if list.lines().count() == 2
        ));
        assert!(read("atlantis").unwrap_err().contains("nothing is named"));
        assert!(read("venice dubrovnik").is_err());
        assert!(read("--search").is_err());
        assert!(read("--cycle 0.5").is_err());
        assert!(read("--fast").is_err());
    }

    #[test]
    fn the_help_names_every_theme_and_the_number_keys() {
        let help = help();
        let (_, rest) = help.split_once("Themes:").expect("the help lists them");
        let (named, _) = rest.split_once("Options:").expect("the options follow");
        for entry in Entry::all() {
            assert!(
                named.contains(entry.name()),
                "the help leaves out {entry:?}"
            );
        }
        assert!(named.lines().all(|line| line.len() <= 72));
        let keys = format!("1 to {}", Entry::all().len().min(9));
        assert!(
            help.contains(&keys),
            "the help should give the keys as {keys}"
        );
    }

    #[test]
    fn long_lists_are_broken_at_spaces() {
        assert_eq!(wrap("aa bb cc", 7, "  "), "  aa bb\n  cc");
        assert_eq!(wrap("", 7, "  "), "  ");
    }
}
