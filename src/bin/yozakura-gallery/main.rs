//! `yozakura-gallery`: search the themes, and watch them full screen.

mod browse;
mod catalog;
mod icon;
mod new;
mod picture;
mod preview;
mod site;
mod view;

/// The check that each theme and ui file draws with the gallery's tools
/// alone, as `build.rs` runs it, for the tests of what `--new` writes.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../build/rules.rs"]
mod rules;

use std::{
    env, fs,
    io::{self, Write as _},
    path::{Path, PathBuf},
    process::ExitCode,
    time::Duration,
};

use catalog::{Entry, Shelf};
use view::{Leave, Look, Viewer};

/// How often the screen is drawn while something moves on it.
const FRAME: Duration = Duration::from_millis(45);

/// What the command line asks for.
#[derive(Debug, PartialEq)]
enum Command {
    /// The gallery, open at a shelf.
    Browse(Shelf),
    /// One of them full screen.
    Show(Entry, Look),
    Print(String),
    /// A picture of one, written to a file.
    Picture(Entry, Shot),
    /// The gallery's web page, written to a folder, with the likes a file
    /// lists.
    Site(PathBuf, Option<PathBuf>),
    /// A theme to start from, with this name.
    New(String),
}

/// How a picture is taken.
#[derive(Debug, PartialEq)]
struct Shot {
    file: PathBuf,
    /// Its size in cells, across and down.
    size: (u16, u16),
    /// How many pixels across each of its pixels takes.
    scale: usize,
    /// In faint lines, as drawn behind text.
    sketch: bool,
}

/// Writes what `command` asks for to a file or a folder, and says what.
fn write(command: Command) -> Result<String, String> {
    match command {
        Command::Picture(entry, shot) => {
            let picture = picture::Picture::of(entry, shot.size.0, shot.size.1, shot.sketch)
                .scaled(shot.scale);
            fs::write(&shot.file, picture.png())
                .map_err(|error| format!("cannot write {}: {error}", shot.file.display()))?;
            Ok(format!(
                "{} is {entry:?}, {} by {} pixels",
                shot.file.display(),
                picture.width(),
                picture.height()
            ))
        }
        Command::Site(dir, likes) => {
            let likes = match likes {
                Some(file) => {
                    let text = fs::read_to_string(&file)
                        .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
                    site::likes(&text).map_err(|error| format!("{}: {error}", file.display()))?
                }
                None => Vec::new(),
            };
            let pictures = site::write(&dir, &likes)
                .map_err(|error| format!("cannot write in {}: {error}", dir.display()))?;
            Ok(format!(
                "{} is the gallery's page, with {pictures} pictures beside it",
                dir.join("index.html").display()
            ))
        }
        Command::New(name) => {
            let path = new::write(&name, Path::new("themes"))?;
            Ok(format!(
                "{} is a lake at dawn to start from: cargo run -- {name} shows it, and docs/making-themes.md says how to draw your own",
                path.display()
            ))
        }
        Command::Browse(_) | Command::Show(..) | Command::Print(_) => Ok(String::new()),
    }
}

fn main() -> ExitCode {
    match parse(env::args().skip(1)) {
        Ok(Command::Print(text)) => {
            // A closed pipe is not worth an error.
            let _ = writeln!(io::stdout(), "{text}");
            ExitCode::SUCCESS
        }
        Ok(command @ (Command::Picture(..) | Command::Site(..) | Command::New(_))) => {
            match write(command) {
                Ok(said) => {
                    let _ = writeln!(io::stdout(), "{said}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("yozakura-gallery: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Ok(command) => {
            let mut terminal = ratatui::init();
            let clock = seconds_since_midnight();
            let result = match command {
                Command::Show(entry, look) => {
                    let all = Entry::on(entry.shelf());
                    let index = all.iter().position(|&e| e == entry).unwrap_or(0);
                    Viewer::new(all, index, look, clock, false)
                        .run(&mut terminal)
                        .map(|_: Leave| ())
                }
                Command::Browse(shelf) => browse::Gallery::new(shelf, clock).run(&mut terminal),
                Command::Print(_) | Command::Picture(..) | Command::Site(..) | Command::New(_) => {
                    Ok(())
                }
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
    let mut shelf = Shelf::default();
    let mut name = None;
    let (mut site, mut likes) = (None, None);
    let mut look = Look {
        sketch: false,
        still: false,
        cycle: None,
    };
    let plain = look;
    // What to list, if a list is asked for: everything, or what matches.
    let mut listing = None;
    // Where to write a picture, and how.
    let mut picture = None;
    let mut size = (160, 45);
    let mut scale = 1;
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
            "--in" => {
                let folders: Vec<&str> = Shelf::ALL.iter().map(|shelf| shelf.folder()).collect();
                let needs = || format!("--in needs {}", folders.join(" or "));
                let folder = args.next().ok_or_else(needs)?;
                shelf = Shelf::named(&folder).ok_or_else(needs)?;
            }
            "--list" => listing = Some(String::new()),
            "--search" => {
                // The words run on to the next option, or to the end.
                let mut words = Vec::new();
                while let Some(word) = args.next_if(|word| !word.starts_with("--")) {
                    words.push(word);
                }
                if words.is_empty() {
                    return Err("--search needs words to look for".to_owned());
                }
                listing = Some(words.join(" "));
            }
            "--png" => {
                let file = args.next().ok_or("--png needs a file to write")?;
                picture = Some(PathBuf::from(file));
            }
            "--size" => {
                let value = args.next().ok_or("--size needs a size, like 160x45")?;
                size = value
                    .split_once('x')
                    .and_then(|(across, down)| Some((across.parse().ok()?, down.parse().ok()?)))
                    .filter(|&(across, down): &(u16, u16)| {
                        (1..=1000).contains(&across) && (1..=1000).contains(&down)
                    })
                    .ok_or_else(|| {
                        format!("--size needs cells across and down, like 160x45, not `{value}`")
                    })?;
            }
            "--scale" => {
                let value = args.next().ok_or("--scale needs a number")?;
                scale = value
                    .parse()
                    .ok()
                    .filter(|scale| (1..=20).contains(scale))
                    .ok_or_else(|| format!("--scale needs 1 to 20, not `{value}`"))?;
            }
            "--site" => {
                let dir = args.next().ok_or("--site needs a folder to write in")?;
                site = Some(PathBuf::from(dir));
            }
            "--likes" => {
                let file = args.next().ok_or("--likes needs a file to read")?;
                likes = Some(PathBuf::from(file));
            }
            "--new" => {
                let name = args.next().ok_or("--new needs the new theme's name")?;
                return Ok(Command::New(name));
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
            word if name.is_none() => name = Some(word.to_owned()),
            extra => return Err(format!("one at a time, not `{extra}` as well")),
        }
    }
    if let Some(dir) = site {
        return Ok(Command::Site(dir, likes));
    }
    if likes.is_some() {
        return Err("--likes goes with --site".to_owned());
    }
    if let Some(query) = listing {
        return Ok(Command::Print(list(shelf, &query)));
    }
    let entry = match name {
        Some(name) => Entry::find(shelf, &name).ok_or_else(|| {
            match Shelf::ALL
                .into_iter()
                .find(|&other| Entry::find(other, &name).is_some())
            {
                Some(other) => format!(
                    "`{name}` is in {}/; add --in {}",
                    other.folder(),
                    other.folder()
                ),
                None => format!("nothing is named `{name}`; see yozakura-gallery --list"),
            }
        })?,
        None if look == plain && picture.is_none() => return Ok(Command::Browse(shelf)),
        // The cover of the themes, or the first on another shelf.
        None => Entry::find(shelf, "yozakura")
            .or_else(|| Entry::on(shelf).first().copied())
            .ok_or_else(|| "name one; see yozakura-gallery --list".to_owned())?,
    };
    if let Some(file) = picture {
        let shot = Shot {
            file,
            size,
            scale,
            sketch: look.sketch,
        };
        return Ok(Command::Picture(entry, shot));
    }
    Ok(Command::Show(entry, look))
}

/// The help, naming every theme and every folder.
fn help() -> String {
    let all = Entry::on(Shelf::Themes);
    let folders: Vec<&str> = Shelf::ALL.iter().map(|shelf| shelf.folder()).collect();
    let names: Vec<&str> = all.iter().map(|entry| entry.name()).collect();
    format!(
        "\
A gallery of themes that move in the terminal, each a scene in one Rust
file.

Usage: yozakura-gallery [NAME] [OPTIONS]

With no name the gallery opens, to search the themes and watch any of them
full screen. With a name, or with --sketch, --still or --cycle,
that one is shown full screen, yozakura unless another is named; with
--png, a picture of it is written to a file instead.

Themes:
{themes}

Options:
  --in FOLDER        Look in another folder of the gallery: {folders}
  --sketch           Show it in faint lines, as drawn behind text
  --still            Hold it still
  --cycle SECONDS    Move on to the next every SECONDS
  --list             List what is in the folder, with the tags
  --search WORDS     List those that match all the WORDS
  --png FILE         Write a picture of it to FILE, as a PNG
  --size WxH         The picture's size in cells (160x45)
  --scale N          Each of the picture's pixels N across (1)
  --site DIR         Write the gallery's web page and its pictures to DIR
  --likes FILE       With --site, the likes .github/likes.sh lists
  --new NAME         Start a theme in themes/NAME.rs from a lake at dawn
  -h, --help         Show this help
  -V, --version      Show the version

Keys in the gallery:
  Up Down k j             choose
  /                       search by name, by what it shows, or by #tag
  Enter                   watch it full screen
  b                       put it behind the gallery
  r                       put another behind, at random
  Tab                     the next folder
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
        folders = folders.join(", "),
    )
}

/// What on `shelf` matches `query`, one to a line: the name, what it shows
/// and the tags.
fn list(shelf: Shelf, query: &str) -> String {
    let lines: Vec<String> = Entry::on(shelf)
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
        assert_eq!(read(""), Ok(Command::Browse(Shelf::Themes)));
        assert_eq!(read("--in ui/"), Ok(Command::Browse(Shelf::Ui)));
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
            Ok(Command::Print(list)) if list.lines().count() == Entry::on(Shelf::Themes).len()
        ));
        // A search lists those that answer all its words, however many
        // the gallery holds.
        let themes = Entry::on(Shelf::Themes);
        let japan_night = themes
            .iter()
            .filter(|entry| entry.matches("japan night"))
            .count();
        assert!(japan_night > 0 && japan_night < themes.len());
        assert!(matches!(
            read("--search japan night"),
            Ok(Command::Print(list)) if list.lines().count() == japan_night
                && list.lines().any(|line| line.starts_with("yozakura "))
                && !list.contains("venice")
        ));
        assert!(read("atlantis").unwrap_err().contains("nothing is named"));
        assert!(read("--in").unwrap_err().contains("themes or ui"));
        assert!(read("--in scenes").is_err());
    }

    #[test]
    fn a_picture_the_page_or_a_new_theme_is_asked_for() {
        let Ok(Command::Picture(entry, shot)) =
            read("venice --png venice.png --size 80x24 --scale 4")
        else {
            panic!("no picture");
        };
        assert_eq!(entry.name(), "venice");
        let venice = Shot {
            file: PathBuf::from("venice.png"),
            size: (80, 24),
            scale: 4,
            sketch: false,
        };
        assert_eq!(shot, venice);
        let Ok(Command::Picture(entry, shot)) = read("--png cover.png --sketch") else {
            panic!("no picture");
        };
        assert_eq!(entry.name(), "yozakura");
        assert!(shot.sketch && shot.size == (160, 45) && shot.scale == 1);
        assert_eq!(
            read("--site _site"),
            Ok(Command::Site(PathBuf::from("_site"), None))
        );
        assert_eq!(
            read("--site _site --likes likes.tsv"),
            Ok(Command::Site(
                PathBuf::from("_site"),
                Some(PathBuf::from("likes.tsv"))
            ))
        );
        assert_eq!(
            read("--new lake-at-dawn"),
            Ok(Command::New("lake-at-dawn".to_owned()))
        );
        for wrong in [
            "--png",
            "--size 160",
            "--size 0x45",
            "--scale 0",
            "--scale 50",
            "--site",
            "--likes likes.tsv",
            "--site _site --likes",
            "--new",
        ] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn another_folder_is_looked_in_when_asked() {
        for shelf in Shelf::ALL {
            let all = Entry::on(shelf);
            let folder = shelf.folder();
            assert!(matches!(
                read(&format!("--list --in {folder}")),
                Ok(Command::Print(list)) if list.lines().count() == all.len()
            ));
            let Ok(Command::Show(entry, _)) = read(&format!("--still --in {folder}")) else {
                panic!("nothing shown from {folder}");
            };
            assert_eq!(entry.shelf(), shelf);
        }
        let Ok(Command::Show(entry, _)) = read("japanese --in ui") else {
            panic!("not shown");
        };
        assert_eq!(entry.ui().map(|ui| ui.name), Some("japanese"));
        // Japan is among the themes' tags as well as a ui's name.
        let japanese = Entry::on(Shelf::Ui)
            .into_iter()
            .filter(|entry| entry.matches("japan"))
            .count();
        assert!(matches!(
            read("--in ui --search japan"),
            Ok(Command::Print(list)) if list.lines().count() == japanese
                && list.starts_with("japanese")
                && !list.contains("yozakura")
        ));
        assert!(matches!(
            read("--search #stone --in ui"),
            Ok(Command::Print(list)) if list.starts_with("european")
        ));
        assert_eq!(
            read("european"),
            Err("`european` is in ui/; add --in ui".to_owned())
        );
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
        for entry in Entry::on(Shelf::Themes) {
            assert!(
                named.contains(entry.name()),
                "the help leaves out {entry:?}"
            );
        }
        assert!(named.lines().all(|line| line.len() <= 72));
        assert!(help.lines().all(|line| line.len() <= 80));
        for shelf in Shelf::ALL {
            assert!(help.contains(shelf.folder()));
        }
        let keys = format!("1 to {}", Entry::on(Shelf::Themes).len().min(9));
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
