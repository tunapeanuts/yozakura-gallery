//! Builds the themes in `themes/` into the `yozakura-gallery` app. Each
//! theme file is copied into the build's own folder with a few lines after
//! it that bring in what it leaves out, and `themes.rs` there declares
//! them and lists them for the gallery. The library alone needs none of
//! this, and gets an empty list.
//!
//! Whatever the features, it also tells the build scripts of the programs
//! built with this crate where `themes/` and `ui/` are, as
//! `DEP_YOZAKURA_GALLERY_THEMES` and `DEP_YOZAKURA_GALLERY_UI`, so that they
//! can take theme and ui files in when they are built: notrium does, for
//! the themes and the uis it comes with.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

/// What follows each theme file in its copy: what the file leaves out comes
/// from the gallery's defaults (an item the file declares itself comes
/// before one brought in with `*`), and what the gallery calls is reached
/// from here, inside the file's own module, so that its items need not be
/// `pub`.
const TAIL: &str = r#"

// Added by yozakura-gallery's build.rs.

#[allow(unused_imports)]
pub(crate) use crate::catalog::defaults::*;

#[doc(hidden)]
pub(crate) mod __gallery {
    use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};

    pub(crate) fn tags() -> &'static [&'static str] {
        &super::TAGS
    }

    pub(crate) fn mark() -> &'static [&'static str] {
        &super::MARK
    }

    pub(crate) fn palette() -> &'static [Color] {
        &super::PALETTE
    }

    pub(crate) fn architecture() -> &'static str {
        super::ARCHITECTURE
    }

    pub(crate) fn panorama(area: Rect, buf: &mut Buffer, horizon: u16, seconds: f64) {
        let rows = area.height.saturating_mul(2);
        super::panorama(area.width, rows, horizon.saturating_mul(2), seconds).render(area, buf);
    }

    pub(crate) fn page(area: Rect, buf: &mut Buffer, seconds: f64) {
        super::page(area.width, area.height, seconds).render(area, buf);
    }
}
"#;

fn main() {
    println!("cargo::rerun-if-changed=themes");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("Cargo sets it"));
    println!("cargo::metadata=themes={}", root.join("themes").display());
    println!("cargo::metadata=ui={}", root.join("ui").display());
    let listed = if env::var_os("CARGO_FEATURE_CLI").is_some() {
        themes(&root.join("themes"), &out.join("themes"))
    } else {
        "pub(crate) const THEMES: &[Theme] = &[];\n".to_owned()
    };
    fs::write(out.join("themes.rs"), listed).expect("themes.rs is written");
}

/// Copies every theme in `folder` into `copies`, and gives the code that
/// declares and lists them.
fn themes(folder: &Path, copies: &Path) -> String {
    let mut files: Vec<PathBuf> = fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .collect()
        })
        .unwrap_or_default();
    files.retain(|path| path.extension().is_some_and(|extension| extension == "rs"));
    files.sort();
    fs::create_dir_all(copies).expect("the copies' folder is made");
    let mut declared = String::from("// Written by build.rs from the files in themes/.\n\n");
    let mut listed = String::from("pub(crate) const THEMES: &[Theme] = &[\n");
    for path in files {
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default()
            .to_owned();
        let fit = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        assert!(
            !name.is_empty() && name.chars().all(fit),
            "themes/{name}.rs: name a theme in lower-case letters, digits and hyphens"
        );
        let text = fs::read_to_string(&path).expect("a theme file can be read");
        let about = about(&text);
        assert!(
            !about.is_empty(),
            "themes/{name}.rs: begin it with `//!` lines that say what it shows"
        );
        let module = format!("theme_{}", name.replace('-', "_"));
        let copy = copies.join(format!("{module}.rs"));
        fs::write(&copy, format!("{text}{TAIL}")).expect("the copy is written");
        declared.push_str(&format!(
            "#[allow(dead_code)]\n#[path = {:?}]\nmod {module};\n",
            copy.display().to_string()
        ));
        listed.push_str(&format!(
            "    Theme {{\n        name: {name:?},\n        file: {file:?},\n        about: {about:?},\n        tags: {module}::__gallery::tags,\n        mark: {module}::__gallery::mark,\n        palette: {module}::__gallery::palette,\n        architecture: {module}::__gallery::architecture,\n        panorama: {module}::__gallery::panorama,\n        page: {module}::__gallery::page,\n    }},\n",
            file = format!("themes/{name}.rs"),
        ));
    }
    listed.push_str("];\n");
    format!("{declared}\n{listed}")
}

/// What a theme file says it shows: the first paragraph of its `//!`
/// lines, as one line.
fn about(text: &str) -> String {
    let mut words = Vec::new();
    for line in text.lines() {
        let Some(said) = line.trim_start().strip_prefix("//!") else {
            break;
        };
        let said = said.trim();
        if said.is_empty() {
            if words.is_empty() {
                continue;
            }
            break;
        }
        words.push(said);
    }
    words.join(" ")
}
