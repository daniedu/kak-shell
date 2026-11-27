use crate::theme;
use amane::{Center, Cpu, Memory, Parent, Rectangle, Row, Service, Stack, Widget, children};

/// A single, compact system drawer with CPU and memory given equal weight.
pub fn view() -> impl Widget {
    let cpu = Cpu::read().percent();
    let memory = Memory::read().percent();
    Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(theme::get().bg)
        .align_child(Center, Center)
        .child(
            amane::Column::new(children![
                usage_row(cpu_icon(), cpu),
                usage_row(memory_icon(), memory)
            ])
            .gap(13.0),
        )
}

fn usage_row(icon: impl Widget + 'static, percent: u8) -> impl Widget {
    let fill = percent.min(100) as f32 * 1.15;
    Row::new(vec![
        Box::new(icon),
        Box::new(
            Rectangle::new()
                .width(120.0)
                .height(8.0)
                .radius(4.0)
                .fill(theme::get().surface)
                .align_child(amane::Start, Center)
                .child(
                    Rectangle::new()
                        .width(fill)
                        .height(Parent)
                        .radius(4.0)
                        .fill(theme::get().text_muted),
                ),
        ),
    ])
    .gap(12.0)
    .align(Center)
}

// Draw the indicators from basic shapes so they work without a symbol font.
fn cpu_icon() -> impl Widget {
    Stack::new(vec![
        Box::new(
            Rectangle::new()
                .width(14.0)
                .height(14.0)
                .translate(4.0, 4.0)
                .fill(theme::get().bg)
                .border(2.0, theme::get().text_muted),
        ),
        Box::new(
            Rectangle::new()
                .width(6.0)
                .height(6.0)
                .translate(8.0, 8.0)
                .fill(theme::get().text_muted),
        ),
        Box::new(
            Rectangle::new()
                .width(2.0)
                .height(4.0)
                .translate(10.0, 0.0)
                .fill(theme::get().text_muted),
        ),
        Box::new(
            Rectangle::new()
                .width(2.0)
                .height(4.0)
                .translate(10.0, 18.0)
                .fill(theme::get().text_muted),
        ),
        Box::new(
            Rectangle::new()
                .width(4.0)
                .height(2.0)
                .translate(0.0, 10.0)
                .fill(theme::get().text_muted),
        ),
        Box::new(
            Rectangle::new()
                .width(4.0)
                .height(2.0)
                .translate(18.0, 10.0)
                .fill(theme::get().text_muted),
        ),
    ])
    .width(22.0)
    .height(22.0)
}

fn memory_icon() -> impl Widget {
    Rectangle::new()
        .width(22.0)
        .height(22.0)
        .align_child(Center, Center)
        .child(Row::new(children![memory_cell(), memory_cell(), memory_cell()]).gap(3.0))
}

fn memory_cell() -> impl Widget {
    Rectangle::new()
        .width(4.0)
        .height(16.0)
        .radius(2.0)
        .fill(theme::get().text_muted)
}
