//! Warm palette for the approved light design and its dark counterpart.
//! All colors are opaque RGB u32 values for `gpui_x::rgb`.
//!
//! The active theme follows the Windows app appearance (light/dark). The
//! titlebar switch updates the palette immediately; a later system appearance
//! change brings the window back in sync with Windows.

pub const WINDOW_W: f32 = 560.0;
pub const WINDOW_H: f32 = 312.0;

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
    pub off_border: u32,
    pub off_badge: u32,
    pub on_bg: u32,
    pub on_fg: u32,
    pub on_border: u32,
    pub on_badge: u32,
    pub wait_bg: u32,
    pub wait_fg: u32,
    pub wait_border: u32,
    pub wait_badge: u32,
    pub wait_status: u32,
    pub run_status: u32,
    pub danger: u32,
    pub badge_text: u32,

    pub menu_bg: u32,
    pub menu_hover: u32,
    pub menu_separator: u32,

    pub titlebar_bg: u32,
    pub titlebar_border: u32,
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

/// Windows 11 Fluent Design Light palette with calm, accessible semantic tones.
pub const LIGHT: Palette = Palette {
    bg: 0xFAFAFA,
    surface: 0xFFFFFF,
    surface_hover: 0xF3F3F3,
    text: 0x1A1A1A,
    text_strong: 0x1A1A1A,
    text_muted: 0x616161,
    text_faint: 0x8F8F8F,
    border: 0xE5E5E5,
    border_strong: 0xCCCCCC,
    border_soft: 0xECECEC,

    blue: 0x0067C0,
    blue_hover: 0x005AA8,
    blue_icon: 0xFFFFFF,

    disabled_bg: 0xF5F5F5,
    disabled_border: 0xE6E6E6,
    disabled_text: 0x9E9E9E,
    disabled_icon: 0xA8A8A8,

    off_bg: 0xFBE4E6,
    off_fg: 0xA4262C,
    off_border: 0xF3CDD0,
    off_badge: 0xC42B1C,
    on_bg: 0xDFF3E4,
    on_fg: 0x166534,
    on_border: 0xC4E5CC,
    on_badge: 0x248249,
    wait_bg: 0xFDF2D0,
    wait_fg: 0x85550A,
    wait_border: 0xEFE0AD,
    wait_badge: 0xC48312,
    wait_status: 0x85550A,
    run_status: 0x2F5E41,
    danger: 0xB82924,
    badge_text: 0xFFFFFF,

    menu_bg: 0xFFFFFF,
    menu_hover: 0xF3F3F3,
    menu_separator: 0xE8E8E8,

    titlebar_bg: 0xF3F3F3,
    titlebar_border: 0xEAEAEA,
    title_text: 0x1F1F1F,
    title_icon: 0x5F5F5F,
    title_button_icon: 0x242424,
    title_min_hover: 0xE6E6E6,
    title_close_hover: 0xC42B1C,
    section_label: 0x616161,

    combo_icon: 0x5C5C5C,
    combo_chevron: 0x616161,
    combo_alert: 0x8F8F8F,
    combo_scan_icon: 0x8F8F8F,
    combo_scan_chevron: 0xB0B0B0,
    combo_scanning_bg: 0xF5F5F5,
    combo_hover_bg: 0xF5F5F5,
    outline_icon: 0x424242,

    toggle_track: 0xE6E6E6,
    toggle_border: 0xD8D8D8,
    toggle_selected_bg: 0x0067C0,
    toggle_selected_fg: 0xFFFFFF,
    toggle_idle_fg: 0x5C5C5C,
    toggle_hover_bg: 0xDDDDDD,
};

/// Windows 11 Fluent Design Dark palette with calm, eye-friendly semantic tones.
pub const DARK: Palette = Palette {
    bg: 0x272727,
    surface: 0x303030,
    surface_hover: 0x393939,
    text: 0xF2F2F2,
    text_strong: 0xFFFFFF,
    text_muted: 0xB3B3B3,
    text_faint: 0x858585,
    border: 0x3D3D3D,
    border_strong: 0x525252,
    border_soft: 0x353535,

    blue: 0x0078D4,
    blue_hover: 0x1988DE,
    blue_icon: 0xFFFFFF,

    disabled_bg: 0x2C2C2C,
    disabled_border: 0x383838,
    disabled_text: 0x737373,
    disabled_icon: 0x737373,

    off_bg: 0x3C2323,
    off_fg: 0xF7A8A4,
    off_border: 0x523030,
    off_badge: 0xC43E3B,
    on_bg: 0x1D3326,
    on_fg: 0x8CD9AC,
    on_border: 0x2A4736,
    on_badge: 0x298552,
    wait_bg: 0x3A2E1B,
    wait_fg: 0xECC27A,
    wait_border: 0x4F3F25,
    wait_badge: 0xB37D1B,
    wait_status: 0xE2BF84,
    run_status: 0x9BC4AC,
    danger: 0xF7A8A4,
    badge_text: 0xFFFFFF,

    menu_bg: 0x2C2C2C,
    menu_hover: 0x373737,
    menu_separator: 0x3C3C3C,

    titlebar_bg: 0x202020,
    titlebar_border: 0x2B2B2B,
    title_text: 0xEFEFEF,
    title_icon: 0xB3B3B3,
    title_button_icon: 0xEAEAEA,
    title_min_hover: 0x303030,
    title_close_hover: 0xC42B1C,
    section_label: 0xADADAD,

    combo_icon: 0xC8C8C8,
    combo_chevron: 0xADADAD,
    combo_alert: 0x858585,
    combo_scan_icon: 0x858585,
    combo_scan_chevron: 0x737373,
    combo_scanning_bg: 0x2C2C2C,
    combo_hover_bg: 0x383838,
    outline_icon: 0xD4D4D4,

    toggle_track: 0x2B2B2B,
    toggle_border: 0x3B3B3B,
    toggle_selected_bg: 0x0078D4,
    toggle_selected_fg: 0xFFFFFF,
    toggle_idle_fg: 0xA8A8A8,
    toggle_hover_bg: 0x353535,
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
            off_border: lerp_color(self.off_border, other.off_border, t),
            off_badge: lerp_color(self.off_badge, other.off_badge, t),
            on_bg: lerp_color(self.on_bg, other.on_bg, t),
            on_fg: lerp_color(self.on_fg, other.on_fg, t),
            on_border: lerp_color(self.on_border, other.on_border, t),
            on_badge: lerp_color(self.on_badge, other.on_badge, t),
            wait_bg: lerp_color(self.wait_bg, other.wait_bg, t),
            wait_fg: lerp_color(self.wait_fg, other.wait_fg, t),
            wait_border: lerp_color(self.wait_border, other.wait_border, t),
            wait_badge: lerp_color(self.wait_badge, other.wait_badge, t),
            wait_status: lerp_color(self.wait_status, other.wait_status, t),
            run_status: lerp_color(self.run_status, other.run_status, t),
            danger: lerp_color(self.danger, other.danger, t),
            badge_text: lerp_color(self.badge_text, other.badge_text, t),
            menu_bg: lerp_color(self.menu_bg, other.menu_bg, t),
            menu_hover: lerp_color(self.menu_hover, other.menu_hover, t),
            menu_separator: lerp_color(self.menu_separator, other.menu_separator, t),
            titlebar_bg: lerp_color(self.titlebar_bg, other.titlebar_bg, t),
            titlebar_border: lerp_color(self.titlebar_border, other.titlebar_border, t),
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
        assert!(DARK.titlebar_bg != LIGHT.titlebar_bg);
        assert_eq!(LIGHT.title_close_hover, 0xC42B1C);
        assert_eq!(DARK.title_close_hover, 0xC42B1C);
    }

    #[test]
    fn palette_lerp_hits_both_ends_and_midpoint() {
        assert_eq!(lerp_color(0x102030, 0xF0E0D0, 0.0), 0x102030);
        assert_eq!(lerp_color(0x102030, 0xF0E0D0, 1.0), 0xF0E0D0);
        assert_eq!(lerp_color(0x000000, 0xFFFFFF, 0.5), 0x808080);
        assert_eq!(LIGHT.lerp(DARK, 0.0).bg, LIGHT.bg);
        assert_eq!(LIGHT.lerp(DARK, 1.0).bg, DARK.bg);
        assert_eq!(LIGHT.lerp(DARK, 0.5).badge_text, 0xFFFFFF);
        assert_eq!(
            LIGHT.lerp(DARK, 0.5).titlebar_bg,
            lerp_color(LIGHT.titlebar_bg, DARK.titlebar_bg, 0.5)
        );
    }
}
