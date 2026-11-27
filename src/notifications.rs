use amane::{
    Center, Column, InputArea, Rectangle, Row, Service, Size::Parent as ParentSize, SpaceBetween,
    Text, Widget, children,
};

use crate::theme;

const CARD_LEFT: f32 = 36.0;
const CARD_TOP: f32 = 48.0;
const CARD_WIDTH: f32 = 356.0;
const CARD_HEIGHT: f32 = 132.0;
const GAP: f32 = 8.0;
const MAX_VISIBLE: usize = 4;

pub(crate) fn overlays() -> (Vec<Box<dyn Widget>>, Vec<InputArea>) {
    let notifications = amane::Notifications::read();
    let recent: Vec<_> = notifications
        .list()
        .iter()
        .rev()
        .take(MAX_VISIBLE)
        .collect();

    let mut cards = Vec::<Box<dyn Widget>>::new();
    let mut input_region = Vec::new();
    for (index, notification) in recent.iter().enumerate() {
        let y = CARD_TOP + index as f32 * (CARD_HEIGHT + GAP);
        input_region.push(InputArea {
            x: CARD_LEFT as i32,
            y: y as i32,
            width: CARD_WIDTH as i32,
            height: CARD_HEIGHT as i32,
        });
        cards.push(Box::new(card(notification).translate(CARD_LEFT, y)));
    }
    (cards, input_region)
}

fn card(notification: &amane::Notification) -> Rectangle {
    let id = notification.id();
    let mut contents = vec![
        Box::new(
            Row::new(children![
                Text::new(notification.app_name().to_string())
                    .size(11.0)
                    .color(theme::get().text_muted)
                    .elide(),
                dismiss_button(id),
            ])
            .width(ParentSize)
            .justify(SpaceBetween)
            .align(Center),
        ) as Box<dyn Widget>,
        Box::new(
            Text::new(notification.summary().to_string())
                .size(15.0)
                .color(theme::get().text)
                .elide(),
        ),
    ];
    if !notification.body().is_empty() {
        contents.push(Box::new(
            Text::new(notification.body().to_string())
                .size(12.0)
                .color(theme::get().text_muted)
                .wrap()
                .max_lines(2),
        ));
    }

    let actions: Vec<Box<dyn Widget>> = notification
        .actions()
        .iter()
        .take(3)
        .map(|action| {
            Box::new(action_button(
                id,
                action.key().to_string(),
                action.label().to_string(),
            )) as Box<dyn Widget>
        })
        .collect();
    if !actions.is_empty() {
        contents.push(Box::new(Row::new(actions).gap(6.0)));
    }

    Rectangle::new()
        .width(CARD_WIDTH)
        .height(CARD_HEIGHT)
        .radius(8.0)
        .fill(theme::get().surface)
        .on_click(move |_| amane::Notifications::click(id))
        .child(
            Rectangle::new()
                .width(ParentSize)
                .height(ParentSize)
                .padding(10.0)
                .child(Column::new(contents).width(ParentSize).gap(4.0)),
        )
}

fn dismiss_button(id: u32) -> Rectangle {
    Rectangle::new()
        .width(20.0)
        .height(20.0)
        .align_child(Center, Center)
        .on_click(move |_| amane::Notifications::dismiss(id))
        .child(Text::new("x").size(13.0).color(theme::get().text_muted))
}

fn action_button(id: u32, key: String, label: String) -> Rectangle {
    Rectangle::new()
        .width(76.0)
        .height(22.0)
        .radius(5.0)
        .fill(theme::get().bg)
        .align_child(Center, Center)
        .on_click(move |_| amane::Notifications::invoke(id, &key))
        .child(Text::new(label).size(11.0).color(theme::get().text).elide())
}
