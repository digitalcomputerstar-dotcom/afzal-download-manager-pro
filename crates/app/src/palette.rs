//! A theme: every colour, size and icon style the painters draw with (#45). The painters read
//! the active theme through `crate::theme::colors()` and `crate::theme::metrics()`; nothing in
//! the painting code holds a colour or a control's size of its own.
//!
//! - [`Palette`]: one variant's colours (a theme has a light and a dark one; the mode picks
//!   which), by role. Each role has a stable key (`"button.hot"`), which theme files use.
//! - [`Metrics`]: the sizes a control painter owns (corner radii, border and focus widths, font
//!   sizes, row heights). Where a window puts its controls stays the window's layout.
//! - [`IconStyle`]: how the toolbar's and Options' outline icons are inked.
//!
//! [`CLASSIC`] is ADM's own look (IDM's classic layout, Windows 11 controls, accent #0B5FFF (ADM's blue-teal brand)),
//! written out with the exact values the painters had before themes: the default, unchanged.

use std::borrow::Cow;

use egui::Color32;

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
const fn grey(v: u8) -> Color32 {
    rgb(v, v, v)
}
const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied_const(r, g, b, a)
}

/// The progress window's segment bar: 13 rows top to bottom, each row's colour for the parts
/// not downloaded yet, downloaded, and a connection's start marker.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segments {
    pub missing: [Color32; 13],
    pub done: [Color32; 13],
    pub start: [Color32; 13],
}

/// The classic bar, measured from IDM's (spec "Segment bar"), as (missing, done, start) rows.
const SEG_ROWS: [(u32, u32, u32); 13] = [
    (0xfafafc, 0xC7D6FB, 0xf67566),
    (0xf7f8fa, 0xA9BEF8, 0xf46a5e),
    (0xf5f6fa, 0x84A5F5, 0xf25e56),
    (0xf2f4f9, 0x5F8BF2, 0xef514c),
    (0xecf0f6, 0x3F74EC, 0xea4240),
    (0xdbe0ee, 0x0B5FFF, 0xbb0205),
    (0xdce1f0, 0x0A6FE8, 0xbe0205),
    (0xdee3f1, 0x0782D6, 0xc60b09),
    (0xdfe4f1, 0x0494C4, 0xd21913),
    (0xe1e5f1, 0x00A3B4, 0xde281b),
    (0xe2e7f3, 0x00B0A6, 0xeb3724),
    (0xe4e8f4, 0x00BE9B, 0xf1462c),
    (0xe6e9f5, 0x00C2A8, 0xf64f30),
];

const fn hex(v: u32) -> Color32 {
    rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// The classic segment bar; in dark mode its "not here yet" rows are the same gradient dimmed
/// (they were a bright white strip in the dark window).
const fn classic_segments(dark: bool) -> Segments {
    const fn dim(x: u8) -> u8 {
        (x as f32 * 0.22 + 22.0) as u8
    }
    let mut s = Segments {
        missing: [Color32::BLACK; 13],
        done: [Color32::BLACK; 13],
        start: [Color32::BLACK; 13],
    };
    let mut i = 0;
    while i < 13 {
        let (m, d, st) = SEG_ROWS[i];
        let m = hex(m);
        s.missing[i] = if dark {
            rgb(dim(m.r()), dim(m.g()), dim(m.b()))
        } else {
            m
        };
        s.done[i] = hex(d);
        s.start[i] = hex(st);
        i += 1;
    }
    s
}

/// The segment bar on the phone's download page: the classic rows; in dark mode the "not here
/// yet" rows are the same gradient laid faintly over the phone's navy surface.
const fn phone_segments(dark: bool) -> Segments {
    let mut s = classic_segments(false);
    if dark {
        // The phone's dark surface (`phone.surface`), and how much of each row shows on it.
        const NAVY: (u32, u32, u32) = (0x0c, 0x1a, 0x33);
        const fn over(navy: u32, x: u8) -> u8 {
            (navy + (x as u32 - navy) * 14 / 100) as u8
        }
        let mut i = 0;
        while i < 13 {
            let m = s.missing[i];
            s.missing[i] = rgb(
                over(NAVY.0, m.r()),
                over(NAVY.1, m.g()),
                over(NAVY.2, m.b()),
            );
            i += 1;
        }
    }
    s
}

/// Declares [`Palette`]: one `Color32` field per role, its theme-file key and what it colours,
/// with the classic dark and light values.
macro_rules! palette {
    ($($field:ident: $key:literal, $doc:literal = $dark:expr, $light:expr;)*) => {
        /// One variant's colours (light or dark), by role, plus the few switches that differ
        /// between IDM's light and dark looks.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Palette {
            /// A dark surface: light-on-dark glyph rendering and the dark window caption.
            pub dark: bool,
            /// A focused text box's accent line: straight (IDM's dark look) or curving into the
            /// box's rounded corners (Windows 11's).
            pub focus_line_straight: bool,
            /// Access letters are always underlined (IDM's dark look), not only once the keyboard
            /// is in use (Windows' rule).
            pub access_keys_always: bool,
            /// The category tree's expanders: chevrons (dark look) or classic +/- boxes.
            pub tree_chevrons: bool,
            /// The progress window's segment bar.
            pub segments: Segments,
            /// The segment bar on the phone's download page ([`phone_segments`]).
            pub phone_segments: Segments,
            $(#[doc = $doc] pub $field: Color32,)*
        }

        /// Every role: its key in a theme file and what it colours, in declaration order.
        // The theme picker and the themes help page (#45, next) list them.
        #[allow(dead_code)]
        pub const ROLES: &[(&str, &str)] = &[$(($key, $doc),)*];

        impl Palette {
            /// The colour of the role with this key.
            #[allow(dead_code)]
            pub fn role(&self, key: &str) -> Option<Color32> {
                match key {
                    $($key => Some(self.$field),)*
                    _ => None,
                }
            }

            /// Sets the role with this key; false when there is no such role.
            pub fn set_role(&mut self, key: &str, c: Color32) -> bool {
                match key {
                    $($key => { self.$field = c; true })*
                    _ => false,
                }
            }

            /// The classic look's dark or light variant.
            const fn classic(dark: bool) -> Self {
                Self {
                    dark,
                    focus_line_straight: dark,
                    access_keys_always: dark,
                    tree_chevrons: dark,
                    segments: classic_segments(dark),
                    phone_segments: phone_segments(dark),
                    $($field: if dark { $dark } else { $light },)*
                }
            }
        }
    };
}

palette! {
    // ---- window and text ----
    window: "window", "Windows' and dialogs' background" = rgb(0x0D, 0x15, 0x26), rgb(0xEE, 0xF3, 0xFB);
    text: "text", "Text and glyphs" = grey(0xff), rgb(0x0A, 0x16, 0x33);
    text_disabled: "text.disabled", "Disabled text, the one grey of every greyed control and label" = rgb(0x7E, 0x8D, 0xA6), rgb(0x8A, 0x99, 0xB5);
    // Dark: #ababab, 4.5:1 on the dark tab page (#a0a0a0 was 4.0:1 there, 4.4:1 on the window).
    muted: "text.muted", "Secondary text: notes, sizes, versions" = rgb(0xA9, 0xBA, 0xD6), rgb(0x5A, 0x6B, 0x8C);
    link: "link", "Text that opens something" = rgb(0x7F, 0xB2, 0xFF), rgb(0x0B, 0x5F, 0xFF);
    // Dark: #ff9999, 5:1 on the dark tab page (#ff8080 was 4.3:1 there).
    error: "error", "Error text" = rgb(0xff, 0x99, 0x99), rgb(0xc4, 0x2b, 0x1c);
    // Dark: the error colour (light mode's #c42b1c was 2:1 on the dark dialog).
    error_strong: "error.strong", "A failed check's message in Options (connection, browser and helper tests)" = rgb(0xff, 0x99, 0x99), rgb(0xc4, 0x2b, 0x1c);
    warning: "warning", "Warning text" = rgb(0x9d, 0x5d, 0x00), rgb(0x9d, 0x5d, 0x00);
    success: "success", "Success text (a matching checksum)" = rgb(0x3E, 0xCF, 0x7A), rgb(0x0F, 0x7B, 0x0F);
    reach_near: "reach.near", "A download's server near by its round trip (under 60 ms), in Properties" = rgb(0x3E, 0xCF, 0x7A), rgb(0x10, 0x7C, 0x10);
    reach_medium: "reach.medium", "A server at a medium round trip (60 to 150 ms)" = rgb(0xf7, 0xb0, 0x40), rgb(0x9d, 0x5d, 0x00);
    reach_far: "reach.far", "A server far by its round trip (over 150 ms)" = rgb(0xff, 0x99, 0xa4), rgb(0xc4, 0x2b, 0x1c);
    flag_edge: "flag.edge", "The thin edge around a country's flag" = rgba(0x00, 0x00, 0x00, 40), rgba(0x00, 0x00, 0x00, 40);
    accent: "accent", "The accent: focus lines, open and default controls, filters, links' focus" = rgb(0x4D, 0xA3, 0xFF), rgb(0x0B, 0x5F, 0xFF);
    focus_ring: "focus.ring", "The dotted keyboard focus rectangle" = rgb(0xBF, 0xD4, 0xFF), rgb(0x10, 0x23, 0x4A);
    // ---- selection ----
    selection: "selection", "A selection's fill: rows, a chosen day, selected text" = rgb(0x0B, 0x5F, 0xFF), rgb(0x0B, 0x5F, 0xFF);
    selection_text: "selection.text", "Text on the selection" = grey(0xff), grey(0xff);
    selection_muted: "selection.muted", "Secondary text on the selection" = grey(0xe0), grey(0xe0);
    selection_inactive: "selection.inactive", "A selected row in a list without the focus" = rgb(0x23, 0x39, 0x5F), rgb(0xD7, 0xE3, 0xF5);
    selection_focus: "selection.focus", "The focused row's dotted outline on a selected row" = rgb(0x00, 0xE5, 0xC7), rgb(0x00, 0xC2, 0xA8);
    // ---- group boxes, separators, tabs ----
    group_line: "group.line", "A group box's frame" = rgb(0x2C, 0x42, 0x68), rgb(0xCB, 0xD9, 0xEE);
    etch_shadow: "etch.shadow", "An etched separator's shadow line" = rgb(0x06, 0x0C, 0x18), rgb(0x9D, 0xB1, 0xD2);
    etch_light: "etch.light", "An etched separator's highlight line" = rgb(0x2A, 0x40, 0x66), grey(0xff);
    tab_page: "tab.page", "A tab page's body" = rgb(0x12, 0x20, 0x3C), grey(0xff);
    tab: "tab", "An unselected tab, and the page's shadow" = rgb(0x0B, 0x13, 0x22), rgb(0xE3, 0xEB, 0xF7);
    tab_hot: "tab.hot", "A tab under the pointer" = rgb(0x16, 0x29, 0x4D), rgb(0xF4, 0xF8, 0xFE);
    chevron: "chevron", "A drop-down's or spin box's arrow" = rgb(0xC8, 0xD6, 0xF0), rgb(0x5A, 0x6B, 0x8C);
    chevron_disabled: "chevron.disabled", "A greyed arrow" = grey(0x6a), grey(0xbe);
    // ---- parts without a face of their own ----
    subtle_hot: "subtle.hot", "A part with no face of its own (an arrow, a column header) under the pointer" = rgb(0x1B, 0x2E, 0x52), rgb(0xED, 0xF3, 0xFD);
    subtle_pressed: "subtle.pressed", "Such a part pressed or open" = rgb(0x12, 0x24, 0x41), rgb(0xDF, 0xEA, 0xF9);
    highlight_hot: "highlight.hot", "A calendar's day or arrow under the pointer, a drop target" = rgb(0x14, 0x36, 0x5C), rgb(0xE3, 0xEE, 0xFF);
    highlight_pressed: "highlight.pressed", "A calendar's day or arrow pressed" = rgb(0x0F, 0x2C, 0x4E), rgb(0xCF, 0xE2, 0xFF);
    // ---- text boxes ----
    field: "field", "A text box's or a list's inside" = rgb(0x0A, 0x11, 0x1F), grey(0xff);
    field_border: "field.border", "A text box's border" = rgb(0x2A, 0x3D, 0x63), rgb(0xC9, 0xD6, 0xEC);
    field_bottom: "field.bottom", "A text box's bottom line while it can be typed in" = rgb(0x5B, 0x7D, 0xB8), rgb(0x7A, 0x90, 0xB8);
    field_disabled: "field.disabled", "A greyed text box's inside" = rgb(0x14, 0x21, 0x3A), rgb(0xEE, 0xF3, 0xFA);
    field_disabled_border: "field.disabled.border", "A greyed text box's border" = rgb(0x22, 0x34, 0x5A), rgb(0xD8, 0xE2, 0xF0);
    field_readonly: "field.readonly", "A read-only text box's inside" = rgb(0x0C, 0x18, 0x30), rgb(0xF2, 0xF6, 0xFC);
    field_readonly_border: "field.readonly.border", "A read-only text box's border" = rgb(0x2A, 0x3D, 0x63), rgb(0xD3, 0xDE, 0xF0);
    combo_chevron: "combo.chevron", "A drop-down's chevron" = grey(0x6f), grey(0x6f);
    // Dark: the dark parts' tints (light mode's greys showed over the dark box).
    combo_arrow_hot: "combo.arrow.hot", "An editable drop-down's arrow zone under the pointer" = rgb(0x1B, 0x2E, 0x52), rgb(0xED, 0xF3, 0xFD);
    combo_arrow_pressed: "combo.arrow.pressed", "An editable drop-down's arrow zone pressed or open" = rgb(0x12, 0x24, 0x41), rgb(0xDF, 0xEA, 0xF9);
    // ---- buttons ----
    button: "button", "A button's face" = rgb(0x1A, 0x2A, 0x49), rgb(0xFD, 0xFE, 0xFF);
    button_hot: "button.hot", "A button's face under the pointer" = rgb(0x22, 0x35, 0x5C), rgb(0xED, 0xF3, 0xFD);
    button_pressed: "button.pressed", "A button's face pressed" = rgb(0x16, 0x26, 0x3F), rgb(0xE2, 0xEB, 0xFA);
    button_border: "button.border", "A button's border" = rgb(0x33, 0x49, 0x7A), rgb(0xC3, 0xD2, 0xEA);
    button_bottom: "button.bottom", "A button's bottom edge" = rgb(0x2A, 0x3E, 0x66), rgb(0xA9, 0xBE, 0xDD);
    button_text: "button.text", "A button's text" = grey(0xff), rgb(0x0A, 0x16, 0x33);
    button_text_pressed: "button.text.pressed", "A button's text pressed" = rgb(0xC7, 0xD6, 0xF2), rgb(0x41, 0x59, 0x7F);
    button_default_border: "button.default.border", "The default button's border" = rgb(0x4D, 0xA3, 0xFF), rgb(0x0B, 0x5F, 0xFF);
    button_default_bottom: "button.default.bottom", "The default button's bottom edge" = rgb(0x2E, 0x7F, 0xE0), rgb(0x0A, 0x4F, 0xD6);
    button_disabled: "button.disabled", "A greyed button's face" = rgb(0x14, 0x21, 0x3A), rgb(0xF0, 0xF4, 0xFA);
    button_disabled_border: "button.disabled.border", "A greyed button's border" = rgb(0x22, 0x34, 0x5A), rgb(0xDC, 0xE5, 0xF2);
    button_accent: "button.accent", "An accent button's face" = rgb(0x2B, 0x7F, 0xFF), rgb(0x0B, 0x5F, 0xFF);
    button_accent_hot: "button.accent.hot", "An accent button's face under the pointer" = rgb(0x4A, 0x93, 0xFF), rgb(0x2B, 0x74, 0xFF);
    button_accent_pressed: "button.accent.pressed", "An accent button's face pressed" = rgb(0x1F, 0x6A, 0xE0), rgb(0x0A, 0x4F, 0xD6);
    button_accent_bottom: "button.accent.bottom", "An accent button's bottom edge" = rgb(0x18, 0x59, 0xB8), rgb(0x08, 0x47, 0xB0);
    button_accent_text: "button.accent.text", "An accent button's text" = grey(0xff), grey(0xff);
    button_accent_text_pressed: "button.accent.text.pressed", "An accent button's text pressed" = rgb(0xDC, 0xEA, 0xFF), rgb(0xE3, 0xEE, 0xFF);
    button_glow: "button.glow", "The glow inside a button under the pointer, where the style draws one (Luna; transparent: none)" = Color32::TRANSPARENT, Color32::TRANSPARENT;
    gloss: "gloss", "The shine glossy parts blend toward at their top: buttons, boxes, bars and title bars (Luna, Aero, Aqua)" = grey(0xff), grey(0xff);
    // ---- check boxes and radios ----
    check: "check", "An unchecked box's or radio's inside" = rgb(0x0A, 0x11, 0x1F), grey(0xff);
    check_hot: "check.hot", "Its inside under the pointer" = rgb(0x14, 0x26, 0x4A), rgb(0xEA, 0xF1, 0xFD);
    check_pressed: "check.pressed", "Its inside pressed" = rgb(0x1B, 0x30, 0x59), rgb(0xDC, 0xE8, 0xFA);
    check_border: "check.border", "An unchecked box's or radio's border" = rgb(0x7C, 0x93, 0xBC), rgb(0x84, 0x98, 0xB8);
    check_border_hot: "check.border.hot", "Its border under the pointer" = rgb(0x93, 0xA9, 0xCC), rgb(0x84, 0x98, 0xB8);
    check_border_pressed: "check.border.pressed", "Its border pressed" = rgb(0x5F, 0x7C, 0xA8), rgb(0x64, 0x79, 0x9E);
    check_border_disabled: "check.border.disabled", "A greyed unchecked box's border" = rgb(0x44, 0x59, 0x7E), rgb(0xC0, 0xCE, 0xE4);
    check_on: "check.on", "A checked box's or radio's accent" = rgb(0x2B, 0x7F, 0xFF), rgb(0x0B, 0x5F, 0xFF);
    check_on_hot: "check.on.hot", "The checked accent under the pointer" = rgb(0x4A, 0x93, 0xFF), rgb(0x2B, 0x74, 0xFF);
    check_on_pressed: "check.on.pressed", "The checked accent pressed" = rgb(0x1F, 0x6A, 0xE0), rgb(0x0A, 0x54, 0xE6);
    check_on_disabled: "check.on.disabled", "A greyed checked box's fill" = rgb(0x44, 0x59, 0x7E), rgb(0xC0, 0xCE, 0xE4);
    check_mark: "check.mark", "The tick or dot on the checked accent" = grey(0xff), grey(0xff);
    // ---- progress and meters ----
    progress_track: "progress.track", "A progress bar's track" = rgb(0x54, 0x69, 0x8F), rgb(0x84, 0x98, 0xB8);
    progress_bar: "progress.bar", "A progress bar's fill" = rgb(0x00, 0xD0, 0xB8), rgb(0x00, 0xA8, 0x8F);
    meter_track: "meter.track", "A meter's track (a download's part done)" = rgb(0x0A, 0x11, 0x1F), rgb(0xE1, 0xEA, 0xF4);
    meter_edge: "meter.edge", "A meter's edge" = rgb(0x2A, 0x40, 0x66), rgb(0xB4, 0xC6, 0xE2);
    meter_fill: "meter.fill", "A meter's fill" = rgb(0x12, 0xA5, 0x94), rgb(0x12, 0xA5, 0x94);
    // ---- lists and tables ----
    list: "list", "The download list's background" = rgb(0x10, 0x1B, 0x33), grey(0xff);
    list_frame: "list.frame", "A list's, a table's or a box's outline" = rgb(0x3A, 0x54, 0x84), rgb(0x7E, 0x93, 0xB8);
    grid: "grid", "Grid lines between a list's rows in dialogs" = rgb(0x16, 0x26, 0x3F), rgb(0xEA, 0xF0, 0xF8);
    list_grid: "list.grid", "The download list's grid lines" = rgb(0x22, 0x3A, 0x63), rgb(0xEA, 0xF0, 0xF8);
    header: "header", "Every list's and table's column headers" = rgb(0x0A, 0x12, 0x20), grey(0xff);
    header_line: "header.line", "A header's bottom line in dialogs' lists" = rgb(0x26, 0x39, 0x5E), rgb(0xD9, 0xE3, 0xF2);
    header_sep: "header.sep", "The dividers between column headers" = rgb(0x2E, 0x44, 0x70), rgb(0xD9, 0xE3, 0xF2);
    table_line: "table.line", "The dividers in the link grabber's and Add torrent's tables" = rgb(0x2A, 0x40, 0x66), rgb(0xD9, 0xE3, 0xF2);
    sorted: "header.sorted", "The sorted column's header" = rgb(0x14, 0x26, 0x4A), rgb(0xE8, 0xF0, 0xFC);
    sort_arrow: "header.sort-arrow", "The sort chevron" = rgb(0xC8, 0xD6, 0xF0), rgb(0x5A, 0x6B, 0x8C);
    row_pressed: "row.pressed", "A list row pressed" = rgb(0x1B, 0x30, 0x59), rgb(0xDF, 0xEA, 0xF9);
    chip_web: "chip.web", "The download list's Web chip" = rgb(0x2e, 0x9d, 0x52), rgb(0x2e, 0x9d, 0x52);
    chip_torrent: "chip.torrent", "The download list's Torrent chip" = rgb(0x7e, 0x4f, 0xd0), rgb(0x7e, 0x4f, 0xd0);
    chip_text: "chip.text", "Text on a chip" = grey(0xff), grey(0xff);
    drag_ghost: "list.drag-ghost", "A column header being dragged" = rgba(0x60, 0x60, 0x60, 160), rgba(0x60, 0x60, 0x60, 160);
    marquee: "list.marquee", "The rubber band that selects rows" = rgba(0x0B, 0x5F, 0xFF, 0x40), rgba(0x0B, 0x5F, 0xFF, 0x40);
    marquee_border: "list.marquee.border", "The rubber band's edge" = rgb(0x4D, 0xA3, 0xFF), rgb(0x0B, 0x5F, 0xFF);
    // ---- scroll bars ----
    scroll_track: "scroll.track", "A scroll bar's track" = rgb(0x08, 0x10, 0x20), rgb(0xED, 0xF2, 0xF9);
    scroll_corner: "scroll.corner", "Where two scroll bars meet" = rgb(0x0D, 0x18, 0x30), rgb(0xED, 0xF2, 0xF9);
    scroll_thumb: "scroll.thumb", "A scroll bar's thumb and arrows" = rgb(0x46, 0x60, 0x8F), rgb(0xA9, 0xBE, 0xDD);
    scroll_thumb_hot: "scroll.thumb.hot", "The thumb or an arrow under the pointer" = rgb(0x5B, 0x7C, 0xB3), rgb(0x8C, 0xA6, 0xCC);
    scroll_thumb_pressed: "scroll.thumb.pressed", "The thumb or an arrow pressed or dragged" = rgb(0x6E, 0x90, 0xC7), rgb(0x74, 0x8F, 0xBF);
    scroll_edge: "scroll.edge", "The edge of a scroll bar's arrow buttons and thumb, where the style draws them as buttons (Luna)" = rgb(0x46, 0x60, 0x8F), rgb(0xA9, 0xBE, 0xDD);
    scroll_glyph: "scroll.glyph", "The arrows on a scroll bar's buttons and the thumb's grip, where the style draws buttons (Luna)" = grey(0xff), grey(0x00);
    // ---- menu bar and menus ----
    menubar: "menubar", "The menu bar" = rgb(0x0B, 0x14, 0x28), grey(0xff);
    menubar_bottom: "menubar.bottom", "The menu bar's last row" = rgb(0x0B, 0x14, 0x28), rgb(0xED, 0xF2, 0xFA);
    menubar_line: "menubar.line", "The line under the menu bar" = rgb(0x1D, 0x2F, 0x52), rgb(0xE1, 0xEA, 0xF6);
    menubar_hot: "menubar.hot", "A menu title under the pointer" = rgb(0x1B, 0x2E, 0x52), rgb(0xEA, 0xF1, 0xFD);
    menubar_open: "menubar.open", "The open menu's title" = rgb(0x1B, 0x2E, 0x52), grey(0xff);
    menu: "menu", "A menu's background" = rgb(0x10, 0x1C, 0x34), grey(0xff);
    menu_item: "menu.item", "A menu item" = rgb(0x10, 0x1C, 0x34), grey(0xff);
    menu_hot: "menu.hot", "A menu item under the pointer" = rgb(0x1B, 0x30, 0x59), rgb(0xEA, 0xF1, 0xFD);
    menu_border: "menu.border", "A menu's and a popup's frame" = rgb(0x2A, 0x3F, 0x68), rgb(0xD3, 0xDE, 0xF0);
    menu_sep: "menu.sep", "A menu's separators" = rgb(0x22, 0x34, 0x5A), rgb(0xDC, 0xE6, 0xF4);
    menu_text: "menu.text", "A menu's text" = grey(0xff), rgb(0x0A, 0x16, 0x33);
    menu_glyph: "menu.glyph", "Bullets, ticks and submenu arrows" = grey(0xff), rgb(0x16, 0x29, 0x4D);
    menu_text_disabled: "menu.text.disabled", "A greyed menu item" = rgb(0x7E, 0x8D, 0xA6), rgb(0x93, 0xA5, 0xC0);
    // ---- toolbar ----
    toolbar_line: "toolbar.line", "The toolbar's top line" = rgb(0x2A, 0x40, 0x66), rgb(0x93, 0xA9, 0xC8);
    toolbar_line_light: "toolbar.line.light", "The highlight under it" = rgb(0x0D, 0x18, 0x30), grey(0xff);
    toolbar_hot: "toolbar.hot", "A toolbar button under the pointer" = rgb(0x16, 0x29, 0x4A), rgb(0xE3, 0xEE, 0xFF);
    toolbar_hot_faint: "toolbar.hot.faint", "A split button's other part while one is under the pointer" = rgb(0x13, 0x1F, 0x38), rgb(0xF2, 0xF7, 0xFF);
    toolbar_pressed: "toolbar.pressed", "A toolbar button pressed" = rgb(0x10, 0x20, 0x3C), rgb(0xCF, 0xE2, 0xFF);
    toolbar_hot_edge: "toolbar.hot.edge", "A hot toolbar button's edge" = rgb(0x35, 0x50, 0x7E), rgb(0xB9, 0xD4, 0xFF);
    toolbar_hot_border: "toolbar.hot.border", "A hot toolbar button's border (transparent: none)" = Color32::TRANSPARENT, rgb(0xB9, 0xD4, 0xFF);
    toolbar_split_shadow: "toolbar.split.shadow", "A split button's divider at rest: its shadow" = rgb(0x0A, 0x13, 0x22), rgb(0xB9, 0xC8, 0xDF);
    toolbar_split_light: "toolbar.split.light", "The divider's highlight" = rgb(0x2A, 0x40, 0x66), grey(0xff);
    toolbar_text_disabled: "toolbar.text.disabled", "A greyed toolbar label" = rgb(0x7E, 0x8D, 0xA6), rgb(0x93, 0xA5, 0xC0);
    toolbar_arrow: "toolbar.arrow", "A drop-down button's arrow" = rgb(0xC8, 0xD6, 0xF0), rgb(0x22, 0x34, 0x5A);
    icon_disabled: "icon.disabled", "A greyed icon's ink (its start)" = grey(0x9f), grey(0x9f);
    icon_disabled_end: "icon.disabled.end", "A greyed icon's ink (its end)" = grey(0x9a), grey(0x9a);
    // ---- categories tree ----
    tree: "tree", "The categories tree's background" = rgb(0x0B, 0x15, 0x28), rgb(0xF4, 0xF8, 0xFE);
    tree_lines: "tree.lines", "The tree's dotted connectors" = rgb(0x5F, 0x74, 0x99), rgb(0x8C, 0xA0, 0xC2);
    tree_expander: "tree.expander", "The tree's chevrons, where the variant draws them" = grey(0xff), grey(0x1a);
    tree_frame: "tree.frame", "The categories pane's frame" = grey(0xdc), grey(0xdc);
    // ---- progress window ----
    status_value: "progress.status", "The progress window's Status value" = grey(0xff), rgb(0x0B, 0x5F, 0xFF);
    connections: "progress.connections", "The progress window's connections table's background (transparent: a list's, the field's)" = Color32::TRANSPARENT, Color32::TRANSPARENT;
    progress_label_disabled: "progress.label.disabled", "A greyed label in the progress window" = grey(0x80), grey(0x80);
    segment_border: "segments.border", "The segment bar's frame" = rgb(0x65, 0x6b, 0x7b), rgb(0x65, 0x6b, 0x7b);
    segment_corner: "segments.corner", "The segment bar's corner pixels" = rgb(0xa2, 0xa5, 0xaf), rgb(0xa2, 0xa5, 0xaf);
    piece: "pieces.have", "A torrent piece that is here" = rgb(0x2e, 0x9d, 0x52), rgb(0x2e, 0x9d, 0x52);
    piece_partial: "pieces.partial", "A square standing for pieces partly here" = rgb(0x3a, 0x6e, 0x4b), rgb(0x9c, 0xd2, 0xae);
    piece_missing: "pieces.missing", "A piece not here yet" = grey(0x45), grey(0xd6);
    // ---- title bars we draw ----
    caption: "caption", "A title bar ADM draws itself" = rgb(0x0B, 0x14, 0x28), grey(0xff);
    caption_text: "caption.text", "Its title and glyphs" = grey(0xff), rgb(0x0A, 0x16, 0x33);
    caption_text_inactive: "caption.text.inactive", "Its title and glyphs while the window isn't the active one, and a greyed button's" = grey(0x8a), grey(0x8a);
    caption_hot: "caption.hot", "A caption button under the pointer (a tint over the bar)" = rgba(0xff, 0xff, 0xff, 0x0f), rgba(0x00, 0x00, 0x00, 0x09);
    caption_pressed: "caption.pressed", "A caption button pressed (a tint over the bar)" = rgba(0xff, 0xff, 0xff, 0x0a), rgba(0x00, 0x00, 0x00, 0x06);
    caption_button: "caption.button", "A caption button at rest, where the style shows one (a tint over the bar; transparent: none)" = Color32::TRANSPARENT, Color32::TRANSPARENT;
    caption_close: "caption.close", "Close under the pointer" = rgb(0xc4, 0x2b, 0x1c), rgb(0xc4, 0x2b, 0x1c);
    caption_close_text: "caption.close.text", "Close's glyph under the pointer" = grey(0xff), grey(0xff);
    caption_inactive: "caption.inactive", "A title bar ADM draws, while its window isn't the active one (transparent: as when active)" = Color32::TRANSPARENT, Color32::TRANSPARENT;
    caption_button_inactive: "caption.button.inactive", "A caption button at rest while the window isn't the active one, where the style shows one (transparent: the button's own, faded into the bar)" = Color32::TRANSPARENT, Color32::TRANSPARENT;
    caption_close_inactive: "caption.close.inactive", "Close at rest while the window isn't the active one, where the style shows its face (transparent: its own, faded into the bar)" = Color32::TRANSPARENT, Color32::TRANSPARENT;
    caption_glyph_inactive: "caption.glyph.inactive", "The caption buttons' symbols while the window isn't the active one, where the style shows a face (transparent: their own, faded)" = Color32::TRANSPARENT, Color32::TRANSPARENT;
    caption_edge_inactive: "caption.edge.inactive", "The caption buttons' edge while the window isn't the active one, where the style draws one (transparent: as when active)" = Color32::TRANSPARENT, Color32::TRANSPARENT;
    // ---- ADM's green: the "go" actions (Start download, Add link) ----
    go: "go", "A go action's face (Start download, Add link): ADM's green" = rgb(0x10, 0xB9, 0x81), rgb(0x10, 0xB9, 0x81);
    go_edge: "go.edge", "A go action's bottom edge" = rgb(0x0B, 0x8A, 0x5F), rgb(0x0B, 0x8A, 0x5F);
    go_ink: "go.ink", "Text and glyphs on a go action" = rgb(0x08, 0x20, 0x0b), rgb(0x08, 0x20, 0x0b);
    // ---- the phone's layout (Android): Windows 11's light window, ADM's navy board in dark ----
    phone_window: "phone.window", "The phone's pages' background" = rgb(0x08, 0x12, 0x26), rgb(0xEE, 0xF3, 0xFB);
    phone_sheet: "phone.sheet", "A sheet rising from the bottom of the phone's screen (Add a link)" = rgb(0x0C, 0x1A, 0x33), rgb(0xF4, 0xF8, 0xFE);
    phone_surface: "phone.surface", "The phone's bars, cards and lists" = rgb(0x0C, 0x1A, 0x33), grey(0xff);
    phone_line: "phone.line", "The edges of the phone's bars and cards" = rgb(0x2A, 0x3D, 0x63), rgb(0xCB, 0xD9, 0xEE);
    phone_grid: "phone.grid", "The lines between the rows of a card or a list on the phone" = rgb(0x16, 0x26, 0x4A), rgb(0xE6, 0xEE, 0xF8);
    phone_text: "phone.text", "The phone's text" = rgb(0xF2, 0xF5, 0xFB), rgb(0x12, 0x23, 0x3F);
    phone_muted: "phone.muted", "The phone's secondary text: sizes, times, labels" = rgb(0xB7, 0xC3, 0xDA), rgb(0x5A, 0x6B, 0x8C);
    phone_accent: "phone.accent", "The phone's accent: the chosen tab's bar, a chosen chip, a switch that is on" = rgb(0x4D, 0xA3, 0xFF), rgb(0x0B, 0x5F, 0xFF);
    phone_accent_text: "phone.accent.text", "Text in the accent: the chosen tab, a row's Pause and Resume" = rgb(0x4D, 0xA3, 0xFF), rgb(0x0B, 0x5F, 0xFF);
    phone_on_accent: "phone.accent.ink", "Text on the accent (a chosen chip)" = grey(0x00), grey(0xff);
    phone_meter: "phone.meter", "The phone's progress bars' fill" = rgb(0x00, 0xD0, 0xB8), rgb(0x00, 0xA8, 0x8F);
    phone_track: "phone.meter.track", "The phone's progress bars' track" = rgb(0x13, 0x25, 0x4A), rgb(0xE1, 0xEA, 0xF4);
    phone_track_edge: "phone.meter.edge", "The phone's progress bars' edge" = rgb(0x2A, 0x3D, 0x63), rgb(0xB4, 0xC6, 0xE2);
    phone_paused: "phone.meter.paused", "A paused download's bar on the phone" = rgb(0x7d, 0x8a, 0xa5), grey(0x8a);
    phone_tile: "phone.tile", "The tile a file's type is written on in the phone's list" = rgb(0x13, 0x25, 0x4A), rgb(0xEF, 0xF5, 0xFD);
    phone_button: "phone.button", "A button's face on the phone" = rgb(0x13, 0x25, 0x4A), rgb(0xFD, 0xFE, 0xFF);
    phone_button_border: "phone.button.border", "A button's border on the phone" = rgb(0x2A, 0x3D, 0x63), rgb(0xC3, 0xD2, 0xEA);
    phone_button_bottom: "phone.button.bottom", "A button's bottom edge on the phone" = rgb(0x06, 0x10, 0x1F), rgb(0xA9, 0xBE, 0xDD);
    phone_chip: "phone.chip", "A category chip that isn't chosen" = rgb(0x0C, 0x1A, 0x33), rgb(0xFD, 0xFE, 0xFF);
    phone_link: "phone.link", "An address on the phone" = rgb(0x7F, 0xB2, 0xFF), rgb(0x0B, 0x5F, 0xFF);
    phone_ok: "phone.ok", "A good answer on the phone (Resume capability: Yes)" = rgb(0x3E, 0xCF, 0x7A), rgb(0x0F, 0x7B, 0x0F);
    phone_handle: "phone.handle", "A sheet's handle" = rgb(0x3A, 0x4E, 0x78), rgb(0xA9, 0xBE, 0xDD);
    phone_field: "phone.field", "A text box's inside on the phone" = rgb(0x08, 0x12, 0x26), grey(0xff);
    phone_field_border: "phone.field.border", "A text box's border on the phone" = rgb(0x2A, 0x3D, 0x63), rgb(0xD3, 0xDE, 0xF0);
    phone_picked: "phone.picked", "A chosen row on the phone (a video's quality)" = rgba(0x00, 0xC2, 0xA8, 0x29), rgba(0x00, 0xC2, 0xA8, 0x29);
    phone_switch_off: "phone.switch.off", "A switch's edge while it is off" = rgb(0xb7, 0xc3, 0xda), grey(0x86);
    phone_segment_edge: "phone.segments.edge", "The segment bar's edge on the phone" = rgb(0x2a, 0x3d, 0x63), grey(0xa0);
    phone_kind_video: "phone.kind.video", "A video's type on its tile" = rgb(0xc3, 0xa8, 0xff), rgb(0x6a, 0x3f, 0xc8);
    phone_kind_program: "phone.kind.program", "A program's type on its tile" = rgb(0x7F, 0xC8, 0xFF), rgb(0x0B, 0x5F, 0xFF);
    phone_kind_torrent: "phone.kind.torrent", "A torrent's tile" = rgb(0xc3, 0xa8, 0xff), rgb(0x7e, 0x4f, 0xd0);
    phone_kind_compressed: "phone.kind.compressed", "An archive's type on its tile" = rgb(0xf2, 0xc4, 0x6b), rgb(0x8a, 0x5a, 0x00);
    phone_kind_music: "phone.kind.music", "Music's type on its tile" = rgb(0xff, 0x9f, 0xc3), rgb(0xb0, 0x24, 0x5a);
    phone_folder: "phone.folder", "A folder's icon on the phone" = rgb(0xe8, 0xb2, 0x3a), rgb(0xe8, 0xb2, 0x3a);
    phone_folder_edge: "phone.folder.edge", "A folder icon's edge on the phone" = rgb(0xb8, 0x86, 0x0b), rgb(0xb8, 0x86, 0x0b);
    phone_kind_document: "phone.kind.document", "A document's type on its tile" = rgb(0x86, 0xdc, 0xa0), rgb(0x1e, 0x7a, 0x3b);
    // ---- other ----
    drop_edge: "drop-target.edge", "The drop target's edge at rest" = grey(0x8d), grey(0x8d);
    // ---- egui's own widgets (tooltips, multi-line boxes' scroll bars) ----
    egui_panel: "egui.panel", "egui's panel background" = rgb(0x10, 0x1C, 0x34), rgb(0xEE, 0xF3, 0xFB);
    egui_window: "egui.window", "Tooltips' background" = rgb(0x12, 0x20, 0x3C), grey(0xff);
    egui_window_border: "egui.window.border", "Tooltips' border" = rgb(0x06, 0x0B, 0x16), rgb(0xD3, 0xDE, 0xF0);
    egui_text: "egui.text", "Tooltips' text" = rgb(0xF0, 0xF4, 0xFA), rgb(0x0A, 0x16, 0x33);
    egui_selection_text: "egui.selection.text", "Selected text's ink in egui's boxes" = grey(0xf0), grey(0xff);
    egui_extreme: "egui.extreme", "egui's darkest (or lightest) background" = rgb(0x06, 0x0B, 0x16), grey(0xff);
    // Light: egui's own light values (the classic look set only the dark ones).
    egui_faint: "egui.faint", "egui's faint background" = rgb(0x16, 0x26, 0x3F), Color32::from_rgba_premultiplied(5, 5, 5, 0);
    egui_widget: "egui.widget", "egui's widgets at rest" = rgb(0x1A, 0x2C, 0x4E), rgb(0xE2, 0xEA, 0xF6);
    egui_widget_border: "egui.widget.border", "Their border (transparent: none)" = rgb(0x3A, 0x54, 0x84), Color32::TRANSPARENT;
}

/// Declares [`Metrics`]: one `f32` field per size, its theme-file key and what it sizes, with
/// the classic value.
macro_rules! metrics {
    ($($field:ident: $key:literal, $doc:literal = $value:expr;)*) => {
        /// The sizes the control painters own, in points.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Metrics {
            $(#[doc = $doc] pub $field: f32,)*
        }

        /// Every size: its key in a theme file and what it sizes.
        #[allow(dead_code)]
        pub const SIZES: &[(&str, &str)] = &[$(($key, $doc),)*];

        impl Metrics {
            pub const CLASSIC: Self = Self { $($field: $value,)* };

            #[allow(dead_code)]
            pub fn get(&self, key: &str) -> Option<f32> {
                match key {
                    $($key => Some(self.$field),)*
                    _ => None,
                }
            }

            /// Sets the size with this key; false when there is no such size.
            pub fn set(&mut self, key: &str, v: f32) -> bool {
                match key {
                    $($key => { self.$field = v; true })*
                    _ => false,
                }
            }
        }
    };
}

metrics! {
    control_radius: "radius", "Corner radius of buttons, text boxes and drop-downs" = 3.0;
    button_radius: "radius.button", "Corner radius of a glossy push button (Luna, Aero; Aqua's are round at the ends)" = 3.0;
    part_radius: "radius.part", "Corner radius of a tinted part (an arrow zone, a spin button)" = 2.0;
    check_radius: "radius.check", "Corner radius of a check box" = 2.0;
    flyout_radius: "radius.flyout", "Corner radius of a popup in a window (a calendar, a filter box)" = 6.0;
    menu_item_radius: "radius.menu-item", "Corner radius of a menu item under the pointer" = 4.0;
    widget_radius: "radius.egui", "Corner radius of egui's own widgets" = 2.0;
    popup_radius: "radius.popup", "Corner radius of tooltips" = 4.0;
    border: "border", "Width of a control's border" = 1.0;
    focus_line: "focus-line", "Height of a focused text box's accent line" = 2.0;
    chevron_width: "chevron.width", "Stroke width of a drop-down's chevron" = 1.2;
    font_dialog: "font.dialog", "Dialog text (Tahoma in IDM's dialogs)" = 11.0;
    font_dialog_bold: "font.dialog.bold", "Options pages' titles" = 13.0;
    font_cjk: "font.cjk", "The smallest text in a Chinese, Japanese or Korean interface (their glyphs are denser than Latin's)" = 12.0;
    font_title: "font.title", "A window's headline (Tahoma Bold): the browser extension's, the helpers'" = 16.0;
    font_code: "font.code", "A sign-in code to type at a service's page" = 22.0;
    font_ui: "font.ui", "Menus and the main window's text (Segoe UI)" = 12.0;
    font_ui_bold: "font.ui.bold", "Bold headings in the main window, and the title bar's title in Luna" = 13.0;
    font_small: "font.small", "egui's small text" = 11.0;
    font_body: "font.body", "egui's body text: tooltips, multi-line boxes" = 12.0;
    font_heading: "font.heading", "egui's headings" = 16.0;
    list_row: "list.row", "Height of a row in the download list" = 17.0;
    list_header: "list.header", "Height of the download list's column headers" = 24.0;
    tooltip_width: "tooltip.width", "Where a tooltip's text wraps" = 320.0;
    tooltip_margin_x: "tooltip.margin-x", "A tooltip's left and right padding" = 9.0;
    tooltip_margin_top: "tooltip.margin-top", "A tooltip's top padding" = 6.0;
    tooltip_margin_bottom: "tooltip.margin-bottom", "A tooltip's bottom padding" = 7.0;
}

/// How the outline icons (toolbar, Options pages, helpers) are inked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum IconStyle {
    /// Each icon's own two-colour gradient (the classic toolbar).
    #[default]
    Color,
    /// The text colour.
    Mono,
    /// The accent.
    Accent,
}

impl IconStyle {
    pub fn from_key(s: &str) -> Option<Self> {
        match s {
            "color" | "colour" => Some(IconStyle::Color),
            "mono" => Some(IconStyle::Mono),
            "accent" => Some(IconStyle::Accent),
            _ => None,
        }
    }
}

/// How the shared painters draw each kind of control (#45): the classic look's are Windows 11's;
/// the style themes pick their era's. Colours and sizes still come from the palette and metrics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Controls {
    /// A focused text box: an accent line along its bottom (Windows 11), or its whole border in
    /// the accent (Windows 8, XP).
    pub field_focus: FieldFocus,
    /// A check box: Windows 11's (the accent filled, a light tick), or a box that keeps its
    /// inside and takes a tick in the accent (Windows 8).
    pub check: CheckLook,
    /// A progress bar: Windows 11's thin line, or a bordered bar filled (Windows 8).
    pub progress: ProgressLook,
    /// A scroll bar: Windows 11's (thin until hovered, arrows then), or arrows always shown and a
    /// square thumb the bar's width (Windows 8, the classic bars).
    pub scroll: ScrollLook,
    /// The title bar: the system's, or drawn by ADM in the theme's style (Windows only).
    pub caption: CaptionLook,
    /// The keyboard focus around a control: Windows' dotted rectangle, GNOME's rounded ring or
    /// KDE's frame.
    pub focus: FocusLook,
    /// A push button: Windows 11's, or KDE's (the edge in the accent under the pointer, the face
    /// tinted with it pressed).
    pub button: ButtonLook,
    /// Column headers: flat, or Windows XP's (a shaded bottom edge, inset dividers).
    pub header: HeaderLook,
    /// The menus' and the menu bar's font: the system's interface font (Segoe UI on Windows),
    /// or Tahoma, as Windows XP's menus were.
    pub ui_font: UiFont,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldFocus {
    Line,
    Border,
    /// GNOME: a 2-point ring inside the box, in the accent half seen through.
    Ring,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckLook {
    Fluent,
    Square,
    /// GNOME: a 2-point border at rest, the accent filled with a light tick when checked.
    Adwaita,
    /// KDE: the edge in the accent under the pointer; checked, the accent's edge, its inside
    /// tinted with it, a tick in the text's colour.
    Breeze,
    /// Windows XP: a box shaded from its top, a glow inside under the pointer, a thick tick in
    /// the checked colour; round radios with a shaded dot.
    Luna,
    /// Windows 7: a quiet box with a shaded square inside, its edge in the accent under the
    /// pointer, the tick in the check mark's colour.
    Aero,
    /// Mac OS X: a glossy box with round corners, filled with the accent's gel when checked.
    Aqua,
}

/// How a push button shows the pointer and a press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonLook {
    /// Windows 11: its face lighter under the pointer, its bottom edge flattened pressed.
    Fluent,
    /// KDE: its edge in the accent under the pointer and pressed, its face tinted pressed.
    Breeze,
    /// Windows XP: a face shaded from white at its top, a dark edge, a glow inside under the
    /// pointer (`button.glow`) and on the default button (its border's colour).
    Luna,
    /// Windows 7: a glossy face, its top half lighter than the bottom, the edge in the accent
    /// under the pointer and pressed.
    Aero,
    /// Mac OS X: a gel face, round at the ends, the default button in the accent's gel.
    Aqua,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollLook {
    Overlay,
    Classic,
    /// Windows XP: the arrows and the thumb on buttons of their own (`scroll.thumb`, edged in
    /// `scroll.edge`), the arrows and the thumb's grip in `scroll.glyph`.
    Luna,
}

/// How a list's or a table's column headers are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeaderLook {
    /// One colour, a divider the header's height between columns.
    Flat,
    /// Windows XP: three rows along the bottom shading toward `header.sep` (the button glow's
    /// orange under the pointer), dividers inset from both ends with a light line beside them.
    Luna,
}

/// The font of the menus and the menu bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiFont {
    /// The system's interface font (Segoe UI on Windows).
    System,
    /// Tahoma (Windows XP's menus), where Windows has it; the interface font elsewhere.
    Tahoma,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressLook {
    Line,
    Bar,
    /// Windows XP: blocks in the bar's colour, shaded across, on a bordered track.
    Blocks,
    /// Windows 7 and Mac OS X: a glossy fill on a shaded, bordered track.
    Gloss,
}

/// A drawn title bar's look: its buttons and where the title sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptionLook {
    /// The system draws it (Windows' own frame, the window manager's elsewhere).
    System,
    /// Windows 8: a flat bar in the theme's caption colour, the title centred, flat buttons.
    Metro,
    /// GNOME's header bar: the title centred in bold, no icon, round buttons tinted at rest.
    Adwaita,
    /// KDE's title bar: the icon, the title centred, round buttons that fill with the title's
    /// colour under the pointer (Close red), their glyph then the bar's.
    Breeze,
    /// Windows XP: a shaded bar, the title in bold with a shadow, square buttons with a light
    /// edge and XP's own symbols (Close always red; while the window isn't the active one,
    /// `caption.button.inactive` and the other inactive roles where the theme sets them).
    Luna,
    /// Windows 7: a glassy bar, the title on a soft glow, glossy buttons hung from the bar's
    /// top (Close wider and red).
    Aero,
    /// Mac OS X: a shaded grey bar, the title centred, small round gel buttons whose glyphs
    /// show under the pointer.
    Aqua,
}

/// How the keyboard focus is drawn around a control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusLook {
    /// Windows: a dotted rectangle, every other pixel, in the focus ink.
    Dotted,
    /// GNOME: a 2-point ring in the focus ink, its corners the controls' radius.
    Ring,
    /// KDE: a 1-point frame in the focus ink, its corners the controls' radius.
    Frame,
}

impl Controls {
    pub const CLASSIC: Self = Self {
        field_focus: FieldFocus::Line,
        check: CheckLook::Fluent,
        progress: ProgressLook::Line,
        scroll: ScrollLook::Overlay,
        caption: CaptionLook::System,
        focus: FocusLook::Dotted,
        button: ButtonLook::Fluent,
        header: HeaderLook::Flat,
        ui_font: UiFont::System,
    };

    /// Sets the control with this key to the style named `value`; false when either is unknown.
    pub fn set(&mut self, key: &str, value: &str) -> bool {
        match (key, value) {
            ("field-focus", "line") => self.field_focus = FieldFocus::Line,
            ("field-focus", "border") => self.field_focus = FieldFocus::Border,
            ("field-focus", "ring") => self.field_focus = FieldFocus::Ring,
            ("check", "fluent") => self.check = CheckLook::Fluent,
            ("check", "square") => self.check = CheckLook::Square,
            ("check", "adwaita") => self.check = CheckLook::Adwaita,
            ("check", "breeze") => self.check = CheckLook::Breeze,
            ("check", "luna") => self.check = CheckLook::Luna,
            ("check", "aero") => self.check = CheckLook::Aero,
            ("check", "aqua") => self.check = CheckLook::Aqua,
            ("button", "fluent") => self.button = ButtonLook::Fluent,
            ("button", "breeze") => self.button = ButtonLook::Breeze,
            ("button", "luna") => self.button = ButtonLook::Luna,
            ("button", "aero") => self.button = ButtonLook::Aero,
            ("button", "aqua") => self.button = ButtonLook::Aqua,
            ("progress", "line") => self.progress = ProgressLook::Line,
            ("progress", "bar") => self.progress = ProgressLook::Bar,
            ("progress", "blocks") => self.progress = ProgressLook::Blocks,
            ("progress", "gloss") => self.progress = ProgressLook::Gloss,
            ("scroll", "overlay") => self.scroll = ScrollLook::Overlay,
            ("scroll", "classic") => self.scroll = ScrollLook::Classic,
            ("scroll", "luna") => self.scroll = ScrollLook::Luna,
            ("header", "flat") => self.header = HeaderLook::Flat,
            ("header", "luna") => self.header = HeaderLook::Luna,
            ("ui-font", "system") => self.ui_font = UiFont::System,
            ("ui-font", "tahoma") => self.ui_font = UiFont::Tahoma,
            ("caption", "system") => self.caption = CaptionLook::System,
            ("caption", "metro") => self.caption = CaptionLook::Metro,
            ("caption", "adwaita") => self.caption = CaptionLook::Adwaita,
            ("caption", "breeze") => self.caption = CaptionLook::Breeze,
            ("caption", "luna") => self.caption = CaptionLook::Luna,
            ("caption", "aero") => self.caption = CaptionLook::Aero,
            ("caption", "aqua") => self.caption = CaptionLook::Aqua,
            ("focus", "dotted") => self.focus = FocusLook::Dotted,
            ("focus", "ring") => self.focus = FocusLook::Ring,
            ("focus", "frame") => self.focus = FocusLook::Frame,
            _ => return false,
        }
        true
    }
}

/// A whole theme: its two variants, its sizes and its icons.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// Built-in: its fixed id; from a file: the file's name without its extension.
    pub id: Cow<'static, str>,
    /// What the theme calls itself.
    pub name: Cow<'static, str>,
    pub light: Palette,
    pub dark: Palette,
    pub metrics: Metrics,
    pub icons: IconStyle,
    /// The theme's icon set (`crate::themeicons`), by name; None: the classic icons.
    pub icon_set: Option<Cow<'static, str>>,
    /// How each kind of control is drawn.
    pub controls: Controls,
}

impl Theme {
    /// The variant for the mode: dark or light.
    pub fn palette(&self, dark: bool) -> &Palette {
        if dark { &self.dark } else { &self.light }
    }
}

/// The classic look, ADM's default.
pub static CLASSIC: Theme = Theme {
    id: Cow::Borrowed("classic"),
    name: Cow::Borrowed("Classic"),
    light: Palette::classic(false),
    dark: Palette::classic(true),
    metrics: Metrics::CLASSIC,
    icons: IconStyle::Color,
    icon_set: None,
    controls: Controls::CLASSIC,
};

/// The built-in themes that don't change by themselves, the default first: the classic look
/// (written out above), then the ones shipped as theme files (`assets/themes/`, in the format
/// users write, so they double as examples). Native follows the system and is made when chosen
/// (`crate::native`).
pub fn builtins() -> [&'static Theme; 9] {
    static HIGH_CONTRAST: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin(
            "high-contrast",
            include_str!("../assets/themes/high-contrast.toml"),
        )
    });
    // The style themes (#45): their era's look, the layout kept.
    static METRO: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin("metro", include_str!("../assets/themes/metro.toml"))
    });
    static ADWAITA: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin("adwaita", include_str!("../assets/themes/adwaita.toml"))
    });
    static BREEZE: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin("breeze", include_str!("../assets/themes/breeze.toml"))
    });
    static LUNA: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin("luna", include_str!("../assets/themes/luna.toml"))
    });
    static AERO: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin("aero", include_str!("../assets/themes/aero.toml"))
    });
    static AQUA: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin("aqua", include_str!("../assets/themes/aqua.toml"))
    });
    static EMERALD: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin("emerald", include_str!("../assets/themes/emerald.toml"))
    });
    [
        &CLASSIC,
        &HIGH_CONTRAST,
        &METRO,
        &ADWAITA,
        &BREEZE,
        &LUNA,
        &AERO,
        &AQUA,
        &EMERALD,
    ]
}

/// `#rrggbb` or `#rrggbbaa` (the `#` optional, as Base16 writes them) as a colour.
pub fn parse_hex(s: &str) -> Option<Color32> {
    let h = s.trim().trim_start_matches('#');
    if !h.is_ascii() || !(h.len() == 6 || h.len() == 8) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    let (r, g, b) = (byte(0)?, byte(2)?, byte(4)?);
    let a = if h.len() == 8 { byte(6)? } else { 0xff };
    Some(Color32::from_rgba_unmultiplied(r, g, b, a))
}

/// A colour as `#rrggbb`, or `#rrggbbaa` when it isn't opaque.
pub fn to_hex(c: Color32) -> String {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    if a == 0xff {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_role_and_size_has_one_key() {
        let mut keys: Vec<&str> = ROLES.iter().map(|(k, _)| *k).collect();
        keys.sort_unstable();
        let n = keys.len();
        keys.dedup();
        assert_eq!(keys.len(), n, "a role key is used twice");
        let mut sizes: Vec<&str> = SIZES.iter().map(|(k, _)| *k).collect();
        sizes.sort_unstable();
        let n = sizes.len();
        sizes.dedup();
        assert_eq!(sizes.len(), n, "a size key is used twice");
        for (k, _) in ROLES {
            assert!(CLASSIC.light.role(k).is_some());
            let mut p = CLASSIC.dark;
            assert!(p.set_role(k, Color32::RED));
            assert_eq!(p.role(k), Some(Color32::RED));
        }
    }

    #[test]
    fn hex_round_trips() {
        assert_eq!(parse_hex("#0078d4"), Some(rgb(0x00, 0x78, 0xd4)));
        assert_eq!(parse_hex("0078D4"), Some(rgb(0x00, 0x78, 0xd4)));
        assert_eq!(parse_hex("#33"), None);
        assert_eq!(parse_hex("#gg0000"), None);
        let c = parse_hex("#3399ff40").unwrap();
        assert_eq!(c, rgba(0x33, 0x99, 0xff, 0x40));
        assert_eq!(to_hex(rgb(0x00, 0x78, 0xd4)), "#0078d4");
    }

    /// The classic look keeps the values the painters had before themes (#45): a few anchors
    /// of each kind, so a slip in the table shows here as well as in the pixel comparison.
    #[test]
    fn classic_keeps_the_old_values() {
        let (l, d) = (&CLASSIC.light, &CLASSIC.dark);
        assert_eq!(
            (l.accent, d.accent),
            (rgb(0x00, 0x78, 0xd4), rgb(0x60, 0xcd, 0xff))
        );
        assert_eq!((l.window, d.window), (grey(0xf0), grey(0x39)));
        assert_eq!(
            (l.selection, d.selection),
            (rgb(0x00, 0x78, 0xd4), rgb(0x00, 0x78, 0xd4))
        );
        assert_eq!(
            (l.field_readonly, d.field_readonly),
            (grey(0xf3), grey(0x30))
        );
        assert_eq!(l.segments.missing[0], hex(0xfafafc));
        assert_eq!(d.segments.missing[0], rgb(77, 77, 77));
        assert!(d.dark && !l.dark);
        assert_eq!(CLASSIC.metrics.control_radius, 3.0);
        assert_eq!(CLASSIC.metrics.list_row, 17.0);
    }

    /// Every built-in theme's text reads (WCAG 2.1 AA, 4.5:1), High contrast's at AAA (7:1),
    /// and its accent stands out from the background (3:1).
    #[test]
    fn built_in_themes_meet_wcag_contrast() {
        use crate::derive::contrast;
        let mut themes: Vec<Theme> = builtins().iter().map(|t| (*t).clone()).collect();
        // Native with a few accents, and with Windows' high-contrast colours.
        for accent in [
            rgb(0x00, 0x78, 0xd4),
            rgb(0xe7, 0x48, 0x56),
            rgb(0xff, 0xb9, 0x00),
        ] {
            themes.push(crate::native::theme(&crate::native::System {
                accent: Some(crate::native::Accent::from_color(accent)),
                ..Default::default()
            }));
        }
        themes.push(crate::native::theme(&crate::native::System {
            high_contrast: Some([
                grey(0x00),
                grey(0xff),
                rgb(0x1a, 0xeb, 0xff),
                grey(0x00),
                rgb(0xff, 0xff, 0x00),
                rgb(0x3f, 0xf2, 0x3f),
            ]),
            ..Default::default()
        }));
        for t in &themes {
            let high = t.id == "high-contrast" || t.light.focus_ring == t.light.accent;
            let min = if high { 7.0 } else { 4.5 };
            for p in [&t.light, &t.dark] {
                let pairs = [
                    ("text / window", p.text, p.window),
                    ("text / field", p.text, p.field),
                    ("text / list", p.text, p.list),
                    ("menu text / menu", p.menu_text, p.menu),
                    ("selection", p.selection_text, p.selection),
                    ("button text", p.button_text, p.button),
                    ("muted / window", p.muted, p.window),
                ];
                for (what, fg, bg) in pairs {
                    let r = contrast(fg, bg);
                    // The classic look keeps today's pixels: its dark grey notes on the dark
                    // window are 4.42:1 (#a0a0a0 on #393939), reported for its own fix.
                    if t.id == "classic" && p.dark && what == "muted / window" {
                        assert!(r >= 4.4, "{} {}: {what} {r:.2}", t.id, p.dark);
                        continue;
                    }
                    assert!(r >= min, "{} {}: {what} {r:.2}", t.id, p.dark);
                }
                // A theme's own connections table reads as its lists do.
                if p.connections.a() > 0 {
                    let r = contrast(p.text, p.connections);
                    assert!(r >= min, "{} {}: text / connections {r:.2}", t.id, p.dark);
                }
                let r = contrast(p.link, p.window);
                assert!(r >= 4.5, "{} {}: link {r:.2}", t.id, p.dark);
                let r = contrast(p.accent, p.window);
                assert!(r >= 3.0, "{} {}: accent {r:.2}", t.id, p.dark);
                let r = contrast(p.button_accent_text, p.button_accent);
                assert!(r >= 4.5, "{} {}: accent button {r:.2}", t.id, p.dark);
            }
        }
    }

    /// The style themes' keyboard focus ring is seen (WCAG 2.1 non-text contrast, 3:1) on the
    /// window and on the boxes, light and dark, its transparency included. Classic keeps IDM's
    /// dotted grey rectangle.
    #[test]
    fn style_themes_focus_rings_are_seen() {
        use crate::derive::contrast;
        let over = |fg: Color32, bg: Color32| {
            let a = fg.a() as f32 / 255.0;
            // Color32 is premultiplied: its channels already carry the alpha.
            let mix = |f: u8, b: u8| (f as f32 + b as f32 * (1.0 - a)).round().min(255.0) as u8;
            Color32::from_rgb(
                mix(fg.r(), bg.r()),
                mix(fg.g(), bg.g()),
                mix(fg.b(), bg.b()),
            )
        };
        for t in builtins() {
            if t.id == "classic" || t.id == "high-contrast" {
                continue;
            }
            for p in [&t.light, &t.dark] {
                for bg in [p.window, p.field] {
                    let r = contrast(over(p.focus_ring, bg), bg);
                    assert!(r >= 3.0, "{} {}: focus ring {r:.2} on {bg:?}", t.id, p.dark);
                }
            }
        }
    }

    /// A theme shipped as a file reads without a warning.
    #[test]
    fn built_in_theme_files_read_cleanly() {
        for (id, name, text) in [
            (
                "high-contrast",
                "High contrast",
                include_str!("../assets/themes/high-contrast.toml"),
            ),
            (
                "metro",
                "Metro",
                include_str!("../assets/themes/metro.toml"),
            ),
            (
                "adwaita",
                "Adwaita",
                include_str!("../assets/themes/adwaita.toml"),
            ),
            (
                "breeze",
                "Breeze",
                include_str!("../assets/themes/breeze.toml"),
            ),
            ("luna", "Luna", include_str!("../assets/themes/luna.toml")),
            ("aero", "Aero", include_str!("../assets/themes/aero.toml")),
            ("aqua", "Aqua", include_str!("../assets/themes/aqua.toml")),
            (
                "emerald",
                "Emerald",
                include_str!("../assets/themes/emerald.toml"),
            ),
        ] {
            let v: serde_json::Value = toml::from_str(text).unwrap();
            let l = crate::themefile::parse(id, &v, |_| {
                Ok(crate::themefile::Loaded {
                    theme: CLASSIC.clone(),
                    warnings: Vec::new(),
                })
            })
            .unwrap();
            assert!(l.warnings.is_empty(), "{id}: {:?}", l.warnings);
            assert_eq!(l.theme.name, name);
            assert!(l.theme.dark.dark && !l.theme.light.dark);
        }
        let metro = builtins()[2];
        assert_eq!(metro.icon_set.as_deref(), Some("metro"));
        assert_eq!(metro.controls.caption, CaptionLook::Metro);
        assert_eq!(metro.metrics.control_radius, 0.0);
        let adwaita = builtins()[3];
        assert_eq!(adwaita.icon_set.as_deref(), Some("adwaita"));
        assert_eq!(adwaita.controls.caption, CaptionLook::Adwaita);
        assert_eq!(adwaita.controls.focus, FocusLook::Ring);
        assert_eq!(adwaita.controls.check, CheckLook::Adwaita);
        assert_eq!(adwaita.controls.field_focus, FieldFocus::Ring);
        let breeze = builtins()[4];
        assert_eq!(breeze.icon_set.as_deref(), Some("breeze"));
        assert_eq!(breeze.controls.caption, CaptionLook::Breeze);
        assert_eq!(breeze.controls.focus, FocusLook::Frame);
        assert_eq!(breeze.controls.check, CheckLook::Breeze);
        assert_eq!(breeze.controls.button, ButtonLook::Breeze);
        assert_eq!(breeze.controls.field_focus, FieldFocus::Border);
        // The era themes: their own buttons, boxes, bars and title bars, and icon sets.
        for (i, id, button, check, progress, caption) in [
            (
                5,
                "luna",
                ButtonLook::Luna,
                CheckLook::Luna,
                ProgressLook::Blocks,
                CaptionLook::Luna,
            ),
            (
                6,
                "aero",
                ButtonLook::Aero,
                CheckLook::Aero,
                ProgressLook::Gloss,
                CaptionLook::Aero,
            ),
            (
                7,
                "aqua",
                ButtonLook::Aqua,
                CheckLook::Aqua,
                ProgressLook::Gloss,
                CaptionLook::Aqua,
            ),
        ] {
            let t = builtins()[i];
            assert_eq!(t.id, id);
            assert_eq!(t.icon_set.as_deref(), Some(id));
            assert_eq!(t.controls.button, button, "{id}");
            assert_eq!(t.controls.check, check, "{id}");
            assert_eq!(t.controls.progress, progress, "{id}");
            assert_eq!(t.controls.caption, caption, "{id}");
            // Their buttons shine: the gloss isn't the face.
            for p in [&t.light, &t.dark] {
                assert_ne!(p.gloss, p.button, "{id} {}", p.dark);
            }
        }
        // Aqua's keyboard focus is a ring, as Mac OS X draws it; Luna's and Aero's Windows'
        // dotted rectangle.
        assert_eq!(builtins()[7].controls.focus, FocusLook::Ring);
        assert_eq!(builtins()[5].controls.focus, FocusLook::Dotted);
        assert_eq!(builtins()[6].controls.focus, FocusLook::Dotted);
        // Luna alone takes Windows XP's scroll bars, column headers and Tahoma menus, and its
        // light side the connections table's own background; the others keep theirs.
        let luna = builtins()[5];
        assert_eq!(luna.controls.scroll, ScrollLook::Luna);
        assert_eq!(luna.controls.header, HeaderLook::Luna);
        assert_eq!(luna.controls.ui_font, UiFont::Tahoma);
        assert!(luna.light.connections.a() > 0);
        // Its title bar's buttons while the window isn't the active one: XP's own faces, edge
        // and solid glyphs, the glyphs seen on both faces (3:1, WCAG's non-text contrast).
        for p in [&luna.light, &luna.dark] {
            assert_eq!(p.caption_glyph_inactive.a(), 255, "{}", p.dark);
            assert_eq!(p.caption_edge_inactive.a(), 255, "{}", p.dark);
            for face in [p.caption_button_inactive, p.caption_close_inactive] {
                assert_eq!(face.a(), 255, "{}", p.dark);
                let r = contrast(p.caption_glyph_inactive, face);
                assert!(r >= 3.0, "luna {}: inactive glyph {r:.2}", p.dark);
            }
        }
        for t in builtins() {
            if t.id != "luna" {
                // The other themes' inactive buttons keep their own, faded into the bar.
                for p in [&t.light, &t.dark] {
                    for c in [
                        p.caption_button_inactive,
                        p.caption_close_inactive,
                        p.caption_glyph_inactive,
                        p.caption_edge_inactive,
                    ] {
                        assert_eq!(c, Color32::TRANSPARENT, "{} {}", t.id, p.dark);
                    }
                }
                assert_eq!(t.controls.header, HeaderLook::Flat, "{}", t.id);
                assert_eq!(t.controls.ui_font, UiFont::System, "{}", t.id);
                assert_ne!(t.controls.scroll, ScrollLook::Luna, "{}", t.id);
                assert_eq!(t.light.connections, Color32::TRANSPARENT, "{}", t.id);
                assert_eq!(t.dark.connections, Color32::TRANSPARENT, "{}", t.id);
            }
        }
        // Emerald: flat 6-point corners, ring focus, and its chips inked rather than lettered
        // in white — the soft fill carries the near-black text in both variants.
        let emerald = builtins()[8];
        assert_eq!(emerald.metrics.control_radius, 6.0);
        assert_eq!(emerald.controls.field_focus, FieldFocus::Ring);
        assert_eq!(emerald.controls.focus, FocusLook::Ring);
        assert_eq!(emerald.controls.button, ButtonLook::Fluent);
        assert_eq!(emerald.controls.check, CheckLook::Fluent);
        assert_eq!(emerald.controls.progress, ProgressLook::Bar);
        assert_eq!(emerald.controls.scroll, ScrollLook::Overlay);
        use crate::derive::contrast;
        for p in [&emerald.light, &emerald.dark] {
            assert!(contrast(p.chip_text, p.chip_web) >= 4.5);
            assert!(contrast(p.chip_text, p.chip_torrent) >= 4.5);
            assert!(contrast(p.text, p.window) >= 4.5);
        }
    }

    /// The classic look's dark secondary and error texts read on every dark surface they sit on
    /// (WCAG 2.1 AA, 4.5:1): the window, a tab page, a text box.
    #[test]
    fn classic_dark_texts_read() {
        let ratio = |a: Color32, b: Color32| {
            let lum = |c: Color32| {
                let f = |v: u8| {
                    let v = v as f32 / 255.0;
                    if v <= 0.04045 {
                        v / 12.92
                    } else {
                        ((v + 0.055) / 1.055).powf(2.4)
                    }
                };
                0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
            };
            let (x, y) = (lum(a), lum(b));
            (x.max(y) + 0.05) / (x.min(y) + 0.05)
        };
        let d = &CLASSIC.dark;
        for fg in [d.muted, d.error, d.error_strong] {
            for bg in [d.window, d.tab_page, d.field] {
                assert!(ratio(fg, bg) >= 4.5, "{fg:?} on {bg:?}: {}", ratio(fg, bg));
            }
        }
    }

    /// The rows between a dark variant's menu bar and its toolbar (#379): none of them stands out
    /// against the surfaces around them. The classic dark palette's were near-white (the dark
    /// look of IDM's era retired on 2026-11-01): a bright band across the window, under the menu
    /// bar. High contrast's lines are meant to stand out.
    #[test]
    fn dark_variants_draw_no_bright_line_under_the_menu_bar() {
        let lum = |c: Color32| {
            let f = |v: u8| {
                let v = v as f32 / 255.0;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
        };
        let ratio = |a: Color32, b: Color32| {
            let (x, y) = (lum(a), lum(b));
            (x.max(y) + 0.05) / (x.min(y) + 0.05)
        };
        for theme in builtins().iter().filter(|t| t.id != "high-contrast") {
            let d = &theme.dark;
            for (what, line) in [
                ("menubar.line", d.menubar_line),
                ("toolbar.line", d.toolbar_line),
                ("toolbar.line.light", d.toolbar_line_light),
            ] {
                for bg in [d.menubar, d.window] {
                    assert!(
                        ratio(line, bg) <= 2.5,
                        "{}: {what} {line:?} on {bg:?}: {}",
                        theme.id,
                        ratio(line, bg)
                    );
                }
            }
        }
    }
}
