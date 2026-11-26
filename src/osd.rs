use std::time::{Duration, Instant};

use amane::{
    Animation, Center, Color, Layer, LayerWindow, Parent, Rectangle, Row, Service, Text, Vertical,
    Weight, Widget, Workspace, Workspaces, Zone,
};

use crate::theme;

// The workspace OSD pill from the old Hoverworkspaces.qml.
//
// The QML ran `mmsg watch all-tags`, parsed the JSON lines and popped the pill
// on every event, hiding it 800ms after the last one. Amane's built-in
// Workspaces service already follows Mango's IPC socket directly, so instead
// of a process this service polls a fingerprint of the workspace state and
// reacts to changes the same way.
//
// It still polls at a fixed rate because a Service has no "something changed"
// hook of its own: the workspaces data itself arrives through events, only
// the show/hide decision below is polled, so the pill can appear up to
// POLL_EVERY late. At 200ms that's invisible in practice.
const POLL_EVERY: Duration = Duration::from_millis(200);
const HIDE_AFTER: Duration = Duration::from_millis(800);
const BUTTON: f32 = 28.0;
const GAP: f32 = 4.0;
const PILL_PAD: f32 = 12.0;

struct Osd {
    fingerprint: Vec<String>,
    shown: bool,
    shown_at: Instant,
    fade: Animation,
    pop: Animation,
}

impl Service for Osd {
    fn new() -> Self {
        Self {
            fingerprint: fingerprint(),
            shown: false,
            shown_at: Instant::now(),
            // Start hidden, like the QML's showOsd = false with opacity 0.
            fade: Animation::new(0.0).duration(Duration::from_millis(100)),
            // The QML popped the pill 8px down as it faded in.
            pop: Animation::new(-8.0).duration(Duration::from_millis(100)),
        }
    }

    fn interval() -> Duration {
        POLL_EVERY
    }

    fn update(&mut self) -> bool {
        let fingerprint = fingerprint();

        if fingerprint != self.fingerprint {
            self.fingerprint = fingerprint;
            self.shown = true;
            self.shown_at = Instant::now();

            // to() does nothing when the target is unchanged, so repeated
            // events while visible only restart the hide timer.
            self.fade.to(1.0);
            self.pop.to(0.0);

            return true;
        }

        // Hide once 800ms passed since the last change, like hideTimer did.
        if self.shown && self.shown_at.elapsed() >= HIDE_AFTER {
            self.shown = false;
            self.fade.to(0.0);
            self.pop.to(-8.0);

            return true;
        }

        false
    }
}

fn fingerprint() -> Vec<String> {
    Workspaces::read()
        .list()
        .iter()
        .map(|workspace| {
            format!(
                "{}{:?}{:?}{:?}{}",
                workspace.index(),
                workspace.active(),
                workspace.focused(),
                workspace.urgent(),
                workspace.windows()
            )
        })
        .collect()
}

pub fn view() -> LayerWindow {
    let osd = Osd::read();
    let workspaces = Workspaces::read();

    // The QML only showed tags that were active or had open windows, and
    // skipped invisible delegates when laying out the row.
    let mut buttons: Vec<Box<dyn Widget>> = Vec::new();

    for workspace in workspaces.list() {
        if !(workspace.active() || workspace.windows() > 0) {
            continue;
        }

        buttons.push(Box::new(tag_button(workspace)));
    }

    // The QML sized the pill as rowLayout.implicitWidth + 12; an unsized Row
    // measures its children, so the same sum gives the pill its width here.
    let count = buttons.len() as f32;
    let pill_width = count * BUTTON + (count - 1.0).max(0.0) * GAP + PILL_PAD;

    LayerWindow::new()
        .width(1220.0)
        .height(68.0)
        .anchor_vertical(Vertical::Bottom)
        .layer(Layer::Overlay)
        // exclusionMode: Ignore + exclusiveZone: -1 in the QML.
        .space(Zone::Ignore)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .align_child(Center, Center)
                .child(
                    Rectangle::new()
                        .width(pill_width)
                        .height(32.0)
                        .radius(12.0)
                        .fill(theme::SURFACE)
                        .border(1.0, theme::BG)
                        .opacity(osd.fade.value())
                        .translate(0.0, osd.pop.value())
                        .align_child(Center, Center)
                        .child(Row::new(buttons).gap(GAP)),
                ),
        )
}

fn tag_button(workspace: &Workspace) -> Rectangle {
    Rectangle::new()
        .width(BUTTON)
        .height(16.0)
        .radius(10.0)
        .fill(Color::TRANSPARENT)
        .align_child(Center, Center)
        .child(
            Text::new(roman(workspace.index()))
                .font("monospace")
                .size(14.0)
                .color(theme::TEXT)
                .weight(if workspace.focused() {
                    Weight::Bold
                } else {
                    Weight::Regular
                }),
        )
}

fn roman(num: u32) -> String {
    const ROMAN: [&str; 11] = [
        "", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X",
    ];

    let num = num as usize;

    match ROMAN.get(num) {
        Some(&label) if !label.is_empty() => String::from(label),
        // Tags past X, like the QML's romanMap[num] || num fallback.
        _ => num.to_string(),
    }
}
