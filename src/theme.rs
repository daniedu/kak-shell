use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::LazyLock;

use amane::Color;

pub struct Theme {
    pub bg: Color,
    pub surface: Color,
    pub text: Color,
    pub text_muted: Color,
}

static THEME: LazyLock<Theme> = LazyLock::new(load);

pub fn get() -> &'static Theme {
    &THEME
}

fn load() -> Theme {
    let values = theme_file()
        .and_then(|path| fs::read_to_string(path).ok())
        .map(|contents| {
            contents
                .lines()
                .filter_map(|line| line.split_once('='))
                .map(|(key, value)| (key.trim().to_string(), value.trim().to_string()))
                .collect::<BTreeMap<_, _>>()
        })
        .unwrap_or_default();

    Theme {
        bg: color(&values, "base00", "#1c1c1c"),
        surface: color(&values, "base01", "#2d2d2d"),
        text_muted: color(&values, "base04", "#d0c8c0"),
        text: color(&values, "base05", "#ecd1d1"),
    }
}

fn color(values: &BTreeMap<String, String>, name: &str, fallback: &str) -> Color {
    Color::from(values.get(name).map(String::as_str).unwrap_or(fallback))
}

fn theme_file() -> Option<PathBuf> {
    if let Some(path) = env::var_os("AMANE_THEME_FILE") {
        return Some(PathBuf::from(path));
    }

    let config_home = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;

    Some(config_home.join("amane/theme"))
}
