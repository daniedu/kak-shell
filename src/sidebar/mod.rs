use crate::theme;
use amane::{Full, Horizontal, Layer, LayerWindow, Rectangle, Size::Parent, Vertical};

pub fn view() -> LayerWindow {
    LayerWindow::new()
        .width(50.0)
        .height(1000.0)
        .layer(Layer::Overlay)
        .anchor_horizontal(Horizontal::Right)
        .anchor_vertical(Vertical::Top)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(theme::BG),
        )
}
