mod ui;

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::sync::{LazyLock, Mutex};
use std::thread;

use amane::{Argument, Bus, Rectangle, Service, Value, Widget};

/*
 * The tray from the old tray_implementation.rs, rebuilt on amane's Bus so the
 * shell itself never imports zbus (the amane CLI regenerates this crate's
 * Cargo.toml from its template, which only carries the amane dependency).
 *
 * This shell answers as org.kde.StatusNotifierWatcher, the service tray
 * programs like nm-applet and the KDE apps call at startup. They then serve
 * their own StatusNotifierItem interface on the session bus, which the view
 * reads through the same bus. A leaving program drops its icon through
 * NameOwnerChanged, live icon changes arrive as PropertiesChanged, and a
 * click sends the item its own Activate call.
 *
 * Items with a menu tree serve it through com.canonical.dbusmenu on another
 * object path of their service. Its layout is read on the click itself, and
 * drawn into a normal window the way any settings app would be.
 *
 * Everything seen on screen lives in ui.rs, the side to reshape when ricing;
 * this side only answers the bus, keeps the state, and holds the doors open.
 */

const WATCHER_PATH: &str = "/StatusNotifierWatcher";
const WATCHER: &str = "org.kde.StatusNotifierWatcher";
const ITEM: &str = "org.kde.StatusNotifierItem";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const BUS_DESTINATION: &str = "org.freedesktop.DBus";
const BUS_PATH: &str = "/org/freedesktop/DBus";

const MENU_INTERFACE: &str = "com.canonical.dbusmenu";

// one tray program, one entry
#[derive(Clone)]
pub struct Entry {
    // the name the program registered as, like org.kde.app or :1.42
    pub service: String,

    // where on that program its item interface sits
    pub path: String,

    // the sender's unique name, so a program that leaves loses its icon
    pub owner: String,

    pub title: String,
    pub icon: String,
    pub status: String,

    // whether the item would rather build its menu itself than send one over
    pub is_menu: bool,
}

impl Entry {
    // how both the spec and the view say the item, name plus path
    pub fn id(&self) -> String {
        format!("{}{}", self.service, self.path)
    }

    // the letter shown when a program gives no icon file at all
    fn label(&self) -> String {
        let name = if self.title.is_empty() {
            &self.service
        } else {
            &self.title
        };

        name.split('.')
            .next_back()
            .unwrap_or(name)
            .chars()
            .take(1)
            .collect()
    }
}

// the menu one tray item has open right now
#[derive(Clone)]
struct Panel {
    // the item's service, the same place its clicks go
    service: String,
    path: String,

    // so a leaving program can be told from the menu it left open
    owner: String,

    // where the menu interface itself sits, since its calls go there
    menu_path: String,
    rows: Vec<MenuRow>,
}

// one row of an open menu
#[derive(Clone)]
struct MenuRow {
    id: i32,
    label: String,
    // a separation line, not a choice
    separator: bool,
    enabled: bool,
}

// one click's worth of work, saved for the watch thread so the view never
// waits for d-bus
enum Request {
    Show(Entry),
    Activate(Entry),
    SecondaryActivate(Entry),
    Pick(Panel, i32),
}

static REQUESTS: LazyLock<Mutex<Option<mpsc::Sender<Request>>>> =
    LazyLock::new(|| Mutex::new(None));

fn request(request: Request) {
    let sender = REQUESTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    let Some(sender) = sender.as_ref() else {
        return;
    };

    // no receiver only means listen has not started, nothing has to send yet
    let _ = sender.send(request);
}

// the views read through Tray::read(), the watcher threads write through Tray::write()
pub struct Tray {
    entries: Vec<Entry>,
    hosts: Vec<String>,
    panel: Option<Panel>,

    // the owners the pill keeps quiet about, kept back from every restart
    hidden: Vec<String>,
}

impl Tray {
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }
}

pub(crate) fn popup_items() -> (Vec<Box<dyn Widget>>, f32) {
    ui::popup_items()
}

pub(crate) fn popup_bar(icons: Vec<Box<dyn Widget>>, width: f32) -> Rectangle {
    ui::popup_bar(icons, width)
}

pub(crate) fn menu_popup() -> Option<(Rectangle, f32, f32)> {
    ui::menu_popup()
}

impl Service for Tray {
    fn new() -> Self {
        Self {
            entries: Vec::new(),
            hosts: Vec::new(),
            panel: None,
            hidden: Vec::new(),
        }
    }

    fn listen() {
        // keep-away state reads first, so the first view already has it
        Tray::write().hidden = load_hidden();

        let bus = Bus::session();

        // watch first, then take the name, so the first calls are not missed
        let watcher_calls = bus.methods(WATCHER_PATH, WATCHER);
        let property_calls = bus.methods(WATCHER_PATH, PROPERTIES);
        let property_changes = bus.signals(PROPERTIES, "PropertiesChanged");
        let name_changes = bus.signals(BUS_DESTINATION, "NameOwnerChanged");

        if !bus.own(WATCHER) {
            // another tray host holds the name, so this shell shows no icons
            return;
        }

        /*
         * this shell is the host that shows the icons, so it says so itself:
         * the announce below is the very wake-up tray programs like nm-applet
         * and blueman sit on at session start
         */
        if remember_host(String::from("amane")) {
            announce_host(&bus);
        }

        // clicks ask this thread for every bus call, so the view never waits
        let (sender, receiver) = mpsc::channel();

        *REQUESTS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(sender);

        thread::spawn(move || menu_loop(receiver));

        thread::spawn(move || {
            for method in property_calls {
                answer_properties(method);
            }
        });

        thread::spawn(move || {
            for signal in property_changes {
                apply_change(signal);
            }
        });

        thread::spawn(move || {
            for signal in name_changes {
                drop_leaving(signal);
            }
        });

        for method in watcher_calls {
            answer_call(&bus, method);
        }
    }
}

// RegisterStatusNotifierItem and RegisterStatusNotifierHost are the two calls that start a tray program's life
fn answer_call(bus: &Bus, method: amane::Method) {
    let arguments = method.arguments();

    match method.name() {
        "RegisterStatusNotifierItem" => match registered_item(bus, arguments, None) {
            Some(entry) => {
                if remember(entry.clone()) {
                    announce(bus, "StatusNotifierItemRegistered", &entry.id());
                }

                method.reply(&[]);
            }

            None => method.reply(&[]),
        },

        "RegisterStatusNotifierHost" => {
            let host = arguments
                .first()
                .map(Value::text)
                .unwrap_or_default()
                .to_string();

            if !host.is_empty() && remember_host(host.clone()) {
                // tray programs re-register when a host appears, like the KDE watcher
                announce_host(bus);
            }

            method.reply(&[]);
        }

        // anything else answers empty, so the caller is never left hanging
        _ => method.reply(&[]),
    }
}

// where an item lives: its service, then its path; a program registers with
// its bus name, an object path, or both together
fn registration(arguments: &[Value], sender: Option<&str>) -> Option<(String, String)> {
    let requested = arguments.first().map(Value::text).unwrap_or_default();

    if requested.is_empty() {
        return None;
    }

    let (service, path) = match requested.split_once('/') {
        // ":1.42/StatusNotifierItem" and "org.kde.app/StatusNotifierItem"
        Some((name, rest)) if !requested.starts_with('/') => {
            (String::from(name), format!("/{rest}"))
        }

        // a bus name by itself walks away with the standard item path
        None => (String::from(requested), String::from("/StatusNotifierItem")),

        // a path with no name means the sender itself is the item, like libayatana does
        _ => (String::from(sender?), String::from(requested)),
    };

    if !(service.starts_with(':') || service.contains('.')) {
        return None;
    }

    Some((service, path))
}

// a well-known bus name hides a unique sender behind it; finding it, so a
// program that later leaves is noticed even though it registered under its name
fn owner_of(bus: &Bus, name: &str) -> Option<String> {
    if name.starts_with(':') {
        return Some(String::from(name));
    }

    let owner = bus.call(
        BUS_DESTINATION,
        BUS_PATH,
        BUS_DESTINATION,
        "GetNameOwner",
        &[Argument::Text(String::from(name))],
    );

    match owner {
        Value::Text(owner) if !owner.is_empty() => Some(owner),
        _ => None,
    }
}

fn item_text(bus: &Bus, service: &str, path: &str, name: &str) -> String {
    let value = bus.property(service, path, ITEM, name);

    match value {
        Value::Text(text) => text,
        _ => String::new(),
    }
}

fn item_bool(bus: &Bus, service: &str, path: &str, name: &str) -> bool {
    let value = bus.property(service, path, ITEM, name);

    match value {
        Value::Bool(bool) => bool,
        _ => false,
    }
}

fn registered_item(bus: &Bus, arguments: &[Value], sender: Option<String>) -> Option<Entry> {
    let (service, path) = registration(arguments, sender.as_deref())?;
    let owner = owner_of(bus, &service)?;

    let title = item_text(bus, &service, &path, "Title");
    let icon = item_text(bus, &service, &path, "IconName");
    let status = item_text(bus, &service, &path, "Status");
    let is_menu = item_bool(bus, &service, &path, "ItemIsMenu");

    Some(Entry {
        service,
        path,
        owner,
        title,
        icon,
        status,
        is_menu,
    })
}

// puts the entry in, or refreshes it, and says whether the view changed
fn remember(entry: Entry) -> bool {
    let mut tray = Tray::write();

    let id = entry.id();

    tray.entries.retain(|kept| kept.id() != id);
    tray.entries.push(entry);

    true
}

fn remember_host(host: String) -> bool {
    let mut tray = Tray::write();

    let fresh = !tray.hosts.contains(&host);

    if fresh {
        tray.hosts.push(host);
    }

    fresh
}

// announces an event the tray programs wait for; the host one is the wake-up
// that makes them (re)register at session start
fn announce(bus: &Bus, event: &'static str, id: &str) {
    bus.emit(
        WATCHER_PATH,
        WATCHER,
        event,
        &[Argument::Text(String::from(id))],
    );
}

// the "a tray is up" half, the one nm-applet and blueman sit on
fn announce_host(bus: &Bus) {
    announce(bus, "StatusNotifierHostRegistered", "amane");
}

// what this watcher answers of its own properties, name by name
fn watcher_property(name: &str, tray: &Tray) -> Option<Argument> {
    match name {
        "RegisteredStatusNotifierItems" => Some(Argument::TextList(
            tray.entries().iter().map(Entry::id).collect(),
        )),

        "IsStatusNotifierHostRegistered" => Some(Argument::Bool(!tray.hosts.is_empty())),

        "ProtocolVersion" => Some(Argument::Int(0)),

        _ => None,
    }
}

// answers Properties.Get and Properties.GetAll about this shell's watcher
fn answer_properties(method: amane::Method) {
    let arguments = method.arguments().to_vec();

    let tray = Tray::read();

    match method.name() {
        "Get" => {
            // other interfaces pass by on the same call, they get nothing
            let interface = arguments.first().map(Value::text).unwrap_or_default();

            if interface != WATCHER {
                method.reply(&[]);

                return;
            }

            let name = arguments.get(1).map(Value::text).unwrap_or_default();

            // a property read answers wrapped, where its kind travels inside
            let reply = watcher_property(name, &tray)
                .map(|value| vec![Argument::Variant(Box::new(value))])
                .unwrap_or_default();

            method.reply(&reply);
        }

        "GetAll" => {
            let mut properties = BTreeMap::new();

            for name in [
                "RegisteredStatusNotifierItems",
                "IsStatusNotifierHostRegistered",
                "ProtocolVersion",
            ] {
                if let Some(value) = watcher_property(name, &tray) {
                    properties.insert(String::from(name), Argument::Variant(Box::new(value)));
                }
            }

            method.reply(&[Argument::Map(properties)]);
        }

        _ => method.reply(&[]),
    }
}

// a program whose connection ended takes its icon with it
fn drop_leaving(signal: amane::Signal) {
    let arguments = signal.arguments();

    let name = arguments.first().map(Value::text).unwrap_or_default();
    let old_owner = arguments.get(1).map(Value::text).unwrap_or_default();
    let new_owner = arguments.get(2).map(Value::text).unwrap_or_default();

    if !new_owner.is_empty() {
        return;
    }

    let mut tray = Tray::write();

    tray.entries
        .retain(|entry| entry.service != name && entry.owner != old_owner && entry.owner != name);

    // a leaving program takes its open menu with it
    let close = tray
        .panel
        .as_ref()
        .is_some_and(|open| open.owner == name || open.owner == old_owner);

    if close {
        tray.panel = None;
    }

    drop(tray);

    // the sidebar redraws from service state; dropping the panel closes it.
}

/*
 * items the user keeps away from the pill live in a small file, one owning
 * connection per line, so a restarted shell puts things back the way they were
 */
const HIDDEN_FILE: &str = "amane/tray-hidden";

fn load_hidden() -> Vec<String> {
    let Ok(file) = fs::read_to_string(hidden_file()) else {
        return Vec::new();
    };

    file.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(String::from)
        .collect()
}

fn save_hidden(hidden: &[String]) {
    let file = hidden_file();
    let parent = file.parent().map(Path::to_path_buf);

    if let Some(parent) = parent {
        fs::create_dir_all(parent).expect("failed to make the tray's config folder");
    }

    fs::write(&file, hidden.join("\n") + "\n").expect("failed to write the tray's hidden list");
}

fn hidden_file() -> PathBuf {
    let config = match env::var("XDG_CONFIG_HOME") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(env::var("HOME").unwrap_or_default()).join(".config"),
    };

    config.join(HIDDEN_FILE)
}

// the typed word matches an item every way its user might look at it
fn find(entries: &[Entry], word: &str) -> Vec<String> {
    let word = word.to_ascii_lowercase();

    entries
        .iter()
        .filter(|entry| {
            entry.owner.to_lowercase().contains(&word)
                || entry.service.to_lowercase().contains(&word)
                || entry.title.to_lowercase().contains(&word)
        })
        .map(|entry| entry.owner.clone())
        .collect()
}

/*
 * the shell answers these through amane ipc, like `amane ipc call tray-hide steam`;
 * the socket thread makes no bus calls of its own, so these stay quick
 */
pub fn ipc_list(_arguments: &[String]) -> String {
    let tray = Tray::read();

    let mut listed = String::new();

    for entry in tray.entries() {
        let visibility = if tray.hidden.contains(&entry.owner) {
            "hidden"
        } else {
            "shown"
        };

        let title = if entry.title.is_empty() {
            "-"
        } else {
            &entry.title
        };

        listed.push_str(&format!(
            "{} {} {} {}\n",
            visibility, entry.owner, entry.service, title
        ));
    }

    listed
}

/*
 * the heart of tray-hide and tray-show: the word finds the owners, each one
 * leaves the pill or comes back, and the file keeps the choice for restarts
 */
fn set_hidden(word: &str, away: bool) -> String {
    let mut tray = Tray::write();

    let owners = find(&tray.entries, word);

    if owners.is_empty() {
        return format!("nothing in the tray looks like {word}");
    }

    let mut count = 0;

    for owner in owners {
        if away {
            if !tray.hidden.contains(&owner) {
                tray.hidden.push(owner);
                count += 1;
            }
        } else if let Some(at) = tray.hidden.iter().position(|kept| kept == &owner) {
            tray.hidden.swap_remove(at);
            count += 1;
        }
    }

    if count > 0 {
        save_hidden(&tray.hidden);

        // the owner of an open menu, taken away, takes the menu with it
        if away
            && tray
                .panel
                .as_ref()
                .is_some_and(|open| tray.hidden.contains(&open.owner))
        {
            tray.panel = None;
        }
    }

    drop(tray);

    reply_count(
        count,
        if away { "hidden" } else { "shown" },
        if away {
            "already hidden"
        } else {
            "already shown"
        },
    )
}

pub fn ipc_hide(arguments: &[String]) -> String {
    let Some(word) = arguments
        .first()
        .map(|word| word.trim())
        .filter(|word| !word.is_empty())
    else {
        return String::from("tray-hide needs a program, like tray-hide steam");
    };

    set_hidden(word, true)
}

pub fn ipc_show(arguments: &[String]) -> String {
    let Some(word) = arguments.first().map(|word| word.trim()) else {
        // no word at all brings every program back at once
        let mut tray = Tray::write();

        let count = tray.hidden.len();

        if count > 0 {
            tray.hidden.clear();
            save_hidden(&tray.hidden);
        }

        return match count {
            0 => String::from("the tray was not hiding anything"),
            _ => String::from("the tray shows every program again"),
        };
    };

    if word.is_empty() {
        return String::from("tray-show clears everything when asked with no word at all");
    }

    set_hidden(word, false)
}

fn reply_count(count: usize, one_things: &str, zero_things: &str) -> String {
    if count == 1 {
        format!("1 item {one_things}")
    } else if count == 0 {
        format!("nothing changed, everything was {zero_things}")
    } else {
        format!("{count} items {one_things}")
    }
}

// keeps the icons in step when a tray program changes its own state
fn apply_change(signal: amane::Signal) {
    if !signal.path().ends_with("/StatusNotifierItem") {
        return;
    }

    let arguments = signal.arguments();

    // the watcher's own properties pass by on the same signal, skip them
    if arguments.first().map(Value::text) != Some(ITEM) {
        return;
    }

    let Some(Value::Map(properties)) = arguments.get(1) else {
        return;
    };

    let mut tray = Tray::write();

    let Some(entry) = tray
        .entries
        .iter_mut()
        .find(|entry| entry.owner == signal.sender() && entry.path == signal.path())
    else {
        return;
    };

    if let Some(Value::Text(title)) = properties.get("Title") {
        entry.title = String::clone(title);
    }

    if let Some(Value::Text(icon)) = properties.get("IconName") {
        entry.icon = String::clone(icon);
    }

    if let Some(Value::Text(status)) = properties.get("Status") {
        entry.status = String::clone(status);
    }
}

// every bus call a click can end in, answered one by one as they come
fn menu_loop(receiver: mpsc::Receiver<Request>) {
    let bus = Bus::session();

    for request in receiver {
        match &request {
            Request::Show(entry) => {
                // asking the same item twice closes its menu instead
                let open = Tray::read()
                    .panel
                    .as_ref()
                    .is_some_and(|open| open.service == entry.service && open.path == entry.path);

                if open {
                    hide();
                } else {
                    show(&bus, entry);
                }
            }

            // the two item calls differ by their member name only
            Request::Activate(entry) | Request::SecondaryActivate(entry) => {
                let name = if let Request::Activate(_) = request {
                    "Activate"
                } else {
                    "SecondaryActivate"
                };

                // the item picks where its own menu goes, so no point is given
                bus.call(
                    &entry.service,
                    &entry.path,
                    ITEM,
                    name,
                    &[Argument::Int(0), Argument::Int(0)],
                );
            }

            Request::Pick(panel, id) => {
                bus.call(
                    &panel.service,
                    &panel.menu_path,
                    MENU_INTERFACE,
                    "Event",
                    &[
                        Argument::Int(*id),
                        Argument::Text(String::from("clicked")),
                        // D-BusMenu requires event data and a uint32 timestamp.
                        Argument::Variant(Box::new(Argument::Int(0))),
                        Argument::Unsigned(0),
                    ],
                );

                hide();
            }
        }
    }
}

// reads the item's menu tree into the service, then asks for the window
fn show(bus: &Bus, entry: &Entry) {
    // the menu interface sits on its own object path, named by the Menu property
    let menu_path = item_text(bus, &entry.service, &entry.path, "Menu");

    let mut rows = Vec::new();

    if menu_path.starts_with('/') {
        // Let dynamic menus update their entries before we take the snapshot.
        bus.call(
            &entry.service,
            &menu_path,
            MENU_INTERFACE,
            "AboutToShow",
            &[Argument::Int(0)],
        );

        let reply = bus.call(
            &entry.service,
            &menu_path,
            MENU_INTERFACE,
            "GetLayout",
            // no names named, so every value arrives; -1 asks for all children
            &[
                Argument::Int(0),
                Argument::Int(-1),
                Argument::TextList(Vec::new()),
            ],
        );

        read_nodes(&reply, 0, &mut rows);
    }

    if !rows.is_empty() {
        let panel = Panel {
            service: entry.service.clone(),
            path: entry.path.clone(),
            owner: entry.owner.clone(),
            menu_path,
            rows,
        };

        let mut tray = Tray::write();
        tray.panel = Some(panel);
        drop(tray);

        return;
    }

    // with no tree to borrow, the item still builds a menu on the shell's ask
    bus.call(
        &entry.service,
        &entry.path,
        ITEM,
        "ContextMenu",
        &[Argument::Int(0), Argument::Int(0)],
    );
}

// empties the service out; the sidebar stops drawing its inline popup
fn hide() {
    Tray::write().panel = None;
}

/*
 * the reply carries a revision first and the tree wrapped after it, which
 * every level unwraps into a list; a node is one list opening with its id
 * and its named values, its own children trailing as further lists inside
 */
fn read_nodes(value: &Value, depth: u32, rows: &mut Vec<MenuRow>) {
    let Value::List(values) = value else {
        return;
    };

    if let (Some(Value::Number(id)), Some(Value::Map(properties))) = (values.first(), values.get(1))
    {
        // the head node stands in for the menu itself, not a choice
        if *id != 0.0 && depth < 4 {
            push_menu_row(*id as i32, properties, rows);
        }

        let children = values.get(2).unwrap_or(&Value::Nothing);

        if let Value::List(children) = children {
            for child in children {
                read_nodes(child, depth + 1, rows);
            }
        }

        return;
    }

    for value in values {
        read_nodes(value, depth, rows);
    }
}

fn push_menu_row(id: i32, properties: &BTreeMap<String, Value>, rows: &mut Vec<MenuRow>) {
    if properties.get("type").map(Value::text) == Some("separator") {
        rows.push(MenuRow {
            id: 0,
            label: String::new(),
            separator: true,
            enabled: false,
        });

        return;
    }

    // hidden choices are the item's own business, so they stay away
    if matches!(properties.get("visible"), Some(Value::Bool(false))) {
        return;
    }

    // letters the keyboard reaches stay, the _ jumps naming them do not
    let text = properties.get("label").map(Value::text).unwrap_or_default();

    let label = text.replace('_', "").trim().to_string();

    let enabled = !matches!(properties.get("enabled"), Some(Value::Bool(false)));

    rows.push(MenuRow {
        id,
        label,
        separator: false,
        enabled,
    });
}

/*
 * the reply shape here is the one a real item sent, read by hand from the
 * session bus: a revision, then the menu itself with 0 as its id, then the
 * children each wrapped in its own variant, where another level nests
 */
#[cfg(test)]
mod menu_test {
    use super::read_nodes;
    use amane::Value;
    use std::collections::BTreeMap;

    fn item(id: f64, label: &str, enabled: bool, children: Vec<Value>) -> Value {
        let mut properties = BTreeMap::new();

        properties.insert(String::from("label"), Value::Text(String::from(label)));
        properties.insert(String::from("enabled"), Value::Bool(enabled));

        if !children.is_empty() {
            properties.insert(
                String::from("children-display"),
                Value::Text(String::from("submenu")),
            );
        }

        Value::List(vec![
            Value::Number(id),
            Value::Map(properties),
            Value::List(children),
        ])
    }

    fn separator(id: f64) -> Value {
        let mut properties = BTreeMap::new();

        properties.insert(String::from("type"), Value::Text(String::from("separator")));

        Value::List(vec![
            Value::Number(id),
            Value::Map(properties),
            Value::List(vec![]),
        ])
    }

    fn reply(children: Vec<Value>) -> Value {
        let mut root_properties = BTreeMap::new();

        root_properties.insert(
            String::from("children-display"),
            Value::Text(String::from("submenu")),
        );

        Value::List(vec![
            Value::Number(2.0),
            Value::List(vec![
                Value::Number(0.0),
                Value::Map(root_properties),
                Value::List(children),
            ]),
        ])
    }

    #[test]
    fn rows_from_a_real_reply() {
        let reply = reply(vec![
            item(1.0, "Toggle Vicinae", true, vec![]),
            item(2.0, "Vicinae v0.28.1 [e680237b0]", false, vec![]),
            separator(3.0),
            // submenus arrive as the next level, flat rows in the shell
            item(
                4.0,
                "Show recent",
                true,
                vec![
                    item(41.0, "One", true, vec![]),
                    item(42.0, "Hidden", true, vec![]),
                ],
            ),
        ]);

        let mut rows = Vec::new();

        read_nodes(&reply, 0, &mut rows);

        let labels: Vec<&str> = rows.iter().map(|row| row.label.as_str()).collect();

        assert_eq!(
            labels,
            vec![
                "Toggle Vicinae",
                "Vicinae v0.28.1 [e680237b0]",
                "", // the separator row carries no label at all
                "Show recent",
                "One",
                "Hidden",
            ]
        );

        assert!(rows[2].separator && !rows[2].enabled);

        // the version line, disabled by the program itself
        assert!(!rows[1].enabled);

        // the head node never turns into a choice, separators get no id at all
        assert!(
            rows.iter()
                .filter(|row| !row.separator)
                .all(|row| row.id != 0)
        );
    }

    #[test]
    fn a_word_finds_every_look_alike() {
        use super::{Entry, find};

        let entries = vec![
            Entry {
                service: String::from("org.kde.steam"),
                path: String::from("/StatusNotifierItem"),
                owner: String::from(":1.10"),
                title: String::from("Steam"),
                icon: String::new(),
                status: String::new(),
                is_menu: false,
            },
            Entry {
                service: String::from("org.x.vicinae"),
                path: String::from("/StatusNotifierItem"),
                owner: String::from(":1.18"),
                title: String::from("Vicinae"),
                icon: String::new(),
                status: String::new(),
                is_menu: false,
            },
        ];

        // every look the user might type at the item finds the same owner once
        for word in ["steam", "Steam", "1.10", "vic"] {
            let found = find(&entries, word);

            assert_eq!(found.len(), 1, "word {word} found {found:?}");
        }

        assert!(find(&entries, "nothing-at-all").is_empty());
    }
}
