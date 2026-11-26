use amane::Color;

// Stylix-derived colors, straight from the old QML Theme singleton.
// `const` so views can use them without cloning.
pub const BG: Color = Color::rgb(0x1C, 0x1C, 0x1C);
pub const SURFACE: Color = Color::rgb(0x2D, 0x2D, 0x2D);
// Unused by the widgets so far, kept from the QML theme for future ones.
#[allow(dead_code)]
pub const ACCENT: Color = Color::rgb(0xE7, 0xE6, 0xF2);
pub const TEXT: Color = Color::rgb(0xEC, 0xD1, 0xD1);
