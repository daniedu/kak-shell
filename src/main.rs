mod clock;
mod osd;
mod theme;
mod tray;

use amane::App;

// Port of the quickshell shell.qml: a big centered background clock and a
// workspace OSD pill anchored to the bottom.
//
// The tray pill at the top right is the new part: it answers as the
// org.kde.StatusNotifierWatcher on the session bus, so tray programs find it
// the way they found old waybar, and it draws one StatusNotifierItem icon per
// program alive this way. The same pill answers the tray ipc names, so
// `amane ipc call tray-hide steam` keeps one out of the pill.
//
// The old config also had an empty workspaceWindow placeholder and a
// wallpapers.json for swww plumbing; neither was referenced by any widget, so
// they didn't make the trip.
fn main() {
    App::new()
        .window(clock::view)
        .window(osd::view)
        .window(tray::view)
        .ipc("tray-list", tray::ipc_list)
        .ipc("tray-hide", tray::ipc_hide)
        .ipc("tray-show", tray::ipc_show)
        .run();
}
