//! The gallery as a web page: `yozakura-gallery --site DIR` writes
//! `DIR/index.html`, with its icon, its sitemap and a picture of each theme and
//! ui beside it, so that the page shows whatever is in `themes/` and `ui/`. The Pages workflow
//! writes it again and publishes it whenever main changes.
//!
//! The font the page is set in, Fira Code, is not written here: it is in
//! `site/fonts/` in the repository, and the workflow puts that folder beside
//! the page. A page without it is set in the reader's own monospace fonts.

use std::{fmt::Write as _, fs, io, path::Path, process::Command};

use ratatui::style::Color;

use crate::{
    catalog::{Entry, Shelf, braille},
    icon,
    picture::Picture,
};

/// The size each is drawn at, in cells, as a wide terminal shows it.
const CELLS: (u16, u16) = (160, 45);

/// How many pixels across each of a picture's pixels takes: a theme's
/// pixel so becomes a square of sixteen, sharp at any size it is shown.
const SCALE: usize = 2;

/// Where the files are read, from the repository.
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

/// Where the page is published, for what has to name it in full.
const ADDRESS: &str = "https://tunapeanuts.github.io/yozakura-gallery/";

/// What a search shows of the page, and a link to it where it is shared.
const TITLE: &str = "yozakura-gallery: animated terminal themes in Rust";
const DESCRIPTION: &str = "Animated themes for the terminal, from cherry blossom at night in Tokyo to the northern lights: each a scene in one Rust file, drawn with ratatui, for notrium or an app of your own.";

/// The theme whose picture stands for the page where it is shared.
const COVER: &str = "yozakura";

/// Shows Google Search Console that the page is its owner's.
const GOOGLE: &str = "VPcwnIp5qKbYporuY4r-0-nuQhmQ-p5gTG18OIE9sXE";

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The names of the thirteen colours of a theme's palette, in their order.
const COLOURS: [&str; 13] = [
    "shadow", "nave", "apse", "mortar", "granite", "ivory", "tawny", "gold", "slate", "sea",
    "sand", "rust", "rubric",
];

/// How many like a theme or ui, and where to say so: the hearts on its
/// discussion on GitHub, and the discussion's address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Likes {
    /// The file, from the top of the repository.
    file: String,
    count: u64,
    address: String,
}

/// The likes `text` lists, as `.github/likes.sh` writes them: a line for
/// each file, with its path, how many like it and the address of its
/// discussion, a tab between them.
pub(crate) fn likes(text: &str) -> Result<Vec<Likes>, String> {
    let read = |line: &str| {
        let mut parts = line.split('\t');
        let likes = Likes {
            file: parts.next()?.to_owned(),
            count: parts.next()?.parse().ok()?,
            address: parts.next()?.to_owned(),
        };
        let fit = likes.address.starts_with("https://github.com/") && parts.next().is_none();
        fit.then_some(likes)
    };
    text.lines()
        .enumerate()
        .map(|(i, line)| {
            read(line).ok_or_else(|| {
                format!(
                    "line {}: give a file, a number and an address on GitHub, not `{line}`",
                    i + 1
                )
            })
        })
        .collect()
}

/// What the page knows of a file beyond what the file says.
#[derive(Clone, Debug, Default)]
struct Known {
    added: Option<Added>,
    likes: Option<Likes>,
}

/// Writes the page, its icon, its sitemap and its pictures in `dir`, and gives how many
/// pictures of themes and uis.
pub(crate) fn write(dir: &Path, likes: &[Likes]) -> io::Result<usize> {
    let mut pictures = 0;
    for shelf in Shelf::ALL {
        let folder = dir.join(shelf.folder());
        fs::create_dir_all(&folder)?;
        for entry in Entry::on(shelf) {
            let picture = Picture::of(entry, CELLS.0, CELLS.1, false).scaled(SCALE);
            fs::write(folder.join(format!("{}.png", entry.name())), picture.png())?;
            pictures += 1;
        }
    }
    fs::write(dir.join("favicon.svg"), icon::svg())?;
    fs::write(dir.join("favicon.png"), icon::picture().png())?;
    fs::write(dir.join("sitemap.xml"), sitemap())?;
    let known = |entry: Entry| Known {
        added: added(entry),
        likes: likes
            .iter()
            .find(|likes| likes.file == entry.file())
            .cloned(),
    };
    fs::write(dir.join("index.html"), page(known))?;
    Ok(pictures)
}

/// When a file came into the gallery.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Added {
    /// In seconds, to put the files in order by.
    time: u64,
    /// The day, as the card shows it.
    day: String,
}

/// When `entry`'s file came into the gallery, as the history of the
/// repository the command is run in has it; `None` without that history,
/// or where it is cut short, as every file then seems to come in at once.
fn added(entry: Entry) -> Option<Added> {
    if git(&["rev-parse", "--is-shallow-repository"])?.trim() != "false" {
        return None;
    }
    let log = git(&[
        "log",
        "--follow",
        "--diff-filter=A",
        "--format=%ct %cs",
        "--",
        entry.file(),
    ])?;
    // The oldest comes last.
    let (time, day) = log.lines().last()?.split_once(' ')?;
    Some(Added {
        time: time.parse().ok()?,
        day: day.to_owned(),
    })
}

/// What `git` answers, if it is there and the command does what it is
/// asked.
fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    let answer = String::from_utf8(output.stdout).ok()?;
    output.status.success().then_some(answer)
}

/// The list of pages a search engine reads: the one page there is.
fn sitemap() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>{ADDRESS}</loc></url></urlset>
"#
    )
}

/// The page, listing every theme and ui, each with what is `known` of
/// it. They can be put in order by the day they were added only if it is
/// known for all, and by their likes if any can be liked.
fn page(known: impl Fn(Entry) -> Known) -> String {
    let themes = Entry::on(Shelf::Themes);
    let uis = Entry::on(Shelf::Ui);
    let mut tags: Vec<&str> = themes
        .iter()
        .chain(&uis)
        .flat_map(|entry| entry.tags().iter().copied())
        .collect();
    tags.sort_unstable();
    tags.dedup();
    let know = |entries: Vec<Entry>| -> Vec<(Entry, Known)> {
        entries
            .into_iter()
            .map(|entry| (entry, known(entry)))
            .collect()
    };
    let (themes, uis) = (know(themes), know(uis));
    let mut all = themes.iter().chain(&uis).map(|(_, known)| known);
    let sorts = sorts(
        all.clone().all(|known| known.added.is_some()),
        all.any(|known| known.likes.is_some()),
    );
    let mut html = String::new();
    let _ = write!(
        html,
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{TITLE}</title>
<meta name="description" content="{DESCRIPTION}">
<meta name="google-site-verification" content="{GOOGLE}">
<link rel="canonical" href="{ADDRESS}">
<meta property="og:type" content="website">
<meta property="og:site_name" content="yozakura-gallery">
<meta property="og:title" content="{TITLE}">
<meta property="og:description" content="{DESCRIPTION}">
<meta property="og:url" content="{ADDRESS}">
<meta property="og:image" content="{ADDRESS}themes/{COVER}.png">
<meta property="og:image:alt" content="Cherry trees in bloom at night over a moat, drawn in a terminal">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="favicon.png" type="image/png" sizes="32x32">
<link rel="icon" href="favicon.svg" type="image/svg+xml">
<style>{STYLE}</style>
</head>
<body>
<header>
<div class="panel">
<h1>yozakura-gallery</h1>
<span class="version">v{VERSION}</span>
<p class="lead">A gallery of themes that move in the terminal, each a scene in one Rust file.<br>Each is drawn here as it stands still; <code>yozakura-gallery NAME</code> shows it moving.</p>
<label class="search" for="search"><span class="key" aria-hidden="true">/</span><input id="search" type="search" placeholder="night #japan" autocomplete="off" spellcheck="false" aria-label="Search by name, by what it shows, or by #tag"></label>
<p class="hint">Search by name, by what it shows, or by #tag: / goes to the search, Esc clears it.</p>
{sorts}<p class="index">"#
    );
    for tag in &tags {
        let tag = escape(tag);
        let _ = write!(
            html,
            r##"<button type="button" data-tag="{tag}">#{tag}</button> "##
        );
    }
    let _ = write!(
        html,
        r#"</p>
<nav><a href="{REPOSITORY}">GitHub</a> · <a href="{REPOSITORY}/blob/main/docs/making-themes.md">Making a theme</a></nav>
</div>
</header>
<main>
"#
    );
    section(
        &mut html,
        Shelf::Themes,
        "scenes that fill the terminal, one Rust file each",
        &themes,
    );
    section(
        &mut html,
        Shelf::Ui,
        "the looks of notrium's Graph, where it shows a vault as a town",
        &uis,
    );
    let _ = write!(
        html,
        r#"</main>
<footer>
<p>Written by <code>yozakura-gallery --site</code> from the files on main, each time they change.</p>
<p>To add a theme, see <a href="{REPOSITORY}/blob/main/docs/making-themes.md#adding-it-to-the-gallery">Adding it to the gallery</a>.</p>
</footer>
<script>{SCRIPT}</script>
</body>
</html>
"#
    );
    html
}

/// Puts the section of one shelf in `html`: its folder's name, how many of
/// its files the search shows, and each of them.
fn section(html: &mut String, shelf: Shelf, about: &str, entries: &[(Entry, Known)]) {
    let folder = shelf.folder();
    let _ = write!(
        html,
        r#"<section id="{folder}">
<h2><span>{folder}/</span><span class="count">{count}</span></h2>
<p class="about">{about}</p>
<div class="grid">
"#,
        about = escape(about),
        count = entries.len(),
    );
    for (entry, known) in entries {
        card(html, *entry, known);
    }
    html.push_str("</div>\n</section>\n");
}

/// Puts one theme or ui in `html`: its picture, name, who made it, when it
/// was added and how many like it, what it shows, its tags and colours, and how each program uses it.
fn card(html: &mut String, entry: Entry, known: &Known) {
    let (added, likes) = (known.added.as_ref(), known.likes.as_ref());
    let name = escape(entry.name());
    let folder = entry.shelf().folder();
    let (width, height) = (
        2 * usize::from(CELLS.0) * SCALE,
        4 * usize::from(CELLS.1) * SCALE,
    );
    let by: Vec<String> = [
        entry.author().map(|author| {
            let author = escape(author);
            format!(r#"by <a href="https://github.com/{author}">{author}</a>"#)
        }),
        added.map(|added| {
            let day = escape(&added.day);
            format!(r#"<time datetime="{day}">{day}</time>"#)
        }),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut by = by.join(" · ");
    if let Some(likes) = likes {
        // A heart alone until someone likes it.
        let (heart, count) = match likes.count {
            0 => ('♡', "like".to_owned()),
            count => ('♥', count.to_string()),
        };
        let _ = write!(
            by,
            r#"<a class="like" href="{address}" title="Like it with a heart on its discussion on GitHub">{heart} {count}</a>"#,
            address = escape(&likes.address),
        );
    }
    if !by.is_empty() {
        by = format!("<p class=\"by\">{by}</p>\n");
    }
    let _ = write!(
        html,
        r#"<article class="entry" data-name="{name}" data-about="{about_lower}" data-tags="{tags}" data-added="{time}" data-likes="{count}">
<a href="{folder}/{name}.png"><img src="{folder}/{name}.png" width="{width}" height="{height}" alt="{title}" loading="lazy"></a>
<h3><span class="mark" aria-hidden="true">{mark}</span> <a href="{REPOSITORY}/blob/main/{file}">{name}</a></h3>
{by}<p>{about}</p>
<p class="tags">"#,
        time = added.map_or(0, |added| added.time),
        count = likes.map_or(0, |likes| likes.count),
        about_lower = escape(&entry.about().to_lowercase()),
        tags = escape(&entry.tags().join(" ")),
        title = escape(entry.title()),
        mark = braille(entry.mark()),
        file = escape(entry.file()),
        about = escape(entry.about()),
    );
    for tag in entry.tags() {
        let tag = escape(tag);
        let _ = write!(
            html,
            r##"<button type="button" data-tag="{tag}">#{tag}</button> "##
        );
    }
    html.push_str("</p>\n");
    if entry.moves() {
        html.push_str(r#"<p class="palette">"#);
        for (color, label) in entry.palette().iter().zip(COLOURS) {
            if let Color::Rgb(r, g, b) = *color {
                let _ = write!(
                    html,
                    r##"<span style="background:#{r:02x}{g:02x}{b:02x}" title="{label}"></span>"##
                );
            }
        }
        html.push_str("</p>\n");
    }
    // How each program uses it, as the commands to paste into a shell.
    html.push_str(r#"<div class="ways">"#);
    for way in entry.ways() {
        let how = if way.adds.is_some() {
            "takes it from here"
        } else {
            "comes with it"
        };
        let _ = write!(
            html,
            r#"
<div class="run">
<p class="legend"><b>{taker}</b> {how}</p>
<button type="button" class="copy" title="Copy the commands">copy</button>
<div class="commands">"#,
            taker = escape(way.taker),
        );
        for command in way.commands() {
            let _ = write!(html, "<code>{}</code>", escape(command));
        }
        html.push_str("</div>\n</div>");
    }
    html.push_str("\n</div>\n</article>\n");
}

/// `text` as HTML shows it, in an element or an attribute.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            c => escaped.push(c),
        }
    }
    escaped
}

/// The orders the files can be put in, under the search: by name, and by
/// the newest and the most liked where that is known; nothing if by name
/// alone.
fn sorts(newest: bool, popular: bool) -> String {
    if !newest && !popular {
        return String::new();
    }
    let mut html = String::from(r#"<p class="sorts">Sort by"#);
    for (order, known) in [("name", true), ("newest", newest), ("popular", popular)] {
        if known {
            let _ = write!(
                html,
                r#" <button type="button" data-sort="{order}" aria-pressed="{}">{order}</button>"#,
                order == "name"
            );
        }
    }
    html.push_str("</p>\n");
    html
}

const STYLE: &str = r#"
/* Fira Code, from fonts/ beside the page; its licence is fonts/OFL.txt. */
@font-face { font-family: "Fira Code"; src: url("fonts/FiraCode-VF.woff2") format("woff2"); font-weight: 300 700; font-style: normal; font-display: swap; }
/* A terminal's colours: black, with white lines, and the gallery's pink. */
:root { color-scheme: dark; --ground: #000; --frame: #d6d6d6; --line: #4d4d4d; --text: #e8e8e8; --quiet: #a6a6a6; --dim: #707070; --accent: #f2a7b8; --command: #f4d58d; }
* { box-sizing: border-box; }
body { margin: 0; background: var(--ground); color: var(--text); font: 15px/1.6 "Fira Code", "Fira Mono", "JetBrains Mono", "Cascadia Code", "SF Mono", Menlo, Consolas, "DejaVu Sans Mono", monospace; font-variant-ligatures: none; }
header, main, footer { max-width: 1280px; margin: 0 auto; padding: 0 24px; }
a { color: var(--accent); }
code { font: inherit; color: var(--command); }

/* The header as a window of a terminal app: a square frame, with the
   title, the version and the links set in its line. */
.panel { position: relative; margin-top: 40px; padding: 28px 22px 30px; border: 1px solid var(--frame); }
.panel h1, .panel .version, .panel nav { position: absolute; margin: 0; padding: 0 1ch; background: var(--ground); line-height: 1.2; }
.panel h1 { top: -0.7em; left: 2ch; color: var(--accent); font-size: 1.2rem; font-weight: 600; }
.panel .version { top: -0.6em; right: 2ch; color: var(--dim); }
.panel nav { bottom: -0.65em; right: 2ch; color: var(--dim); }
.panel nav a { color: var(--quiet); text-decoration: none; }
.panel nav a:hover { color: var(--accent); }
.lead { margin: 0 0 1.4em; }
.search { display: flex; align-items: center; gap: 1.5ch; max-width: 64ch; padding: 6px 12px; border: 1px solid var(--frame); cursor: text; }
.search:focus-within { border-color: var(--accent); }
.search .key { color: var(--accent); font-weight: 600; }
#search { flex: 1; min-width: 0; margin: 0; padding: 0; border: 0; outline: 0; background: none; color: var(--command); font: inherit; caret-color: var(--accent); -webkit-appearance: none; appearance: none; }
#search::placeholder { color: var(--dim); opacity: 1; }
#search::-webkit-search-cancel-button { display: none; }
.hint { margin: 0.5em 0 0; color: var(--dim); font-size: 0.87rem; }
.sorts { margin: 1em 0 0; color: var(--dim); }
.sorts button { margin: 0 0 0 1ch; padding: 0; border: 0; background: none; color: var(--quiet); font: inherit; cursor: pointer; }
.sorts button:hover, .sorts button:focus-visible { color: var(--accent); outline: 0; text-decoration: underline; }
.sorts button[aria-pressed="true"] { color: var(--accent); }
.index { margin: 1.2em 0 0; color: var(--quiet); }
.index button { margin: 0 1.5ch 0 0; padding: 0; border: 0; background: none; color: inherit; font: inherit; cursor: pointer; }
.index button:hover, .index button:focus-visible { color: var(--accent); outline: 0; text-decoration: underline; }

/* Each folder: its name in a rule across the page, and its files. */
h2 { display: flex; align-items: center; gap: 1.5ch; margin: 2.6em 0 0; color: var(--accent); font-size: 1.05rem; font-weight: 600; }
h2 .count { color: var(--dim); font-weight: normal; }
h2::after { content: ""; flex: 1; border-top: 1px solid var(--line); }
.about { margin: 0.2em 0 1.2em; color: var(--quiet); }
.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(340px, 1fr)); gap: 20px; }
.entry { display: flex; flex-direction: column; padding: 12px; border: 1px solid var(--frame); background: var(--ground); }
.entry[hidden] { display: none; }
.entry img { display: block; width: 100%; height: auto; background: #000; }
.entry h3 { margin: 10px 0 4px; font-size: 1.05rem; font-weight: 600; }
.entry h3 a { color: var(--text); text-decoration: none; }
.entry h3 a:hover { color: var(--accent); }
.entry p { margin: 4px 0; }
.entry .by { margin: 0 0 6px; color: var(--dim); font-size: 0.87rem; }
.by .like { float: right; }
.by a { color: var(--quiet); text-decoration: none; }
.by a:hover { color: var(--accent); }
.mark { color: var(--accent); letter-spacing: -0.05em; }
.tags button { margin: 0 2px 6px 0; padding: 1px 8px; border: 1px solid var(--line); background: none; color: var(--quiet); font: inherit; font-size: 0.85rem; cursor: pointer; }
.tags button:hover { color: var(--text); border-color: var(--accent); }
.palette { display: flex; gap: 3px; margin: 8px 0 !important; }
.palette span { width: 18px; height: 12px; }

/* The commands each program uses it with, in a frame of their own at the
   foot of the card, to be copied as they are. */
.ways { margin-top: auto; padding-top: 6px; }
.run { position: relative; margin-top: 14px; padding: 12px 12px 8px; border: 1px solid var(--line); }
.run .legend, .run .copy { position: absolute; top: -0.75em; margin: 0; padding: 0 1ch; border: 0; background: var(--ground); color: var(--quiet); font: inherit; font-size: 0.85rem; line-height: 1.4; }
.run .legend { left: 1ch; }
.run .legend b { color: var(--text); font-weight: 600; }
.run .copy { right: 1ch; cursor: pointer; }
.run .copy:hover, .run .copy:focus-visible { color: var(--accent); outline: 0; }
.commands { overflow-x: auto; font-size: 0.9rem; }
.commands code { display: block; white-space: pre; }
.commands code::before { content: "$ "; color: var(--dim); }

footer { margin-top: 3.2em; padding-bottom: 48px; color: var(--dim); }
footer p { margin: 0.2em 0; }
footer code { color: inherit; }
footer a { color: var(--quiet); }
"#;

/// The search, as the gallery's own: each word is looked for in the name,
/// what it shows and the tags, and a word that begins with `#` only at the
/// start of a tag.
const SCRIPT: &str = r##"
const search = document.getElementById("search");
const entries = [...document.querySelectorAll(".entry")];
function show() {
  const words = search.value.toLowerCase().split(/\s+/).filter(Boolean);
  for (const entry of entries) {
    const tags = entry.dataset.tags.split(" ");
    entry.hidden = !words.every((word) => word.startsWith("#")
      ? tags.some((tag) => tag.startsWith(word.slice(1)))
      : entry.dataset.name.includes(word) || entry.dataset.about.includes(word)
        || tags.some((tag) => tag.includes(word)));
  }
  for (const section of document.querySelectorAll("section")) {
    const shown = section.querySelectorAll(".entry:not([hidden])").length;
    section.querySelector(".count").textContent = shown;
  }
}
search.addEventListener("input", () => {
  // Kept in the address, so that a search can be passed on as a link.
  const url = new URL(location.href);
  if (search.value) {
    url.searchParams.set("q", search.value);
  } else {
    url.searchParams.delete("q");
  }
  history.replaceState(null, "", url);
  show();
});
search.value = new URLSearchParams(location.search).get("q") || "";
show();
// By name, as the page is written, the newest first, or the most liked
// first and the newest among those liked as much; by name where that is the
// same too. Kept in the address as the search is.
const sorts = [...document.querySelectorAll("[data-sort]")];
function sort(by) {
  const byName = (a, b) => (a.dataset.name < b.dataset.name ? -1 : 1);
  const newest = (a, b) => b.dataset.added - a.dataset.added || byName(a, b);
  const popular = (a, b) => b.dataset.likes - a.dataset.likes || newest(a, b);
  const order = { newest, popular }[by] || byName;
  for (const grid of document.querySelectorAll(".grid")) {
    grid.append(...[...grid.children].sort(order));
  }
  for (const button of sorts) {
    button.setAttribute("aria-pressed", button.dataset.sort === by);
  }
}
for (const button of sorts) {
  button.addEventListener("click", () => {
    const by = button.dataset.sort;
    const url = new URL(location.href);
    if (by === "name") {
      url.searchParams.delete("sort");
    } else {
      url.searchParams.set("sort", by);
    }
    history.replaceState(null, "", url);
    sort(by);
  });
}
const asked = new URLSearchParams(location.search).get("sort");
if (sorts.some((button) => button.dataset.sort === asked)) {
  sort(asked);
}
document.addEventListener("click", (event) => {
  const tag = event.target.closest("[data-tag]");
  if (tag) {
    search.value = "#" + tag.dataset.tag;
    search.dispatchEvent(new Event("input"));
  }
});
// As in the app: / goes to the search, and Esc clears it.
document.addEventListener("keydown", (event) => {
  if (event.key === "/" && document.activeElement !== search) {
    event.preventDefault();
    search.focus();
  } else if (event.key === "Escape" && document.activeElement === search) {
    search.value = "";
    search.dispatchEvent(new Event("input"));
  }
});
// A card's commands copied as they are shown, one to a line, without the
// prompt before each; where the clipboard cannot be written, as on a page
// opened from a file, they are selected to be copied by hand.
document.addEventListener("click", async (event) => {
  const copy = event.target.closest(".copy");
  if (!copy) {
    return;
  }
  const commands = copy.closest(".run").querySelector(".commands");
  const text = [...commands.querySelectorAll("code")].map((code) => code.textContent).join("\n");
  try {
    await navigator.clipboard.writeText(text);
    copy.textContent = "copied";
  } catch {
    const range = document.createRange();
    range.selectNodeContents(commands);
    getSelection().removeAllRanges();
    getSelection().addRange(range);
    copy.textContent = "selected";
  }
  setTimeout(() => {
    copy.textContent = "copy";
  }, 1500);
});
"##;

#[cfg(test)]
mod tests {
    use std::env;

    use super::*;

    #[test]
    fn the_page_shows_every_one_with_its_picture_and_how_to_use_it() {
        let page = page(|_| Known::default());
        for shelf in Shelf::ALL {
            for entry in Entry::on(shelf) {
                let name = entry.name();
                let picture = format!(r#"src="{}/{name}.png""#, shelf.folder());
                assert!(page.contains(&picture), "{name}");
                for way in entry.ways() {
                    let commands: String = way
                        .commands()
                        .map(|command| format!("<code>{command}</code>"))
                        .collect();
                    assert!(page.contains(&commands), "{name}");
                }
            }
        }
        assert!(
            page.contains(r#"<div class="commands"><code>notrium --theme kiyomizu</code></div>"#)
        );
        assert!(page.contains(
            r#"<div class="commands"><code>notrium --add-theme moonlit-bay</code><code>notrium --theme moonlit-bay</code></div>"#
        ));
        assert!(page.contains(r#"<div class="commands"><code>notrium --ui japanese</code></div>"#));
        assert!(page.contains(r#"data-tag="japan""#));
        assert!(page.ends_with("</html>\n"));
    }

    #[test]
    fn a_card_says_who_made_it_and_when_and_the_page_sorts_only_with_every_day() {
        let day = |_| Known {
            added: Some(Added {
                time: 1_798_000_000,
                day: "2026-12-23".to_owned(),
            }),
            likes: None,
        };
        let dated = page(day);
        assert!(dated.contains(r#"data-sort="newest""#));
        assert!(!dated.contains(r#"data-sort="popular""#));
        assert!(dated.contains(r#"data-added="1798000000""#));
        assert!(dated.contains(
            r#"<p class="by">by <a href="https://github.com/tunapeanuts">tunapeanuts</a> · <time datetime="2026-12-23">2026-12-23</time></p>"#
        ));
        assert!(!page(|_| Known::default()).contains(r#"<p class="sorts">"#));
        let some = page(|entry| match entry.name() {
            "kiyomizu" => Known::default(),
            _ => day(entry),
        });
        assert!(!some.contains(r#"<p class="sorts">"#));
    }

    #[test]
    fn a_card_says_how_many_like_it_and_the_page_sorts_by_the_most_liked() {
        let listed = likes(
            "themes/kiyomizu.rs\t3\thttps://github.com/o/n/discussions/1\nui/japanese.rs\t0\thttps://github.com/o/n/discussions/2\n",
        )
        .unwrap();
        let page = page(|entry| Known {
            added: None,
            likes: listed.iter().find(|l| l.file == entry.file()).cloned(),
        });
        assert!(page.contains(r#"data-sort="popular""#));
        assert!(!page.contains(r#"data-sort="newest""#));
        assert!(page.contains(r#"href="https://github.com/o/n/discussions/1""#));
        assert!(page.contains("♥ 3</a>") && page.contains("♡ like</a>"));
        assert_eq!(page.matches(r#"class="like""#).count(), 2);
        assert_eq!(likes(""), Ok(Vec::new()));
        for wrong in [
            "themes/kiyomizu.rs",
            "themes/kiyomizu.rs\tmany\thttps://github.com/o/n",
            "themes/kiyomizu.rs\t3\tjavascript:alert(1)",
            "themes/kiyomizu.rs\t3\thttps://github.com/o/n\tmore",
        ] {
            assert!(likes(wrong).unwrap_err().starts_with("line 1"), "{wrong}");
        }
    }

    #[test]
    fn what_a_file_says_is_shown_and_not_read_as_html() {
        assert_eq!(
            escape(r#"<b>"Tom" & 'Jerry'</b>"#),
            "&lt;b&gt;&quot;Tom&quot; &amp; &#39;Jerry&#39;&lt;/b&gt;"
        );
    }

    #[test]
    fn the_page_and_a_picture_of_each_are_written() {
        let dir = env::temp_dir().join(format!("yozakura-gallery-site-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let pictures = write(&dir, &[]).unwrap();
        let every = Entry::on(Shelf::Themes).len() + Entry::on(Shelf::Ui).len();
        assert_eq!(pictures, every);
        let index = fs::read_to_string(dir.join("index.html")).unwrap();
        assert!(index.contains(&format!(r#"<link rel="canonical" href="{ADDRESS}">"#)));
        assert!(index.contains(&format!(r#"content="{GOOGLE}""#)));
        assert!(dir.join(format!("themes/{COVER}.png")).is_file());
        let sitemap = fs::read_to_string(dir.join("sitemap.xml")).unwrap();
        assert!(sitemap.contains(&format!("<loc>{ADDRESS}</loc>")));
        for icon in ["favicon.png", "favicon.svg"] {
            assert!(dir.join(icon).is_file(), "{icon}");
            assert!(index.contains(&format!(r#"<link rel="icon" href="{icon}""#)));
        }
        let png = fs::read(dir.join("themes/kiyomizu.png")).unwrap();
        assert!(png.starts_with(b"\x89PNG"));
        assert!(dir.join("ui/japanese.png").is_file());
        let _ = fs::remove_dir_all(dir);
    }
}
