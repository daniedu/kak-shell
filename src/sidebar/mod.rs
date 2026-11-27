use std::time::Duration;

use amane::{
    Animation, Audio, Center, Column, Cpu, Easing, Full, Horizontal, InputArea, Layer, LayerWindow,
    Memory, Pointer, Rectangle, Service, Size::Parent as ParentSize, Stack, Widget, children,
};

use crate::{notifications, theme, tray};

mod audio;
mod clock;
mod pc;

const WINDOW_WIDTH: f32 = 420.0;
const STRIP_X: f32 = WINDOW_WIDTH - 20.0;
const TRAY_HEIGHT: f32 = 36.0;

#[derive(Clone, Copy, PartialEq)]
pub enum SidebarTabs {
    Clock,
    Date,
    System,
    Audio,
}

pub struct Sidebar {
    open: bool,
    tab: SidebarTabs,
    strip_hovered: bool,
    drawer_hovered: bool,
    drawer_slide: Animation<f32>,
    tray_open: bool,
    tray_trigger_hovered: bool,
    tray_bar_hovered: bool,
    tray_slide: Animation<f32>,
}

impl Service for Sidebar {
    fn new() -> Self {
        Self {
            open: false,
            tab: SidebarTabs::Clock,
            strip_hovered: false,
            drawer_hovered: false,
            drawer_slide: Animation::new(12.0)
                .duration(Duration::from_millis(180))
                .easing(Easing::Out),
            tray_open: false,
            tray_trigger_hovered: false,
            tray_bar_hovered: false,
            tray_slide: Animation::new(16.0)
                .duration(Duration::from_millis(180))
                .easing(Easing::Out),
        }
    }

    fn listen() {
        // Sidebar visibility changes directly from hover events; no polling needed.
    }
}

struct StripData {
    time: Vec<RollingDigit>,
    date: Vec<RollingDigit>,
    cpu: Vec<RollingDigit>,
    memory: Vec<RollingDigit>,
    volume: Vec<RollingDigit>,
}

struct RollingDigit {
    previous: char,
    current: char,
    offset: Animation<f32>,
}

#[derive(Clone, Copy)]
struct DigitFrame {
    previous: char,
    current: char,
    progress: f32,
}

impl RollingDigit {
    fn new(value: char) -> Self {
        Self {
            previous: value,
            current: value,
            offset: Animation::new(0.0),
        }
    }

    fn update(&mut self, value: char) -> bool {
        if value == self.current {
            return false;
        }
        self.previous = self.current;
        self.current = value;
        self.offset = Animation::new(1.0)
            .duration(Duration::from_millis(220))
            .easing(Easing::Out);
        self.offset.to(0.0);
        true
    }
}

impl Service for StripData {
    fn new() -> Self {
        Self {
            time: rolling_digits(&read_time("+%I%M")),
            date: rolling_digits(&read_time("+%d%m")),
            cpu: rolling_digits(&format!("{:02}", Cpu::read().percent())),
            memory: rolling_digits(&format!("{:02}", Memory::read().percent())),
            volume: rolling_digits(&format!("{:02}", Audio::read().volume())),
        }
    }

    fn interval() -> Duration {
        Duration::from_millis(500)
    }

    fn update(&mut self) -> bool {
        update_digits(&mut self.time, &read_time("+%I%M"))
            | update_digits(&mut self.date, &read_time("+%d%m"))
            | update_digits(&mut self.cpu, &format!("{:02}", Cpu::read().percent()))
            | update_digits(
                &mut self.memory,
                &format!("{:02}", Memory::read().percent()),
            )
            | update_digits(&mut self.volume, &format!("{:02}", Audio::read().volume()))
    }
}

fn read_time(format: &str) -> String {
    amane::output(&format!("date {format}")).trim().to_string()
}

fn rolling_digits(text: &str) -> Vec<RollingDigit> {
    text.chars().map(RollingDigit::new).collect()
}

fn update_digits(digits: &mut [RollingDigit], text: &str) -> bool {
    digits
        .iter_mut()
        .zip(text.chars())
        .fold(false, |changed, (digit, next)| digit.update(next) | changed)
}

/// One full-height surface contains the narrow rail and its property popovers.
pub fn view() -> LayerWindow {
    let (open, tab, slide, tray_open, tray_slide) = {
        let sidebar = Sidebar::read();
        (
            sidebar.open,
            sidebar.tab,
            sidebar.drawer_slide.value(),
            sidebar.tray_open,
            sidebar.tray_slide.value(),
        )
    };
    let strip_data = StripData::read();

    let screen_height = amane::window_size().1;
    let (slot_start, slot_height) = slot(tab, screen_height);
    let (panel_width, panel_height) = panel_size(tab);
    let panel_x = STRIP_X - panel_width;
    let panel_y = (slot_start + (slot_height - panel_height) / 2.0)
        .clamp(0.0, (screen_height - panel_height).max(0.0));

    let zone_height = screen_height / 4.0;
    let strip = Rectangle::new()
        .width(20.0)
        .height(ParentSize)
        .translate(STRIP_X, 0.0)
        .fill(theme::get().bg)
        .on_hover(|inside| update_surface_hover(inside, true))
        .child(
            Column::new(children![
                rail_zone(rail_pair(&strip_data.time), SidebarTabs::Clock, zone_height),
                rail_zone(rail_pair(&strip_data.date), SidebarTabs::Date, zone_height),
                rail_zone(
                    Column::new(children![
                        rail_digits(&strip_data.cpu),
                        rail_digits(&strip_data.memory),
                    ])
                    .gap(10.0),
                    SidebarTabs::System,
                    zone_height,
                ),
                rail_zone(
                    rail_digits(&strip_data.volume),
                    SidebarTabs::Audio,
                    zone_height
                ),
            ])
            .width(ParentSize)
            .height(ParentSize),
        );

    let mut layers: Vec<Box<dyn Widget>> = vec![Box::new(strip)];
    let mut input_region = vec![InputArea {
        x: STRIP_X as i32,
        y: 0,
        width: 20,
        height: screen_height.ceil() as i32,
    }];

    let (notification_cards, notification_regions) = notifications::overlays();
    input_region.extend(notification_regions);

    let (tray_icons, tray_width) = tray::popup_items();
    let has_tray_icons = !tray_icons.is_empty();

    let drawer_visible = open || slide < 12.0;
    if drawer_visible {
        input_region.push(InputArea {
            x: (panel_x + slide).floor() as i32,
            y: panel_y.floor() as i32,
            width: (panel_width + 20.0).ceil() as i32,
            height: panel_height.ceil() as i32,
        });
        let panel: Box<dyn Widget> = match tab {
            SidebarTabs::Clock => Box::new(clock::time_view()),
            SidebarTabs::Date => Box::new(clock::date_view()),
            SidebarTabs::System => Box::new(pc::view()),
            SidebarTabs::Audio => Box::new(audio::view()),
        };
        layers.push(Box::new(
            Rectangle::new()
                .width(panel_width + 20.0)
                .height(panel_height)
                .translate(panel_x + slide, panel_y)
                .fill(theme::get().bg)
                .on_hover(|inside| update_surface_hover(inside, false))
                .child(
                    Column::new(vec![panel])
                        .width(ParentSize)
                        .height(ParentSize),
                ),
        ));
    }

    layers.extend(notification_cards);

    if has_tray_icons {
        let trigger_x = STRIP_X - 22.0;
        let trigger_y = 8.0;
        input_region.push(InputArea {
            x: trigger_x as i32,
            y: trigger_y as i32,
            width: 18,
            height: 20,
        });
        layers.push(Box::new(
            Rectangle::new()
                .width(18.0)
                .height(20.0)
                .radius(7.0)
                .fill(theme::get().surface)
                .translate(trigger_x, trigger_y)
                .align_child(Center, Center)
                .cursor(Pointer)
                .on_hover(|inside| update_tray_hover(inside, true))
                .child(tray_handle()),
        ));

        let tray_visible = tray_open || tray_slide < 16.0;
        if tray_visible {
            let tray_x = STRIP_X - 4.0 - tray_width + tray_slide;
            let tray_y = 4.0;
            input_region.push(InputArea {
                x: tray_x.floor() as i32,
                y: tray_y as i32,
                width: tray_width.ceil() as i32,
                height: TRAY_HEIGHT as i32,
            });
            layers.push(Box::new(
                tray::popup_bar(tray_icons, tray_width)
                    .translate(tray_x, tray_y)
                    .on_hover(|inside| update_tray_hover(inside, false)),
            ));
        }
    }

    if let Some((menu, menu_width, menu_height)) = tray::menu_popup() {
        let menu_x = STRIP_X - menu_width - 4.0;
        let menu_y: f32 = 44.0;
        input_region.push(InputArea {
            x: menu_x.floor() as i32,
            y: menu_y.floor() as i32,
            width: menu_width.ceil() as i32,
            height: menu_height.ceil() as i32,
        });
        layers.push(Box::new(
            menu.translate(menu_x, menu_y)
                .on_hover(|inside| update_tray_hover(inside, false)),
        ));
    }

    LayerWindow::new()
        .width(WINDOW_WIDTH)
        .height(Full)
        .layer(Layer::Top)
        .anchor_horizontal(Horizontal::Right)
        .input_region(input_region)
        .namespace("amane-sidebar")
        .child(
            Rectangle::new()
                .width(ParentSize)
                .height(ParentSize)
                .fill(amane::Color::TRANSPARENT)
                .child(Stack::new(layers).width(ParentSize).height(ParentSize)),
        )
}

fn slot(tab: SidebarTabs, screen_height: f32) -> (f32, f32) {
    let zone_height = screen_height / 4.0;
    let index = match tab {
        SidebarTabs::Clock => 0,
        SidebarTabs::Date => 1,
        SidebarTabs::System => 2,
        SidebarTabs::Audio => 3,
    };
    (zone_height * index as f32, zone_height)
}

fn panel_size(tab: SidebarTabs) -> (f32, f32) {
    match tab {
        SidebarTabs::Clock => (240.0, 96.0),
        SidebarTabs::Date => (250.0, 250.0),
        SidebarTabs::System => (190.0, 100.0),
        SidebarTabs::Audio => (28.0, 136.0),
    }
}

fn rail_zone(child: impl Widget + 'static, target: SidebarTabs, height: f32) -> impl Widget {
    Rectangle::new()
        .width(ParentSize)
        .height(height)
        .align_child(Center, Center)
        .on_hover(move |inside| update_rail_hover(inside, target))
        .child(child)
}

fn update_surface_hover(inside: bool, is_strip: bool) {
    let mut sidebar = Sidebar::write();
    let was_open = sidebar.open;
    if is_strip {
        sidebar.strip_hovered = inside;
    } else {
        sidebar.drawer_hovered = inside;
    }
    sidebar.open = sidebar.strip_hovered || sidebar.drawer_hovered;
    if sidebar.open != was_open {
        let target = if sidebar.open { 0.0 } else { 12.0 };
        sidebar.drawer_slide.to(target);
    }
}

fn update_rail_hover(inside: bool, target: SidebarTabs) {
    if inside {
        Sidebar::write().tab = target;
    }
}

fn update_tray_hover(inside: bool, is_trigger: bool) {
    let mut sidebar = Sidebar::write();
    let was_open = sidebar.tray_open;
    if is_trigger {
        sidebar.tray_trigger_hovered = inside;
    } else {
        sidebar.tray_bar_hovered = inside;
    }
    sidebar.tray_open = sidebar.tray_trigger_hovered || sidebar.tray_bar_hovered;
    if sidebar.tray_open != was_open {
        let target = if sidebar.tray_open { 0.0 } else { 16.0 };
        sidebar.tray_slide.to(target);
    }
}

fn tray_handle() -> Rectangle {
    Rectangle::new()
        .width(8.0)
        .height(2.0)
        .radius(2.0)
        .fill(theme::get().text_muted)
}

fn rail_digits(digits: &[RollingDigit]) -> Column {
    Column::new(
        digits
            .iter()
            .map(|digit| {
                Box::new(rail_digit(DigitFrame {
                    previous: digit.previous,
                    current: digit.current,
                    progress: digit.offset.value(),
                })) as Box<dyn Widget>
            })
            .collect(),
    )
}

fn rail_pair(digits: &[RollingDigit]) -> Column {
    Column::new(children![
        rail_digits(&digits[..2]),
        rail_digits(&digits[2..]),
    ])
    .gap(8.0)
}

fn rail_digit(digit: DigitFrame) -> Rectangle {
    let rise = (1.0 - digit.progress) * 25.0;
    Rectangle::new()
        .width(ParentSize)
        .height(25.0)
        .clip()
        .child(Stack::new(vec![
            Box::new(rolling_glyph(digit.previous, -rise)),
            Box::new(rolling_glyph(digit.current, digit.progress * 25.0)),
        ]))
}

fn rolling_glyph(value: char, y: f32) -> Rectangle {
    Rectangle::new()
        .width(ParentSize)
        .height(ParentSize)
        .translate(0.0, y)
        .align_child(Center, Center)
        .child(
            amane::Text::new(kaktovik_digit(value))
                .font("Noto Sans Symbols 2")
                .size(14.0)
                .color(theme::get().text),
        )
}

fn kaktovik_digit(value: char) -> String {
    char::from_u32(0x1D2C0 + value as u32 - '0' as u32)
        .unwrap_or(value)
        .to_string()
}
