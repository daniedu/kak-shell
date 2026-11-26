/*
 * The tray's visible side, the side to reshape when ricing. The bus side
 * (mod.rs) only answers the tray protocol and keeps the state; everything
 * seen or clicked lives here and is free to rebuild however the shell likes.
 *
 * What the bus side hands over, the whole contract:
 *   - Tray::read() for the live state, entries() for the tray programs and
 *     panel for whatever menu is open right now
 *   - request(Request::) to answer a click, Pick/Activate/SecondaryActivate
 *     to reach the program, Show to open its menu, Hide to close this one
 *   - MENU_WINDOW, the window name the bus side closes the menu under
 */

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, RwLock};

use super::{Entry, MenuRow, Panel, Request, Tray, MENU_WINDOW, request};
use crate::theme;

use amane::{
    Button, Color, Column, Horizontal, Image, Key, Layer, LayerWindow, Margin, Padding, Pointer,
    Rectangle, Row, Service, Text, Vertical, Widget, Window, Zone, open_window,
};

/*
 * the pill and menu sizes, the first knobs to touch when ricing; the colors
 * come from the shell's own theme, like everywhere else
 */
const ITEM_SIZE: f32 = 24.0;
const GAP: f32 = 6.0;
const PILL_PAD: f32 = 10.0;
const BAR_HEIGHT: f32 = 36.0;

const MENU_ROW_HEIGHT: f32 = 26.0;
const MENU_SPLIT_HEIGHT: f32 = 9.0;
const MENU_ROW_PAD: f32 = 20.0;
const MENU_PAD: f32 = 8.0;
const MENU_CHAR_WIDTH: f32 = 7.0;
const MENU_MIN_WIDTH: f32 = 180.0;

/*
 * the icons follow the freedesktop icon theme, so an IconName like
 * network-wireless becomes the sharpest file that name has
 */
static FOLDER_CACHE: LazyLock<Vec<PathBuf>> = LazyLock::new(icon_folders);

static LOOKED_UP: LazyLock<RwLock<BTreeMap<String, Option<PathBuf>>>> =
    LazyLock::new(|| RwLock::new(BTreeMap::new()));

fn theme_icon(name: &str) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }

    let mut seen = LOOKED_UP
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    seen.entry(String::from(name))
        .or_insert_with(|| look_up(name))
        .clone()
}

fn look_up(name: &str) -> Option<PathBuf> {
    // some programs hand over their own file instead of a theme name
    if name.starts_with('/') {
        let path = PathBuf::from(name);

        return path.is_file().then_some(path);
    }

    let name = name.strip_prefix("file://").unwrap_or(name);

    for folder in FOLDER_CACHE.iter() {
        for extension in ["svg", "png"] {
            let file = folder.join(format!("{name}.{extension}"));

            if file.is_file() {
                return Some(file);
            }
        }
    }

    None
}

// the user's icon theme first, then everything it inherits, hicolor and pixmaps last
fn icon_folders() -> Vec<PathBuf> {
    let mut folders = Vec::new();

    for root in data_dirs() {
        let roots = root.join("icons");

        for theme in icon_themes(&roots) {
            folders.extend(theme_folders(&roots.join(theme)));
        }

        folders.push(root.join("pixmaps"));
    }

    folders
}

fn data_dirs() -> Vec<PathBuf> {
    let home = env::var("HOME").unwrap_or_default();

    let system =
        env::var("XDG_DATA_DIRS").unwrap_or_else(|_| String::from("/usr/local/share:/usr/share"));

    let mut dirs: Vec<PathBuf> = system
        .split(':')
        .filter(|part| !part.is_empty())
        .map(PathBuf::from)
        .collect();

    dirs.push(PathBuf::from(home).join(".local/share"));

    dirs
}

// the theme gtk-3.0's settings.ini names, then everything it inherits, then hicolor
fn icon_themes(roots: &Path) -> Vec<String> {
    let mut themes = Vec::new();

    if let Some(user) = user_theme() {
        themes.push(user);
    }

    let mut next = 0;

    while next < themes.len() {
        let current = String::clone(&themes[next]);

        next += 1;

        for parent in inherited(&current, roots) {
            if !themes.contains(&parent) {
                themes.push(parent);
            }
        }
    }

    themes.push(String::from("hicolor"));

    themes
}

// a theme lists the themes it inherits from in its index.theme, nearest first
fn inherited(theme: &str, roots: &Path) -> Vec<String> {
    let Ok(index) = fs::read_to_string(roots.join(theme).join("index.theme")) else {
        return Vec::new();
    };

    for line in index.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };

        if key.trim() != "Inherits" {
            continue;
        }

        return value
            .split(',')
            .map(str::trim)
            .filter(|parent| !parent.is_empty())
            .map(String::from)
            .collect();
    }

    Vec::new()
}

// the theme's own root for loose icons, every size directory of it too
fn theme_folders(theme: &Path) -> Vec<PathBuf> {
    let mut folders = vec![theme.to_path_buf()];

    if let Ok(entries) = fs::read_dir(theme) {
        folders.extend(
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|folder| folder.is_dir()),
        );
    }

    folders
}

// the gtk theme, or the one gnome keeps in dconf when the settings file is silent
fn user_theme() -> Option<String> {
    let config = match env::var("XDG_CONFIG_HOME") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(env::var("HOME").ok()?).join(".config"),
    };

    let settings = fs::read_to_string(config.join("gtk-3.0/settings.ini")).ok()?;

    let theme = settings.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;

        (key.trim() == "gtk-icon-theme-name").then(|| value.trim().to_string())
    })?;

    if theme.is_empty() { None } else { Some(theme) }
}

// the bar window, a pill at the top right like waybar
pub fn view() -> LayerWindow {
    let tray = Tray::read();

    let icons: Vec<Box<dyn Widget>> = visible_icons(&tray)
        .map(|entry| Box::new(item_button(entry)) as Box<dyn Widget>)
        .collect();

    if icons.is_empty() {
        return LayerWindow::new().width(1.0).height(1.0).visible(false);
    }

    let count = icons.len() as f32;

    let pill_width = count * ITEM_SIZE + (count - 1.0).max(0.0) * GAP + PILL_PAD * 2.0;

    LayerWindow::new()
        .width(pill_width)
        .height(BAR_HEIGHT)
        .anchor_vertical(Vertical::Top)
        .anchor_horizontal(Horizontal::Right)
        .layer(Layer::Top)
        .space(Zone::Ignore)
        .margin(Margin {
            top: 8,
            right: 12,
            bottom: 0,
            left: 0,
        })
        .child(
            Rectangle::new()
                .width(pill_width)
                .height(BAR_HEIGHT)
                .radius(12.0)
                .fill(theme::SURFACE)
                .border(1.0, theme::BG)
                .align_child(amane::Center, amane::Center)
                .child(Row::new(icons).gap(GAP)),
        )
}

fn visible_icons(tray: &Tray) -> impl Iterator<Item = &Entry> {
    tray.entries()
        .iter()
        // a program the user keeps away shows up only in the ipc answers
        .filter(|entry| !tray.hidden.contains(&entry.owner))
        .filter(|entry| entry.status != "Passive")
}

fn item_button(entry: &Entry) -> Rectangle {
    let entry = entry.clone();

    let name = entry.icon.clone();
    let title = entry.label();

    let shown = match theme_icon(&name) {
        Some(file) => Rectangle::new()
            .width(16.0)
            .height(16.0)
            .fill(Image::contain(file).thumbnail(18, 18)),

        None => Rectangle::new()
            .width(16.0)
            .height(16.0)
            .fill(Color::TRANSPARENT)
            .align_child(amane::Center, amane::Center)
            .child(
                Text::new(title)
                    .size(13.0)
                    .color(theme::TEXT)
                    .weight(amane::Weight::Regular),
            ),
    };

    // the watch thread takes the bus calls, so the click itself never waits
    let click = move |button: Button| match button {
        // an item that prefers its own menu opens it as if it were asked to
        Button::Left if entry.is_menu => request(Request::Show(entry.clone())),

        button => request(match button {
            Button::Left => Request::Activate(entry.clone()),
            Button::Middle => Request::SecondaryActivate(entry.clone()),
            // right clicks ask items for their menus the way they expect
            Button::Right => Request::Show(entry.clone()),
        }),
    };

    Rectangle::new()
        .width(ITEM_SIZE)
        .height(ITEM_SIZE)
        .fill(Color::TRANSPARENT)
        .align_child(amane::Center, amane::Center)
        .cursor(Pointer)
        .on_click(click)
        .child(shown)
}

// the bus side filled the panel in and asks for its window here
pub(super) fn open_menu() {
    open_window(MENU_WINDOW, menu_view);
}

// the open menu, a plain window the menu thread fills in before asking for it
fn menu_view() -> Window {
    let tray = Tray::read();

    let Some(panel) = &tray.panel else {
        // the menu closed as the window was still on its way open
        return Window::new().title(MENU_WINDOW).size(1.0, 1.0);
    };

    let broadest = panel
        .rows
        .iter()
        .map(|row| row.label.chars().count())
        .max()
        .unwrap_or(0) as f32;

    let width = (broadest * MENU_CHAR_WIDTH + MENU_ROW_PAD * 2.0).max(MENU_MIN_WIDTH);

    let height: f32 = panel
        .rows
        .iter()
        .map(|row| if row.separator { MENU_SPLIT_HEIGHT } else { MENU_ROW_HEIGHT })
        .sum::<f32>()
        + MENU_PAD * 2.0;

    let rows: Vec<Box<dyn Widget>> = panel
        .rows
        .iter()
        .map(|row| Box::new(menu_row(row, panel, width)) as Box<dyn Widget>)
        .collect();

    Window::new()
        .title(MENU_WINDOW)
        .size(width, height)
        .resizable(false)
        .on_key(|key| {
            // the keyboard's way out is the same as the mouse's
            if key == Key::Escape {
                request(Request::Hide);
            }
        })
        .child(
            Rectangle::new()
                .width(width)
                .height(height)
                .radius(8.0)
                .fill(theme::SURFACE)
                .border(1.0, theme::BG)
                .align_child(amane::Center, amane::Center)
                .child(Column::new(rows).gap(0.0)),
        )
}

fn menu_row(row: &MenuRow, panel: &Panel, width: f32) -> Rectangle {
    if row.separator {
        return Rectangle::new()
            .width(width)
            .height(MENU_SPLIT_HEIGHT)
            .fill(Color::TRANSPARENT)
            .align_child(amane::Center, amane::Center)
            .child(
                Rectangle::new()
                    .width(width - MENU_ROW_PAD)
                    .height(1.0)
                    .fill(theme::BG),
            );
    }

    let panel = panel.clone();
    let id = row.id;

    let choice = Rectangle::new()
        .width(width)
        .height(MENU_ROW_HEIGHT)
        .fill(Color::TRANSPARENT)
        .align_child(amane::Start, amane::Center)
        .padding(Padding {
            top: 0.0,
            right: MENU_ROW_PAD,
            bottom: 0.0,
            left: MENU_ROW_PAD,
        })
        .child(
            Text::new(&row.label)
                .size(13.0)
                .color(theme::TEXT)
                .weight(amane::Weight::Regular),
        );

    // a choice turned off by the item answers nothing
    if !row.enabled {
        return choice;
    }

    choice
        .cursor(Pointer)
        .on_click(move |button| {
            if button == Button::Left {
                request(Request::Pick(panel.clone(), id));
            }
        })
}
