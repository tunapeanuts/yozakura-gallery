//! `yozakura-gallery --new NAME`: a theme to start from, written to
//! `themes/NAME.rs` in the gallery's folder: the lake at dawn that
//! `docs/making-themes.md` begins with.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::catalog::{Entry, Shelf};

/// The lake at dawn, as `docs/making-themes.md` gives it.
pub(crate) const LAKE: &str = r#"//! A lake at dawn under a sky going from blue to gold. Mist drifts over
//! the water, and nothing blinks.

use yozakura_gallery::{
    Pixels,
    color::{mix, rgb},
    noise::noise2,
    shape::smoothstep,
};

/// What the gallery finds it by.
const TAGS: [&str; 3] = ["dawn", "lake", "mist"];

/// The scene: `width` pixels across and `rows` down, its horizon `horizon`
/// pixels down, at `seconds` on the clock.
fn panorama(width: u16, rows: u16, horizon: u16, seconds: f64) -> Pixels {
    let horizon = f64::from(horizon.max(1));
    Pixels::from_fn(width, rows, |x, row| {
        // The middle of the pixel, so that shapes sit evenly on it.
        let (x, y) = (f64::from(x) + 0.5, f64::from(row) + 0.5);
        // Nearest first: the water below the horizon, with mist over it.
        if y > horizon {
            let mist = smoothstep(0.5, 0.8, noise2(x / 20.0 + seconds * 0.03, y / 4.0, 1));
            return mix(rgb(40, 52, 70), rgb(170, 176, 184), (0.4 * mist) as f32);
        }
        // Then the sky, blue at the top and gold at the horizon.
        mix(rgb(70, 90, 140), rgb(240, 190, 140), (y / horizon) as f32)
    })
}
"#;

/// Writes the lake at dawn to `NAME.rs` in `themes`, the gallery's
/// `themes/`, and gives where.
pub(crate) fn write(name: &str, themes: &Path) -> Result<PathBuf, String> {
    let fit = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    if name.is_empty() || !name.chars().all(fit) || name.starts_with('-') {
        return Err(format!(
            "name it in lower-case letters, digits and hyphens, like lake-at-dawn, not `{name}`"
        ));
    }
    if !themes.is_dir() {
        return Err(format!(
            "there is no {} here; run it in the gallery's folder",
            themes.display()
        ));
    }
    let path = themes.join(format!("{name}.rs"));
    if path.exists()
        || Entry::on(Shelf::Themes)
            .iter()
            .any(|entry| entry.name() == name)
    {
        return Err(format!("there is a theme named {name} already"));
    }
    let written = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .and_then(|mut file| io::Write::write_all(&mut file, LAKE.as_bytes()));
    written.map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use std::env;

    use super::*;

    #[test]
    fn the_lake_is_the_one_the_guide_begins_with_and_keeps_to_the_rules() {
        // Checked out on Windows, the guide's lines may end in CR LF, where
        // the lake's, written here, end in LF alone.
        let guide = include_str!("../../../docs/making-themes.md").replace("\r\n", "\n");
        assert!(guide.contains(&format!("```rust\n{LAKE}```")));
        let faults: Vec<_> = crate::rules::check(LAKE)
            .into_iter()
            .map(|fault| (fault.line, fault.what))
            .collect();
        assert_eq!(faults, []);
    }

    #[test]
    fn a_new_theme_is_written_once_with_a_name_that_fits() {
        let root = env::temp_dir().join(format!("yozakura-gallery-new-{}", std::process::id()));
        let themes = root.join("themes");
        let _ = fs::remove_dir_all(&root);
        assert!(
            write("lake-at-dawn", &themes)
                .unwrap_err()
                .contains("gallery's folder")
        );
        fs::create_dir_all(&themes).unwrap();
        let path = write("lake-at-dawn", &themes).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), LAKE);
        assert!(
            write("lake-at-dawn", &themes)
                .unwrap_err()
                .contains("already")
        );
        assert!(write("kiyomizu", &themes).unwrap_err().contains("already"));
        for name in ["Lake", "lake at dawn", "../lake", "", "-lake"] {
            assert!(
                write(name, &themes).unwrap_err().contains("lower-case"),
                "{name}"
            );
        }
        let _ = fs::remove_dir_all(root);
    }
}
