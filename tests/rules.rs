//! A theme or ui file keeps to what it may use (`build/rules.rs`): every
//! file here does, and the check names the line of anything else.

use std::fs;

#[path = "../build/rules.rs"]
mod rules;

/// The lines `text` breaks the rules on, with what it breaks.
fn faults(text: &str) -> Vec<(usize, String)> {
    rules::check(text)
        .into_iter()
        .map(|fault| (fault.line, fault.what))
        .collect()
}

#[test]
fn every_file_here_keeps_to_the_rules() {
    for shelf in ["themes", "ui"] {
        for entry in fs::read_dir(shelf).expect("the folder is there") {
            let path = entry.expect("it can be listed").path();
            if path.extension().is_some_and(|extension| extension == "rs") {
                let text = fs::read_to_string(&path).expect("it can be read");
                assert_eq!(faults(&text), [], "{}", path.display());
            }
        }
    }
}

#[test]
fn what_a_file_draws_with_passes() {
    let text = r#"
//! A theme.

use std::{cell::RefCell, f64::consts::PI};
use std::f64;
use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::canvas::Points};
use yozakura_gallery::{Pixels, color::mix, town::BAY};

thread_local! {
    static LAID: RefCell<Option<Vec<f64>>> = const { RefCell::new(None) };
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tone {
    Lit,
    Dark,
}

/// Faint lines.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(crate) fn sum(values: &[f64]) -> f64 {
    let total = values.iter().sum::<f64>() + f64::consts::PI + PI;
    let range = ..values.len();
    let _ = (range, BAY, yozakura_gallery::town::COLUMN, Points { coords: &[], color: Color::Reset });
    let _ = matches!(Tone::Lit, Tone::Dark) && !values.is_empty();
    let _ = vec![u8::MAX; 2];
    let _ = format!("{total}\n\t{}", Tone::Lit as u8);
    total.max(f64::EPSILON)
}

fn make<T: Default>() -> T {
    T::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds() {
        assert_eq!(super::sum(&[1.0]), 1.0);
    }
}
"#;
    assert_eq!(faults(text), []);
}

#[test]
fn what_reaches_beyond_the_tools_is_named_by_its_line() {
    // What each breaks, written on the third line of a file.
    let cases: [(&str, &str); 40] = [
        ("use std::process::Command;", "std::process"),
        ("fn f() { std::process::exit(0) }", "std::process"),
        ("fn f() { ::std::process::exit(0) }", "from `::`"),
        (
            "fn f() { let _ = ..std::process::exit(0); }",
            "std::process",
        ),
        (
            "fn f() { r#std::fs::read_to_string(\"notes.txt\").ok(); }",
            "std::fs",
        ),
        ("fn f() { core::ptr::null::<u8>(); }", "core::ptr"),
        ("fn f() { std::thread::spawn(|| ()); }", "std::thread"),
        ("fn f() { crossterm::terminal::size().ok(); }", "crossterm"),
        (
            "fn f() { ratatui::crossterm::terminal::size().ok(); }",
            "ratatui::crossterm",
        ),
        ("fn f() { crate::main(); }", "crate::main"),
        ("fn f() { super::FRAME; }", "super::FRAME"),
        (
            "fn f() { <std::io::Stdout as std::io::Write>::flush; }",
            "std::io",
        ),
        ("use ratatui as tui;", "ratatui"),
        ("use ratatui::{self as tui};", "ratatui"),
        ("use std::{self as s};", "std"),
        ("use std::*;", "std::*"),
        ("use ::std::fs;", "from `::`"),
        ("use super::*;", "super"),
        ("fn f() { unsafe {} }", "`unsafe`"),
        ("#[unsafe(no_mangle)] pub fn f() {}", "no_mangle"),
        (
            "#[link_section = \".data\"] static F: fn() = f;",
            "link_section",
        ),
        ("extern \"C\" { fn abs(x: i32) -> i32; }", "`extern`"),
        (
            "const S: &[u8] = include_bytes!(\"picture.png\");",
            "include_bytes!",
        ),
        ("#[doc = include_str!(\"x\")] fn f() {}", "include_str!"),
        (
            "fn f() -> &'static str { env!(\"CARGO_PKG_NAME\") }",
            "env!",
        ),
        ("macro_rules! m { () => {} }", "macro_rules!"),
        ("fn f() { println!(\"x\"); }", "println!"),
        (
            "fn f() { let _ = vec![std::process::id()]; }",
            "std::process",
        ),
        ("mod other;", "mod other;"),
        ("#[path = \"x.rs\"] mod other {}", "path"),
        ("#[derive(serde::Serialize)] struct S;", "derive"),
        ("#[cfg(not(test))] fn f() {}", "cfg"),
        ("#![feature(asm)]", "feature"),
        ("const S: &str = \"\\x1b[1m\";", "\\x1b"),
        ("const S: &str = \"\u{1b}[2J\";", "U+001B"),
        ("// \u{202e} reversed", "U+202E"),
        (
            "use yozakura_gallery::town; fn f() { town::BAY; }",
            "town::BAY",
        ),
        (
            "mod crossterm { pub fn f() { crossterm::terminal::size().ok(); } }",
            "crossterm::terminal",
        ),
        (
            "fn f() { use ratatui::style as crossterm; } fn g() { crossterm::terminal::size(); }",
            "crossterm::terminal",
        ),
        (
            "use yozakura_gallery::color::mix as crossterm; fn f() { crossterm::terminal::size().ok(); }",
            "crossterm::terminal",
        ),
    ];
    for (code, named) in cases {
        let text = format!("//! A theme.\n\n{code}\n\nfn panorama() {{}}\n");
        let found = faults(&text);
        assert!(!found.is_empty(), "nothing found in {code}");
        assert!(
            found.iter().all(|(line, _)| *line == 3),
            "{code}: {found:?}"
        );
        assert!(
            found.iter().any(|(_, what)| what.contains(named)),
            "{code}: {found:?}"
        );
    }
    // A function of that name is no module, so a path from it is no
    // shorter way to the tools.
    let found = faults("fn crossterm() {}\nfn f() { crossterm::terminal::size().ok(); }\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0, 2);
    // Nor is what reads as Rust only in part.
    assert_eq!(faults("fn f() {")[0].0, 1);
}
