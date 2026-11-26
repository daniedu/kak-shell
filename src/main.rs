mod clock;
mod osd;
mod sidebar;
mod theme;
mod tray;

use amane::App;

fn main() {
    App::new()
        .window(clock::view)
        .window(osd::view)
        .window(sidebar::view)
        // .window(tray::view)
        // .ipc("tray-list", tray::ipc_list)
        // .ipc("tray-hide", tray::ipc_hide)
        // .ipc("tray-show", tray::ipc_show)
        .run();
}
