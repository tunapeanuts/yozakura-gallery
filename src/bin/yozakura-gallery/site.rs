//! The gallery as a web page: `yozakura-gallery --site DIR` writes
//! `DIR/index.html`, with a picture of each theme and ui beside it, so that
//! the page shows whatever is in `themes/` and `ui/`. The Pages workflow
//! writes it again and publishes it whenever main changes.

use std::{fmt::Write as _, fs, io, path::Path};

use ratatui::style::Color;

use crate::{
    catalog::{Entry, Shelf, braille},
    picture::Picture,
};

/// The size each is drawn at, in cells, as a wide terminal shows it.
const CELLS: (u16, u16) = (160, 45);

/// How many pixels across each of a picture's pixels takes: a theme's
/// pixel so becomes a square of sixteen, sharp at any size it is shown.
const SCALE: usize = 2;

/// Where the files are read, from the repository.
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The names of the thirteen colours of a theme's palette, in their order.
const COLOURS: [&str; 13] = [
    "shadow", "nave", "apse", "mortar", "granite", "ivory", "tawny", "gold", "slate", "sea",
    "sand", "rust", "rubric",
];

/// Writes the page and its pictures in `dir`, and gives how many pictures.
pub(crate) fn write(dir: &Path) -> io::Result<usize> {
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
    fs::write(dir.join("index.html"), page())?;
    Ok(pictures)
}

/// The page, listing every theme and ui.
fn page() -> String {
    let themes = Entry::on(Shelf::Themes);
    let uis = Entry::on(Shelf::Ui);
    let mut tags: Vec<&str> = themes
        .iter()
        .chain(&uis)
        .flat_map(|entry| entry.tags().iter().copied())
        .collect();
    tags.sort_unstable();
    tags.dedup();
    let mut html = String::new();
    let _ = write!(
        html,
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>yozakura-gallery</title>
<meta name="description" content="Themes that move in the terminal, each a scene in one Rust file.">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Fira+Code:wght@400;600&display=swap">
<style>{STYLE}</style>
</head>
<body>
<header>
<div class="panel">
<h1>yozakura-gallery</h1>
<span class="version">v{VERSION}</span>
<p class="line"><span class="ps1">$</span>yozakura-gallery --help</p>
<p class="out">A gallery of themes that move in the terminal, each a scene in one Rust file.<br>Each is drawn here as it stands still; <code>yozakura-gallery NAME</code> shows it moving.</p>
<label class="line prompt" for="search"><span class="ps1">$</span><span>yozakura-gallery --search</span><input id="search" type="search" placeholder="night #japan" autocomplete="off" spellcheck="false" aria-label="Search by name, by what it shows, or by #tag"></label>
<p class="comment"># by name, by what it shows, or by #tag: / searches, Esc clears</p>
<p class="index">"#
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
<p class="line"><span class="ps1">$</span><span class="comment"># written by yozakura-gallery --site from the files on main, each time they change</span></p>
<p class="line"><span class="ps1">$</span><span class="comment"># to add a theme, see <a href="{REPOSITORY}/blob/main/docs/making-themes.md#adding-it-to-the-gallery">Adding it to the gallery</a></span></p>
<p class="line"><span class="ps1">$</span><span class="cursor" aria-hidden="true"></span></p>
</footer>
<script>{SCRIPT}</script>
</body>
</html>
"#
    );
    html
}

/// Puts the section of one shelf in `html`, as its folder listed.
fn section(html: &mut String, shelf: Shelf, about: &str, entries: &[Entry]) {
    let folder = shelf.folder();
    let _ = write!(
        html,
        r#"<section id="{folder}">
<h2 class="line"><span class="ps1">$</span>ls {folder}/ <span class="comment"># {about}</span></h2>
<p class="out">total <span class="count">{count}</span></p>
<div class="grid">
"#,
        about = escape(about),
        count = entries.len(),
    );
    for &entry in entries {
        card(html, entry);
    }
    html.push_str("</div>\n</section>\n");
}

/// Puts one theme or ui in `html`: its picture, name, what it shows, its
/// tags and colours, and how each program uses it.
fn card(html: &mut String, entry: Entry) {
    let name = escape(entry.name());
    let folder = entry.shelf().folder();
    let (width, height) = (
        2 * usize::from(CELLS.0) * SCALE,
        4 * usize::from(CELLS.1) * SCALE,
    );
    let _ = write!(
        html,
        r#"<article class="entry" data-name="{name}" data-about="{about_lower}" data-tags="{tags}">
<a href="{folder}/{name}.png"><img src="{folder}/{name}.png" width="{width}" height="{height}" alt="{title}" loading="lazy"></a>
<h3><span class="mark" aria-hidden="true">{mark}</span> <a href="{REPOSITORY}/blob/main/{file}">{name}</a></h3>
<p>{about}</p>
<p class="tags">"#,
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
    for way in entry.ways() {
        let how = if way.comes_with {
            "comes with it"
        } else {
            "add it"
        };
        let _ = writeln!(
            html,
            r#"<p class="use"><b>{taker}</b> {how}: <code>{command}</code></p>"#,
            taker = escape(way.taker),
            command = escape(&way.command),
        );
    }
    html.push_str("</article>\n");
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

const STYLE: &str = r#"
:root { color-scheme: dark; --ground: #0e0f1a; --card: #171a2b; --line: #2a2f48; --edge: #3d4262; --text: #e6e2d8; --quiet: #a3a0b4; --dim: #77748e; --accent: #f2a7b8; --command: #f4d58d; }
* { box-sizing: border-box; }
body { margin: 0; background: var(--ground); color: var(--text); font: 15px/1.6 "Fira Code", "Fira Mono", "JetBrains Mono", "Cascadia Code", "SF Mono", Menlo, Consolas, "DejaVu Sans Mono", monospace; font-variant-ligatures: none; }
header, main, footer { max-width: 1280px; margin: 0 auto; padding: 0 24px; }
a { color: var(--accent); }
code { font: inherit; color: var(--command); }
.line { margin: 0; }
.ps1 { margin-right: 1ch; color: var(--accent); font-weight: 600; user-select: none; }
.out { margin: 0 0 1.6em; color: var(--quiet); }
.comment { margin: 0; color: var(--dim); }
.comment a { color: inherit; }

/* The header as a panel of a terminal app: a rounded border, with the
   title, the version and the links set in its line. */
.panel { position: relative; margin-top: 40px; padding: 28px 22px 30px; border: 1px solid var(--edge); border-radius: 10px; }
.panel h1, .panel .version, .panel nav { position: absolute; margin: 0; padding: 0 1ch; background: var(--ground); line-height: 1.2; }
.panel h1 { top: -0.7em; left: 2ch; color: var(--accent); font-size: 1.2rem; font-weight: 600; }
.panel .version { top: -0.6em; right: 2ch; color: var(--dim); }
.panel nav { bottom: -0.65em; right: 2ch; color: var(--dim); }
.panel nav a { color: var(--quiet); text-decoration: none; }
.panel nav a:hover { color: var(--accent); }
.prompt { display: flex; flex-wrap: wrap; align-items: baseline; cursor: text; }
.prompt > span:not(.ps1) { margin-right: 1ch; }
#search { flex: 1; min-width: 18ch; margin: 0; padding: 0; border: 0; outline: 0; background: none; color: var(--command); font: inherit; caret-color: var(--accent); -webkit-appearance: none; appearance: none; }
#search::placeholder { color: var(--dim); opacity: 1; }
#search::-webkit-search-cancel-button { display: none; }
.index { margin: 1.2em 0 0; color: var(--quiet); }
.index button { margin: 0 1.5ch 0 0; padding: 0; border: 0; background: none; color: inherit; font: inherit; cursor: pointer; }
.index button:hover, .index button:focus-visible { color: var(--accent); outline: 0; text-decoration: underline; }

/* Each folder listed, and what is in it. */
h2.line { margin-top: 2.6em; font-size: inherit; font-weight: normal; }
.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(340px, 1fr)); gap: 20px; }
.entry { display: flex; flex-direction: column; padding: 12px; border: 1px solid var(--line); border-radius: 10px; background: var(--card); }
.entry[hidden] { display: none; }
.entry img { display: block; width: 100%; height: auto; border-radius: 6px; background: #000; }
.entry h3 { margin: 10px 0 4px; font-size: 1.05rem; }
.entry h3 a { color: var(--text); text-decoration: none; }
.entry h3 a:hover { color: var(--accent); }
.entry p { margin: 4px 0; }
.mark { color: var(--accent); letter-spacing: -0.05em; }
.tags button { margin: 0 2px 6px 0; padding: 2px 8px; border: 1px solid var(--line); border-radius: 999px; background: none; color: var(--quiet); font: inherit; font-size: 0.85rem; cursor: pointer; }
.tags button:hover { color: var(--text); border-color: var(--accent); }
.palette { display: flex; gap: 3px; margin: 8px 0 !important; }
.palette span { width: 18px; height: 12px; border-radius: 2px; }
.use { color: var(--quiet); font-size: 0.92rem; }
.use b { color: var(--text); font-weight: 600; }
.use code { white-space: nowrap; }

/* A shell waiting at its prompt; its cursor holds still, as nothing in
   the gallery blinks. */
footer { margin-top: 3.2em; padding-bottom: 48px; }
.cursor { display: inline-block; width: 1ch; height: 1.15em; vertical-align: text-bottom; background: var(--text); }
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
"##;

#[cfg(test)]
mod tests {
    use std::env;

    use super::*;

    #[test]
    fn the_page_shows_every_one_with_its_picture_and_how_to_use_it() {
        let page = page();
        for shelf in Shelf::ALL {
            for entry in Entry::on(shelf) {
                let name = entry.name();
                let picture = format!(r#"src="{}/{name}.png""#, shelf.folder());
                assert!(page.contains(&picture), "{name}");
                for way in entry.ways() {
                    assert!(page.contains(&format!("<code>{}</code>", way.command)));
                }
            }
        }
        assert!(page.contains("<code>notrium --theme kiyomizu</code>"));
        assert!(page.contains("<code>notrium --add-theme moonlit-bay</code>"));
        assert!(page.contains(r#"data-tag="japan""#));
        assert!(page.ends_with("</html>\n"));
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
        let pictures = write(&dir).unwrap();
        let every = Entry::on(Shelf::Themes).len() + Entry::on(Shelf::Ui).len();
        assert_eq!(pictures, every);
        assert!(dir.join("index.html").is_file());
        let png = fs::read(dir.join("themes/kiyomizu.png")).unwrap();
        assert!(png.starts_with(b"\x89PNG"));
        assert!(dir.join("ui/japanese.png").is_file());
        let _ = fs::remove_dir_all(dir);
    }
}
