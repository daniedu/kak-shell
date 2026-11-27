use crate::theme;
use amane::{Audio, Center, Padding, Parent, Rectangle, Service, Widget};

pub fn view() -> impl Widget {
    let audio = Audio::read();
    Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(theme::get().bg)
        .padding(Padding {
            top: 6.0,
            right: 3.0,
            bottom: 6.0,
            left: 9.0,
        })
        .align_child(amane::Start, Center)
        .child(volume_bar(audio.volume()))
}

fn volume_bar(value: u8) -> impl Widget {
    let fill_height = value.min(100) as f32 * 0.94;
    Rectangle::new()
        .width(10.0)
        .height(94.0)
        .radius(5.0)
        .fill(theme::get().surface)
        .align_child(Center, amane::End)
        .on_drag(|point| {
            let level = (1.0 - point.y / 94.0).clamp(0.0, 1.0);
            Audio::set_volume((level * 100.0).round() as u8);
        })
        .child(
            Rectangle::new()
                .width(Parent)
                .height(fill_height)
                .radius(5.0)
                .fill(theme::get().text_muted),
        )
}

// Microphone control kept for later; deliberately not mounted in the drawer.
// Restore it by adding `microphone_control()` beside the speaker in `view()`.
/*
fn microphone_control() -> impl Widget {
    let audio = Audio::read();
    Row::new(children![
        Rectangle::new()
            .width(34.0)
            .height(32.0)
            .align_child(Center, Center)
            .on_click(|_| Audio::toggle_microphone_mute())
            .child(amane::Text::new("●").size(18.0).color(theme::get().text)),
        microphone_bar(audio.microphone_volume()),
    ])
    .gap(16.0)
    .align(Center)
}

fn microphone_bar(value: u8) -> impl Widget {
    let fill_height = value.min(100) as f32 * 0.48;
    Rectangle::new()
        .width(12.0)
        .height(48.0)
        .radius(6.0)
        .fill(theme::get().surface)
        .align_child(Center, End)
        .on_drag(move |point| {
            let level = (1.0 - point.y / 48.0).clamp(0.0, 1.0);
            Audio::set_microphone_volume((level * 100.0).round() as u8);
        })
        .child(
            Rectangle::new()
                .width(Parent)
                .height(fill_height)
                .radius(6.0)
                .fill(theme::get().text_muted),
        )
}
*/
