//! Every colour of the program. Views name what they draw, never a colour.

use gpui_kit::{
    App, Hsla, Rgba,
    component::{Theme, ThemeMode},
    px, rgb, rgba,
};

/// On every Windows.
pub const FONT: &str = "Segoe UI";

macro_rules! colours {
    ($($(#[$doc:meta])* $name:ident = $value:expr;)*) => {
        $($(#[$doc])* pub fn $name() -> Rgba { $value })*
    };
}

colours! {
    /// Behind everything.
    ground = rgb(0x1b1a19);
    /// The list, the settings, the meters.
    card = rgb(0x252322);
    card_border = rgb(0x373331);
    /// Fields and closed lists.
    field = rgb(0x1f1d1c);
    control = rgb(0x35312f);
    control_hover = rgb(0x423d3a);
    control_border = rgb(0x4a4441);
    text = rgb(0xf1ece8);
    faint = rgb(0xa59c96);
    /// Rust, as the name of the program.
    accent = rgb(0xe2703a);
    accent_hover = rgb(0xee8450);
    accent_text = rgb(0x1f1007);
    selected = rgba(0xe2703a38);
    danger = rgb(0xe5534b);
    good = rgb(0x57b36a);
    warning = rgb(0xe0b03c);
    /// A part of a meter without sound.
    meter_off = rgb(0x322e2c);
}

/// The widgets of GPUI Component in these colours. Once, before its `init` and after it.
pub fn dress(cx: &mut App) {
    // It looks for a font that no computer has when its theme names none: a quarter of a second at each start.
    let mut first = Theme::default();
    first.font_family = FONT.into();
    first.mono_font_family = "consolas".into();
    cx.set_global(first);
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Dark, None, cx);
    let hsla = |colour: Rgba| Hsla::from(colour);
    Theme::update(cx, |theme| {
        theme.font_family = FONT.into();
        theme.font_size = px(14.);
        theme.radius = px(5.);
        let colours = &mut theme.colors;
        colours.background = hsla(ground());
        colours.foreground = hsla(text());
        colours.muted_foreground = hsla(faint());
        colours.muted = hsla(control());
        colours.border = hsla(card_border());
        colours.input = hsla(control_border());
        colours.ring = hsla(accent());
        colours.caret = hsla(accent());
        colours.selection = hsla(selected());
        colours.accent = hsla(control_hover());
        colours.accent_foreground = hsla(text());
        colours.popover = hsla(card());
        colours.popover_foreground = hsla(text());
        colours.primary = hsla(accent());
        colours.primary_hover = hsla(accent_hover());
        colours.primary_active = hsla(accent());
        colours.primary_foreground = hsla(accent_text());
        colours.button_primary = hsla(accent());
        colours.button_primary_hover = hsla(accent_hover());
        colours.button_primary_active = hsla(accent());
        colours.button_primary_foreground = hsla(accent_text());
        colours.secondary = hsla(control());
        colours.secondary_hover = hsla(control_hover());
        colours.secondary_active = hsla(control());
        colours.secondary_foreground = hsla(text());
        colours.button = hsla(control());
        colours.button_hover = hsla(control_hover());
        colours.button_active = hsla(control());
        colours.button_foreground = hsla(text());
        colours.slider_bar = hsla(accent());
        colours.slider_thumb = hsla(text());
    });
}
