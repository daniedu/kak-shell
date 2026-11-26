use amane::Color;

// Base16 "snow" palette (Stylix)
#[allow(dead_code)]
pub const BASE00: Color = Color::rgb(0x1C, 0x1C, 0x1C);
#[allow(dead_code)]
pub const BASE01: Color = Color::rgb(0x2D, 0x2D, 0x2D);
#[allow(dead_code)]
pub const BASE02: Color = Color::rgb(0x5B, 0x5B, 0x5B);
#[allow(dead_code)]
pub const BASE03: Color = Color::rgb(0x78, 0x78, 0x78);
#[allow(dead_code)]
pub const BASE04: Color = Color::rgb(0xD0, 0xC8, 0xC0);
#[allow(dead_code)]
pub const BASE05: Color = Color::rgb(0xEC, 0xD1, 0xD1);
#[allow(dead_code)]
pub const BASE06: Color = Color::rgb(0x75, 0x7B, 0x6B);
#[allow(dead_code)]
pub const BASE07: Color = Color::rgb(0xC0, 0xB8, 0xD9);
#[allow(dead_code)]
pub const BASE08: Color = Color::rgb(0xF9, 0xD7, 0xD2);
#[allow(dead_code)]
pub const BASE09: Color = Color::rgb(0xFA, 0xD5, 0xEC);
#[allow(dead_code)]
pub const BASE0A: Color = Color::rgb(0xD7, 0xB2, 0xCF);
#[allow(dead_code)]
pub const BASE0B: Color = Color::rgb(0x9E, 0xD5, 0xD9);
#[allow(dead_code)]
pub const BASE0C: Color = Color::rgb(0xD4, 0xD3, 0xE1);
#[allow(dead_code)]
pub const BASE0D: Color = Color::rgb(0xE7, 0xE6, 0xF2);
#[allow(dead_code)]
pub const BASE0E: Color = Color::rgb(0xA1, 0x9F, 0xAB);
#[allow(dead_code)]
pub const BASE0F: Color = Color::rgb(0x95, 0x92, 0x8F);

// Semantic aliases
pub const BG: Color = BASE00;
pub const SURFACE: Color = BASE01;
#[allow(dead_code)]
pub const SUBTLE: Color = BASE02;
#[allow(dead_code)]
pub const MUTED: Color = BASE03;
#[allow(dead_code)]
pub const TEXT_MUTED: Color = BASE04;
pub const TEXT: Color = BASE05;
#[allow(dead_code)]
pub const ACCENT: Color = BASE0D;
#[allow(dead_code)]
pub const ACCENT_ALT: Color = BASE0B;
#[allow(dead_code)]
pub const WARN: Color = BASE0A;
#[allow(dead_code)]
pub const ALERT: Color = BASE08;
