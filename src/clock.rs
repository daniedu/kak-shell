use std::time::Duration;

use amane::{
    Center, Layer, LayerWindow, Parent, Rectangle, Service, Stack, Text, Weight, children,
};

use crate::theme;

// The big centered clock from the old BigClock.qml, on the background layer.
//
// The old QML refreshed a Text every 10 seconds (500ms with seconds). Here the
// service ticks every second but only reports a change when the string flips,
// so the clock is never stale and the window still rests between minutes.
struct Clock {
    time: String,
}

impl Service for Clock {
    fn new() -> Self {
        Self { time: read_time() }
    }

    fn interval() -> Duration {
        Duration::from_secs(1)
    }

    fn update(&mut self) -> bool {
        let time = read_time();

        let changed = time != self.time;

        self.time = time;

        changed
    }
}

// 12-hour clock without seconds: "7:38", "12:05". GNU date's %l is a
// space-padded 12-hour hour and %M is a zero-padded minute, so trimming the
// front spaces gives the same result as the QML formatTime() did.
fn read_time() -> String {
    amane::output("date +%l:%M").trim().to_string()
}

pub fn view() -> LayerWindow {
    let clock = Clock::read();

    // No anchors: defaults to Middle/Middle, so the window sits centered on
    // the screen, exactly like the unanchored quickshell PanelWindow did.
    LayerWindow::new()
        .width(1400.0)
        .height(200.0)
        .layer(Layer::Background)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .align_child(Center, Center)
                .child(clock_text(&clock.time)),
        )
}
fn clock_text(time: &str) -> Stack {
    // amane 0.1.2 has no Text stroke, so the QML's style: Text.Raised with
    // styleColor bg is emulated the way the library suggests moving Stack
    // children: two stacked layers, a bg-colored copy shifted 2px down-right
    // under the real one. translate moves the drawing, not the layout.
    Stack::new(children![
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .translate(2.0, 2.0)
            .align_child(Center, Center)
            .child(shadow_copy(time)),
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .align_child(Center, Center)
            .child(main_text(time)),
    ])
}

fn main_text(time: &str) -> Text {
    Text::new(time)
        .font("JetBrains Mono")
        .size(220.0)
        .weight(Weight::Bold)
        .color(theme::TEXT)
}

fn shadow_copy(time: &str) -> Text {
    Text::new(time)
        .font("JetBrains Mono")
        .size(220.0)
        .weight(Weight::Bold)
        .color(theme::BG)
}
