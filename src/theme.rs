//! Warm palette for the approved light design and its dark counterpart.
//! All colors are opaque RGB u32 values for `gpui_x::rgb`.
//!
//! The active theme follows the Windows app appearance (light/dark). The
//! titlebar switch updates the palette immediately; a later system appearance
//! change brings the window back in sync with Windows.

pub const WINDOW_W: f32 = 560.0;
pub const WINDOW_H: f32 = 360.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    /// Map GPUI's platform appearance to our two-state design.
    pub fn from_appearance(appearance: gpui_x::WindowAppearance) -> Self {
        match appearance {
            gpui_x::WindowAppearance::Dark | gpui_x::WindowAppearance::VibrantDark => Self::Dark,
            gpui_x::WindowAppearance::Light | gpui_x::WindowAppearance::VibrantLight => Self::Light,
        }
    }

    pub fn palette(self) -> &'static Palette {
        match self {
            Self::Light => &LIGHT,
            Self::Dark => &DARK,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }
}

/// Complete set of colors used by the UI. Light and dark palettes expose the
/// same fields so every element can switch without conditionals in rendering.
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: u32,
    pub surface: u32,
    pub surface_hover: u32,
    pub text: u32,
    pub text_strong: u32,
    pub text_muted: u32,
    pub text_faint: u32,
    pub border: u32,
    pub border_strong: u32,
    pub border_soft: u32,

    pub blue: u32,
    pub blue_hover: u32,
    pub blue_icon: u32,

    pub disabled_bg: u32,
    pub disabled_border: u32,
    pub disabled_text: u32,
    pub disabled_icon: u32,

    pub off_bg: u32,
    pub off_fg: u32,
    pub off_badge: u32,
    pub on_bg: u32,
    pub on_fg: u32,
    pub on_badge: u32,
    pub wait_bg: u32,
    pub wait_fg: u32,
    pub wait_badge: u32,
    pub wait_status: u32,
    pub run_status: u32,
    pub danger: u32,
    pub badge_text: u32,

    pub menu_bg: u32,
    pub menu_hover: u32,
    pub menu_separator: u32,

    pub title_text: u32,
    pub title_icon: u32,
    pub title_button_icon: u32,
    pub title_min_hover: u32,
    pub title_close_hover: u32,
    pub section_label: u32,

    pub combo_icon: u32,
    pub combo_chevron: u32,
    pub combo_alert: u32,
    pub combo_scan_icon: u32,
    pub combo_scan_chevron: u32,
    pub combo_scanning_bg: u32,
    pub combo_hover_bg: u32,
    pub outline_icon: u32,

    pub toggle_track: u32,
    pub toggle_border: u32,
    pub toggle_selected_bg: u32,
    pub toggle_selected_fg: u32,
    pub toggle_idle_fg: u32,
    pub toggle_hover_bg: u32,
}

/// Light palette, unchanged from the approved warm design.
pub const LIGHT: Palette = Palette {
    bg: 0xF7F6F2,
    surface: 0xFCFBF9,
    surface_hover: 0xF1F0EC,
    text: 0x1E1D1B,
    text_strong: 0x242320,
    text_muted: 0x6B6963,
    text_faint: 0x9A9791,
    border: 0xE3E2DE,
    border_strong: 0xD2D0CA,
    border_soft: 0xEBEAE6,

    blue: 0x036DC3,
    blue_hover: 0x005EAE,
    blue_icon: 0xFFFFFF,

    disabled_bg: 0xF8F7F3,
    disabled_border: 0xE6E5E1,
    disabled_text: 0xA3A19C,
    disabled_icon: 0xB1AFA9,

    off_bg: 0xF7DEDB,
    off_fg: 0x9E2A26,
    off_badge: 0xCB3532,
    on_bg: 0xD9ECDD,
    on_fg: 0x1E6B3C,
    on_badge: 0x2A955D,
    wait_bg: 0xF8E8CE,
    wait_fg: 0x8A5A0B,
    wait_badge: 0xD79316,
    wait_status: 0x8A5A0B,
    run_status: 0x3F5D4A,
    danger: 0x9E2A26,
    badge_text: 0xFFFFFF,

    menu_bg: 0xFCFBF9,
    menu_hover: 0xF1F0EC,
    menu_separator: 0xE9E8E3,

    title_text: 0x383632,
    title_icon: 0x6C6963,
    title_button_icon: 0x403E3A,
    title_min_hover: 0xEDECE8,
    title_close_hover: 0xEFDAD7,
    section_label: 0x5E5C57,

    combo_icon: 0x5E5B55,
    combo_chevron: 0x6A6862,
    combo_alert: 0x9A9791,
    combo_scan_icon: 0x9A9791,
    combo_scan_chevron: 0xB8B5AF,
    combo_scanning_bg: 0xF4F3EF,
    combo_hover_bg: 0xFFFFFF,
    outline_icon: 0x4A4843,

    toggle_track: 0xF2F0EC,
    toggle_border: 0xE1DED8,
    toggle_selected_bg: 0x0B84E6,
    toggle_selected_fg: 0xFFFFFF,
    toggle_idle_fg: 0x7A766F,
    toggle_hover_bg: 0xE8E5DF,
};

/// Warm charcoal dark palette: same layout and accent blue, with softened
/// surfaces and accessible light text for dark Windows sessions.
pub const DARK: Palette = Palette {
    bg: 0x181816,
    surface: 0x242321,
    surface_hover: 0x2E2C29,
    text: 0xF0EDE7,
    text_strong: 0xFAF8F3,
    text_muted: 0xB3AEA6,
    text_faint: 0x837E76,
    border: 0x3D3A35,
    border_strong: 0x5B564E,
    border_soft: 0x302E2A,

    blue: 0x0D7BD9,
    blue_hover: 0x268FEB,
    blue_icon: 0xFFFFFF,

    disabled_bg: 0x252422,
    disabled_border: 0x36332F,
    disabled_text: 0x716D66,
    disabled_icon: 0x726E67,

    off_bg: 0x3B2422,
    off_fg: 0xFFB4AE,
    off_badge: 0xC94440,
    on_bg: 0x1C3326,
    on_fg: 0x8FDCAE,
    on_badge: 0x2C8F58,
    wait_bg: 0x392D1B,
    wait_fg: 0xF0C47C,
    wait_badge: 0xB37D1B,
    wait_status: 0xE5C38B,
    run_status: 0xA8C9B2,
    danger: 0xFF9E98,
    badge_text: 0xFFFFFF,

    menu_bg: 0x242321,
    menu_hover: 0x302E2B,
    menu_separator: 0x393631,

    title_text: 0xE8E4DD,
    title_icon: 0xA9A49C,
    title_button_icon: 0xD0CCC4,
    title_min_hover: 0x2D2C29,
    title_close_hover: 0x4A2A27,
    section_label: 0xB6B1A9,

    combo_icon: 0xC4BFB7,
    combo_chevron: 0xAAA69E,
    combo_alert: 0x938F88,
    combo_scan_icon: 0x8E8A84,
    combo_scan_chevron: 0x79756F,
    combo_scanning_bg: 0x282725,
    combo_hover_bg: 0x2D2B28,
    outline_icon: 0xCFCBC3,

    toggle_track: 0x24262A,
    toggle_border: 0x3A3D42,
    toggle_selected_bg: 0x1689EC,
    toggle_selected_fg: 0xFFFFFF,
    toggle_idle_fg: 0xAAA9A7,
    toggle_hover_bg: 0x303236,
};

/// Blend two packed RGB colors. Used for the theme cross-fade and the sliding
/// toggle labels.
pub fn lerp_color(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let channel = |shift: u32| -> u32 {
        let ca = ((a >> shift) & 0xFF) as f32;
        let cb = ((b >> shift) & 0xFF) as f32;
        ((ca + (cb - ca) * t).round() as u32).clamp(0, 255) << shift
    };
    channel(16) | channel(8) | channel(0)
}

impl Palette {
    /// Interpolate every color between two palettes for the smooth light/dark
    /// transition. `t = 0` returns `self`, `t = 1` returns `other`.
    pub fn lerp(self, other: Palette, t: f32) -> Palette {
        let t = t.clamp(0.0, 1.0);
        Palette {
            bg: lerp_color(self.bg, other.bg, t),
            surface: lerp_color(self.surface, other.surface, t),
            surface_hover: lerp_color(self.surface_hover, other.surface_hover, t),
            text: lerp_color(self.text, other.text, t),
            text_strong: lerp_color(self.text_strong, other.text_strong, t),
            text_muted: lerp_color(self.text_muted, other.text_muted, t),
            text_faint: lerp_color(self.text_faint, other.text_faint, t),
            border: lerp_color(self.border, other.border, t),
            border_strong: lerp_color(self.border_strong, other.border_strong, t),
            border_soft: lerp_color(self.border_soft, other.border_soft, t),
            blue: lerp_color(self.blue, other.blue, t),
            blue_hover: lerp_color(self.blue_hover, other.blue_hover, t),
            blue_icon: lerp_color(self.blue_icon, other.blue_icon, t),
            disabled_bg: lerp_color(self.disabled_bg, other.disabled_bg, t),
            disabled_border: lerp_color(self.disabled_border, other.disabled_border, t),
            disabled_text: lerp_color(self.disabled_text, other.disabled_text, t),
            disabled_icon: lerp_color(self.disabled_icon, other.disabled_icon, t),
            off_bg: lerp_color(self.off_bg, other.off_bg, t),
            off_fg: lerp_color(self.off_fg, other.off_fg, t),
            off_badge: lerp_color(self.off_badge, other.off_badge, t),
            on_bg: lerp_color(self.on_bg, other.on_bg, t),
            on_fg: lerp_color(self.on_fg, other.on_fg, t),
            on_badge: lerp_color(self.on_badge, other.on_badge, t),
            wait_bg: lerp_color(self.wait_bg, other.wait_bg, t),
            wait_fg: lerp_color(self.wait_fg, other.wait_fg, t),
            wait_badge: lerp_color(self.wait_badge, other.wait_badge, t),
            wait_status: lerp_color(self.wait_status, other.wait_status, t),
            run_status: lerp_color(self.run_status, other.run_status, t),
            danger: lerp_color(self.danger, other.danger, t),
            badge_text: lerp_color(self.badge_text, other.badge_text, t),
            menu_bg: lerp_color(self.menu_bg, other.menu_bg, t),
            menu_hover: lerp_color(self.menu_hover, other.menu_hover, t),
            menu_separator: lerp_color(self.menu_separator, other.menu_separator, t),
            title_text: lerp_color(self.title_text, other.title_text, t),
            title_icon: lerp_color(self.title_icon, other.title_icon, t),
            title_button_icon: lerp_color(self.title_button_icon, other.title_button_icon, t),
            title_min_hover: lerp_color(self.title_min_hover, other.title_min_hover, t),
            title_close_hover: lerp_color(self.title_close_hover, other.title_close_hover, t),
            section_label: lerp_color(self.section_label, other.section_label, t),
            combo_icon: lerp_color(self.combo_icon, other.combo_icon, t),
            combo_chevron: lerp_color(self.combo_chevron, other.combo_chevron, t),
            combo_alert: lerp_color(self.combo_alert, other.combo_alert, t),
            combo_scan_icon: lerp_color(self.combo_scan_icon, other.combo_scan_icon, t),
            combo_scan_chevron: lerp_color(self.combo_scan_chevron, other.combo_scan_chevron, t),
            combo_scanning_bg: lerp_color(self.combo_scanning_bg, other.combo_scanning_bg, t),
            combo_hover_bg: lerp_color(self.combo_hover_bg, other.combo_hover_bg, t),
            outline_icon: lerp_color(self.outline_icon, other.outline_icon, t),
            toggle_track: lerp_color(self.toggle_track, other.toggle_track, t),
            toggle_border: lerp_color(self.toggle_border, other.toggle_border, t),
            toggle_selected_bg: lerp_color(self.toggle_selected_bg, other.toggle_selected_bg, t),
            toggle_selected_fg: lerp_color(self.toggle_selected_fg, other.toggle_selected_fg, t),
            toggle_idle_fg: lerp_color(self.toggle_idle_fg, other.toggle_idle_fg, t),
            toggle_hover_bg: lerp_color(self.toggle_hover_bg, other.toggle_hover_bg, t),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_x::WindowAppearance;

    #[test]
    fn system_appearance_maps_to_theme_mode() {
        assert_eq!(ThemeMode::from_appearance(WindowAppearance::Light), ThemeMode::Light);
        assert_eq!(ThemeMode::from_appearance(WindowAppearance::Dark), ThemeMode::Dark);
        assert_eq!(ThemeMode::from_appearance(WindowAppearance::VibrantLight), ThemeMode::Light);
        assert_eq!(ThemeMode::from_appearance(WindowAppearance::VibrantDark), ThemeMode::Dark);
    }

    #[test]
    fn dark_palette_is_dark_and_distinct_from_light() {
        assert!(DARK.bg != LIGHT.bg);
        assert!(DARK.surface != DARK.bg);
        assert!(ThemeMode::Dark.is_dark());
        assert!(!ThemeMode::Light.is_dark());
        assert_eq!(ThemeMode::Dark.palette().bg, DARK.bg);
        assert_eq!(ThemeMode::Light.palette().bg, LIGHT.bg);
    }

    #[test]
    fn toggle_selected_and_palette_values_are_mode_specific() {
        assert_eq!(ThemeMode::Light.as_str(), "light");
        assert_eq!(ThemeMode::Dark.as_str(), "dark");
        assert!(LIGHT.toggle_selected_bg != DARK.toggle_selected_bg);
        assert!(DARK.toggle_track != LIGHT.toggle_track);
        assert!(DARK.title_close_hover != LIGHT.title_close_hover);
    }

    #[test]
    fn palette_lerp_hits_both_ends_and_midpoint() {
        assert_eq!(lerp_color(0x102030, 0xF0E0D0, 0.0), 0x102030);
        assert_eq!(lerp_color(0x102030, 0xF0E0D0, 1.0), 0xF0E0D0);
        assert_eq!(lerp_color(0x000000, 0xFFFFFF, 0.5), 0x808080);
        assert_eq!(LIGHT.lerp(DARK, 0.0).bg, LIGHT.bg);
        assert_eq!(LIGHT.lerp(DARK, 1.0).bg, DARK.bg);
        assert_eq!(LIGHT.lerp(DARK, 0.5).toggle_selected_fg, 0xFFFFFF);
        assert_eq!(LIGHT.lerp(DARK, 0.5).title_close_hover, lerp_color(LIGHT.title_close_hover, DARK.title_close_hover, 0.5));
    }
}
