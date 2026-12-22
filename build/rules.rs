//! What a theme or ui file may use. A file draws with the tools alone:
//! ratatui's drawing modules, this crate, and the modules of `std` that
//! only compute, which is all notrium builds a file with. It is one file,
//! and keeps to the macros and attributes the files here use.
//!
//! `build.rs` checks every file in `themes/` and `ui/` with [`check`]
//! before anything is built, and `tests/rules.rs` checks the rules.

use proc_macro2::{Delimiter, Group, Ident, Literal, Spacing, TokenTree};

/// Something a file uses that it may not, and the line it is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub line: usize,
    pub what: String,
}

/// The modules of `std` a file may use.
const STD: [&str; 23] = [
    "array",
    "borrow",
    "boxed",
    "cell",
    "char",
    "cmp",
    "collections",
    "convert",
    "default",
    "f32",
    "f64",
    "fmt",
    "hash",
    "iter",
    "marker",
    "mem",
    "num",
    "ops",
    "option",
    "rc",
    "result",
    "slice",
    "str",
];

/// The modules of ratatui a file may use: those it draws with.
const RATATUI: [&str; 6] = ["buffer", "layout", "style", "symbols", "text", "widgets"];

/// The macros a file may use.
const MACROS: [&str; 16] = [
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "format",
    "matches",
    "panic",
    "thread_local",
    "todo",
    "unimplemented",
    "unreachable",
    "vec",
    "write",
    "writeln",
];

/// The traits a file may derive.
const DERIVES: [&str; 9] = [
    "Clone",
    "Copy",
    "Debug",
    "Default",
    "Eq",
    "Hash",
    "Ord",
    "PartialEq",
    "PartialOrd",
];

/// The primitive types, which a path may begin with.
const PRIMITIVES: [&str; 17] = [
    "bool", "char", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "str", "u8", "u16",
    "u32", "u64", "u128", "usize",
];

/// Words that come before a path but never begin one.
const KEYWORDS: [&str; 30] = [
    "as", "async", "await", "break", "const", "continue", "dyn", "else", "enum", "false", "fn",
    "for", "if", "impl", "in", "let", "loop", "match", "move", "mut", "pub", "ref", "return",
    "static", "struct", "trait", "true", "type", "where", "while",
];

/// Everything in `text` that a theme or ui file may not use, by line.
pub fn check(text: &str) -> Vec<Fault> {
    let mut faults = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if let Some(c) = line.chars().find(|&c| unseen(c) && c != '\t') {
            faults.push(Fault {
                line: index + 1,
                what: format!("the character U+{:04X}, which does not show", u32::from(c)),
            });
        }
    }
    let tokens: Vec<TokenTree> = match text.parse::<proc_macro2::TokenStream>() {
        Ok(tokens) => tokens.into_iter().collect(),
        Err(error) => {
            faults.push(Fault {
                line: error.span().start().line,
                what: format!("it does not read as Rust: {error}"),
            });
            return faults;
        }
    };
    walk(&tokens, 0, true, &mut faults);
    faults.sort_by_key(|fault| fault.line);
    faults
}

/// Whether `c` is a control character, or one that does not show or that
/// turns the text around it.
fn unseen(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}'
        )
}

/// One path that a `use` brings in.
struct Import {
    /// Its segments, without a `self` at the end.
    path: Vec<String>,
    /// Whether it ends in `*`.
    glob: bool,
    /// Whether it begins with `::`.
    leading: bool,
    line: usize,
}

/// Checks `tokens`, `depth` modules down from the file's own. Outside
/// the code itself, as in an attribute, only words, macros and
/// literals are checked.
fn walk(tokens: &[TokenTree], depth: usize, code: bool, faults: &mut Vec<Fault>) {
    let mut i = 0;
    while i < tokens.len() {
        match &tokens[i] {
            TokenTree::Ident(ident) => {
                let word = ident.to_string();
                if matches!(word.as_str(), "unsafe" | "extern" | "macro") {
                    fault(
                        faults,
                        line(ident),
                        format!("`{word}`, which a file has no use for"),
                    );
                }
                if code && word == "use" {
                    let end = statement_end(tokens, i + 1);
                    let mut imports = Vec::new();
                    import(&tokens[i + 1..end], &[], line(ident), &mut imports);
                    for import in &imports {
                        if let Some(what) = import_fault(import, depth) {
                            fault(faults, import.line, what);
                        }
                    }
                    i = end + 1;
                    continue;
                }
                if code && word == "mod" {
                    match (tokens.get(i + 1), tokens.get(i + 2)) {
                        (Some(TokenTree::Ident(_)), Some(TokenTree::Group(body))) => {
                            walk(&trees(body), depth + 1, true, faults);
                            i += 3;
                            continue;
                        }
                        (Some(TokenTree::Ident(name)), _) => fault(
                            faults,
                            line(ident),
                            format!("`mod {name};`, which brings in another file"),
                        ),
                        _ => {}
                    }
                }
                if is_macro(tokens, i) && !MACROS.contains(&plain(ident).as_str()) {
                    fault(
                        faults,
                        line(ident),
                        format!("the macro `{}!`", plain(ident)),
                    );
                }
                if code
                    && is_separator(tokens, i + 1)
                    && !after_separator(tokens, i)
                    && !is_method(tokens, i)
                    && !KEYWORDS.contains(&word.as_str())
                {
                    let second = match tokens.get(i + 3) {
                        Some(TokenTree::Ident(next)) => Some(plain(next)),
                        _ => None,
                    };
                    if !may_begin(&plain(ident), second.as_deref(), depth) {
                        fault(
                            faults,
                            line(ident),
                            outside(&plain(ident), second.as_deref()),
                        );
                    }
                }
            }
            TokenTree::Punct(punct) => match punct.as_char() {
                '$' => fault(
                    faults,
                    punct.span().start().line,
                    "`$`, which a file has no use for".to_owned(),
                ),
                '#' => {
                    let inner = matches!(
                        tokens.get(i + 1),
                        Some(TokenTree::Punct(bang)) if bang.as_char() == '!'
                    );
                    let at = i + 1 + usize::from(inner);
                    if let Some(TokenTree::Group(attribute)) = tokens.get(at)
                        && attribute.delimiter() == Delimiter::Bracket
                    {
                        if let Some(what) = attribute_fault(attribute) {
                            fault(faults, attribute.span().start().line, what);
                        }
                        let inside = trees(attribute);
                        walk(inside.get(1..).unwrap_or_default(), depth, false, faults);
                        i = at + 1;
                        continue;
                    }
                }
                ':' if code && is_separator(tokens, i) && begins_path(tokens, i) => {
                    fault(
                        faults,
                        punct.span().start().line,
                        "a path from `::`".to_owned(),
                    );
                    i += 2;
                    continue;
                }
                _ => {}
            },
            TokenTree::Literal(literal) => {
                if let Some(escape) = unseen_escape(literal) {
                    fault(
                        faults,
                        literal.span().start().line,
                        format!("the escape `{escape}`, a character that does not show"),
                    );
                }
            }
            TokenTree::Group(group) => walk(&trees(group), depth, code, faults),
        }
        i += 1;
    }
}

/// Whether a path may begin with `root` and then `second`, `depth`
/// modules down from the file's own.
fn may_begin(root: &str, second: Option<&str>, depth: usize) -> bool {
    match root {
        "std" => second.is_some_and(|second| STD.contains(&second)),
        "ratatui" => second.is_some_and(|second| RATATUI.contains(&second)),
        "yozakura_gallery" | "self" | "Self" => true,
        "super" => depth > 0 && second != Some("super"),
        // A type, a trait, an enum or one of its variants: the crates a
        // path could reach are all named in lower case.
        _ if root.starts_with(char::is_uppercase) => true,
        _ => PRIMITIVES.contains(&root),
    }
}

/// What is wrong with what a `use` brings in, if anything.
fn import_fault(import: &Import, depth: usize) -> Option<String> {
    if import.leading {
        return Some("a path from `::`".to_owned());
    }
    let root = import.path.first()?;
    let second = import.path.get(1).map(String::as_str);
    let crate_itself = matches!(root.as_str(), "std" | "ratatui") && second.is_none();
    if crate_itself || !may_begin(root, second, depth) {
        let shown = if import.glob && second.is_none() {
            format!("{root}::*")
        } else {
            import.path.join("::")
        };
        return Some(outside_path(&shown));
    }
    None
}

/// The message for a path that begins outside what a file may use.
fn outside(root: &str, second: Option<&str>) -> String {
    match second {
        Some(second) => outside_path(&format!("{root}::{second}")),
        None => outside_path(root),
    }
}

fn outside_path(path: &str) -> String {
    format!("`{path}`, which is not among the tools a file draws with")
}

fn fault(faults: &mut Vec<Fault>, line: usize, what: String) {
    faults.push(Fault { line, what });
}

/// The tokens of a group.
fn trees(group: &Group) -> Vec<TokenTree> {
    group.stream().into_iter().collect()
}

/// The line an identifier is on.
fn line(ident: &Ident) -> usize {
    ident.span().start().line
}

/// An identifier as written, without the `r#` of a raw one.
fn plain(ident: &Ident) -> String {
    let word = ident.to_string();
    word.strip_prefix("r#").map(str::to_owned).unwrap_or(word)
}

/// Whether `tokens[i]` and the next are `::`.
fn is_separator(tokens: &[TokenTree], i: usize) -> bool {
    matches!(
        (tokens.get(i), tokens.get(i + 1)),
        (Some(TokenTree::Punct(a)), Some(TokenTree::Punct(b)))
            if a.as_char() == ':' && a.spacing() == Spacing::Joint && b.as_char() == ':'
    )
}

/// Whether `tokens[i]` follows a `::`, inside a path.
fn after_separator(tokens: &[TokenTree], i: usize) -> bool {
    i >= 2 && is_separator(tokens, i - 2)
}

/// Whether the `::` at `tokens[i]` begins a path, as nothing before it
/// carries one on.
fn begins_path(tokens: &[TokenTree], i: usize) -> bool {
    match i.checked_sub(1).and_then(|before| tokens.get(before)) {
        Some(TokenTree::Ident(word)) => KEYWORDS.contains(&word.to_string().as_str()),
        Some(TokenTree::Punct(punct)) => punct.as_char() != '>',
        Some(TokenTree::Group(_)) => false,
        _ => true,
    }
}

/// Whether `tokens[i]` is a method given its types, as `.sum::<f64>()`.
fn is_method(tokens: &[TokenTree], i: usize) -> bool {
    let dot = |at: usize| matches!(tokens.get(at), Some(TokenTree::Punct(p)) if p.as_char() == '.');
    let ranged = i >= 2 && dot(i - 2);
    i >= 1
        && dot(i - 1)
        && !ranged
        && matches!(tokens.get(i + 3), Some(TokenTree::Punct(p)) if p.as_char() == '<')
}

/// Whether `tokens[i]` names a macro called there.
fn is_macro(tokens: &[TokenTree], i: usize) -> bool {
    let TokenTree::Ident(word) = &tokens[i] else {
        return false;
    };
    !KEYWORDS.contains(&word.to_string().as_str())
        && matches!(tokens.get(i + 1), Some(TokenTree::Punct(bang)) if bang.as_char() == '!')
        && matches!(
            tokens.get(i + 2),
            Some(TokenTree::Group(_) | TokenTree::Ident(_))
        )
}

/// Where the statement from `tokens[from]` ends: at its `;`.
fn statement_end(tokens: &[TokenTree], from: usize) -> usize {
    (from..tokens.len())
        .find(|&i| matches!(&tokens[i], TokenTree::Punct(p) if p.as_char() == ';'))
        .unwrap_or(tokens.len())
}

/// Reads the paths a `use` brings in, from the tokens between `use` and
/// its `;`, each after `prefix`.
fn import(tokens: &[TokenTree], prefix: &[String], line: usize, imports: &mut Vec<Import>) {
    let mut path = prefix.to_vec();
    let leading = is_separator(tokens, 0);
    let mut i = if leading { 2 } else { 0 };
    while let Some(token) = tokens.get(i) {
        match token {
            TokenTree::Ident(ident) => {
                let segment = plain(ident);
                i += 1;
                if is_separator(tokens, i) {
                    path.push(segment);
                    i += 2;
                    continue;
                }
                if segment != "self" {
                    path.push(segment);
                }
                imports.push(Import {
                    path,
                    glob: false,
                    leading,
                    line,
                });
                return;
            }
            TokenTree::Punct(star) if star.as_char() == '*' => {
                imports.push(Import {
                    path,
                    glob: true,
                    leading,
                    line,
                });
                return;
            }
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                let inside = trees(group);
                for part in inside.split(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == ','))
                {
                    if !part.is_empty() {
                        import(part, &path, line, imports);
                    }
                }
                return;
            }
            _ => i += 1,
        }
    }
}

/// What is wrong with an attribute, if anything: a file may use the
/// attributes for documents, lints, tests, derives of the standard traits
/// and `inline`.
fn attribute_fault(attribute: &Group) -> Option<String> {
    let inside = trees(attribute);
    let Some(TokenTree::Ident(name)) = inside.first() else {
        return Some(format!("the attribute `#[{}]`", attribute.stream()));
    };
    let args = &inside[1..];
    let group_text = |args: &[TokenTree]| match args {
        [TokenTree::Group(group)] => Some(group.stream().to_string()),
        _ => None,
    };
    let fine = match name.to_string().as_str() {
        "doc" | "allow" | "expect" | "warn" | "deny" | "forbid" | "must_use" => true,
        "test" => args.is_empty(),
        "inline" => {
            args.is_empty() || matches!(group_text(args).as_deref(), Some("always" | "never"))
        }
        "cfg" => group_text(args).as_deref() == Some("test"),
        "derive" => match args {
            [TokenTree::Group(group)] => trees(group).iter().all(|t| match t {
                TokenTree::Ident(derive) => DERIVES.contains(&derive.to_string().as_str()),
                TokenTree::Punct(comma) => comma.as_char() == ',',
                _ => false,
            }),
            _ => false,
        },
        "rustfmt" => attribute.stream().to_string() == "rustfmt :: skip",
        _ => false,
    };
    (!fine).then(|| format!("the attribute `#[{}]`", attribute.stream()))
}

/// The escape in a string or character literal that makes a character
/// that does not show, if there is one. A new line and a tab show.
fn unseen_escape(literal: &Literal) -> Option<String> {
    let text = literal.to_string();
    let body = text.trim_start_matches(['b', 'c']);
    if body.starts_with('r') || !(body.starts_with('"') || body.starts_with('\'')) {
        return None;
    }
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            continue;
        }
        let shown = match chars.next() {
            Some('x') => {
                let hex: String = chars.by_ref().take(2).collect();
                let value = u32::from_str_radix(&hex, 16).ok();
                (format!("\\x{hex}"), value)
            }
            Some('u') => {
                let inner: String = chars.by_ref().take_while(|&c| c != '}').collect();
                let digits: String = inner.chars().filter(|c| c.is_ascii_hexdigit()).collect();
                (
                    format!("\\u{inner}}}"),
                    u32::from_str_radix(&digits, 16).ok(),
                )
            }
            Some('0') => ("\\0".to_owned(), Some(0)),
            Some('r') => ("\\r".to_owned(), Some(u32::from('\r'))),
            _ => continue,
        };
        if let (escape, Some(value)) = shown
            && char::from_u32(value).is_some_and(|c| unseen(c) && c != '\n' && c != '\t')
        {
            return Some(escape);
        }
    }
    None
}
