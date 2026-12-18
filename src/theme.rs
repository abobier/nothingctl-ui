use gpui::{Div, Rgba, Stateful, Styled, div, prelude::*, px, rgb};

pub const BG_PRIMARY: u32 = 0x0A0A0A;
pub const BG_CARD: u32 = 0x141416;
pub const BORDER_CARD: u32 = 0x26262A;
pub const BG_SURFACE: u32 = 0x1E1E22;
pub const BG_SURFACE_HOVER: u32 = 0x2A2A30;

pub const TEXT_PRIMARY: u32 = 0xF5F5F7;
pub const TEXT_MUTED: u32 = 0x8E8E93;
pub const TEXT_SUBTLE: u32 = 0x5C5C63;

pub const NOTHING_RED: u32 = 0xD71921;
pub const NOTHING_RED_SOFT: u32 = 0x3A1215;
pub const CHARGING_GREEN: u32 = 0x22C55E;
pub const ACTIVE_PILL_BG: u32 = 0xF5F5F7;
pub const ACTIVE_PILL_TEXT: u32 = 0x0A0A0A;

pub fn color(hex: u32) -> Rgba {
    rgb(hex)
}

pub fn card() -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded(px(14.0))
        .bg(color(BG_CARD))
        .border_1()
        .border_color(color(BORDER_CARD))
}

pub fn section_label(label: impl Into<String>) -> Div {
    div()
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(color(TEXT_MUTED))
        .child(label.into().to_uppercase())
}

pub fn pill_button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<String>,
    active: bool,
) -> Stateful<Div> {
    let base = div()
        .id(id)
        .cursor_pointer()
        .px_3()
        .py_1p5()
        .rounded(px(999.0))
        .text_xs()
        .font_weight(gpui::FontWeight::MEDIUM)
        .border_1();

    if active {
        base.bg(color(ACTIVE_PILL_BG))
            .border_color(color(ACTIVE_PILL_BG))
            .text_color(color(ACTIVE_PILL_TEXT))
    } else {
        base.bg(color(BG_SURFACE))
            .border_color(color(BORDER_CARD))
            .text_color(color(TEXT_PRIMARY))
            .hover(|s| s.bg(color(BG_SURFACE_HOVER)))
    }
    .child(label.into())
}

pub fn accent_pill_button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<String>,
    active: bool,
) -> Stateful<Div> {
    let base = div()
        .id(id)
        .cursor_pointer()
        .px_3()
        .py_1p5()
        .rounded(px(999.0))
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .border_1();

    if active {
        base.bg(color(NOTHING_RED))
            .border_color(color(NOTHING_RED))
            .text_color(color(TEXT_PRIMARY))
    } else {
        base.bg(color(BG_SURFACE))
            .border_color(color(BORDER_CARD))
            .text_color(color(TEXT_PRIMARY))
            .hover(|s| s.bg(color(BG_SURFACE_HOVER)))
    }
    .child(label.into())
}

pub fn toggle_switch(id: impl Into<gpui::ElementId>, on: bool) -> Stateful<Div> {
    let track_bg = if on { NOTHING_RED } else { BG_SURFACE_HOVER };
    let track = div()
        .id(id)
        .cursor_pointer()
        .w(px(42.0))
        .h(px(24.0))
        .p(px(3.0))
        .rounded(px(999.0))
        .bg(color(track_bg))
        .flex()
        .items_center();

    let track = if on {
        track.justify_end()
    } else {
        track.justify_start()
    };

    track.child(
        div()
            .w(px(18.0))
            .h(px(18.0))
            .rounded(px(999.0))
            .bg(color(TEXT_PRIMARY)),
    )
}
