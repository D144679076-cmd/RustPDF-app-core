//! Design tokens — the single source of truth for the Claude-inspired theme.
//!
//! The visual language pairs an **Acrobat-familiar layout** (left navigation
//! rail, floating page on a calm canvas, right Tools panel) with **Claude's
//! warm, paper-like aesthetic**: ivory backgrounds, a clay/coral accent, soft
//! rounded corners, and generous spacing. The goal is "instantly familiar to
//! an Acrobat user, but calm and simple enough for a first-timer."
//!
//! These constants are the canonical values. They are mirrored 1:1 in
//! `assets/theme.css` as CSS custom properties; the RSX components consume the
//! CSS variables, and Rust-side drawing (annotation default colours, etc.)
//! consumes these constants. Keep the two in sync — see `DESIGN.md`.

/// A palette entry as a hex string usable directly in CSS / `style` attrs.
pub type Color = &'static str;

/// Light theme — "Warm Paper". The default.
pub mod light {
    use super::Color;

    // ---- Surfaces ----------------------------------------------------------
    /// App background — Claude's signature warm ivory.
    pub const PAPER: Color = "#FAF9F5";
    /// Raised surfaces: panels, toolbars, cards.
    pub const SURFACE: Color = "#FFFFFF";
    /// The document canvas behind the floating page — a calm warm grey.
    pub const CANVAS: Color = "#ECEAE2";

    // ---- Ink (text) --------------------------------------------------------
    /// Primary text — warm near-black.
    pub const INK: Color = "#1F1E1C";
    /// Secondary text, labels.
    pub const INK_MUTED: Color = "#6B6862";
    /// Tertiary text, hints, disabled.
    pub const INK_FAINT: Color = "#97938B";

    // ---- Lines -------------------------------------------------------------
    /// Hairline dividers and borders.
    pub const LINE: Color = "#E5E2D9";
    /// Stronger borders (active inputs, separators).
    pub const LINE_STRONG: Color = "#D6D2C7";

    // ---- Accent (Claude clay/coral) ---------------------------------------
    /// Primary accent: active tool, primary buttons, focus ring.
    pub const ACCENT: Color = "#CC785C";
    /// Hover/pressed accent.
    pub const ACCENT_HOVER: Color = "#B5654A";
    /// Tinted accent background: active tab, selected row, highlight wash.
    pub const ACCENT_SOFT: Color = "#F5E4DC";

    // ---- Semantic ----------------------------------------------------------
    pub const SUCCESS: Color = "#5B8C5A";
    pub const WARNING: Color = "#C9942A";
    pub const DANGER: Color = "#BF4D43";
    pub const INFO: Color = "#4A7BA6";
}

/// Dark theme — "Warm Charcoal". Mirrors the light tokens.
pub mod dark {
    use super::Color;

    pub const PAPER: Color = "#262521";
    pub const SURFACE: Color = "#302E29";
    /// Near-black canvas focuses attention on the page (Acrobat dark reading).
    pub const CANVAS: Color = "#1B1A17";

    pub const INK: Color = "#F0EEE6";
    pub const INK_MUTED: Color = "#B0ABA0";
    pub const INK_FAINT: Color = "#7D7A71";

    pub const LINE: Color = "#3A3833";
    pub const LINE_STRONG: Color = "#4A4842";

    /// Slightly brighter coral reads better on dark surfaces.
    pub const ACCENT: Color = "#E08769";
    pub const ACCENT_HOVER: Color = "#EE9A7E";
    pub const ACCENT_SOFT: Color = "#3D2E27";

    pub const SUCCESS: Color = "#7FB07E";
    pub const WARNING: Color = "#E0B45C";
    pub const DANGER: Color = "#E0756B";
    pub const INFO: Color = "#74A3CB";
}

/// User-selectable annotation colours (highlighter swatches).
///
/// `(label, hex)` — surfaced as the colour row in the property panel.
pub const ANNOTATION_SWATCHES: &[(&str, Color)] = &[
    ("Coral", "#CC785C"),
    ("Yellow", "#FFD54A"),
    ("Green", "#7BC86C"),
    ("Blue", "#6BA4E0"),
    ("Pink", "#F38BB0"),
    ("Purple", "#A98BD9"),
];

/// 4px-based spacing scale, in pixels.
pub mod space {
    pub const XS: u16 = 4;
    pub const SM: u16 = 8;
    pub const MD: u16 = 12;
    pub const LG: u16 = 16;
    pub const XL: u16 = 24;
    pub const XXL: u16 = 32;
}

/// Corner radii, in pixels.
pub mod radius {
    pub const SM: u16 = 6;
    pub const MD: u16 = 10;
    pub const LG: u16 = 14;
    /// Fully-rounded (pills, the zoom slider thumb, avatars).
    pub const PILL: u16 = 999;
}

/// Fixed layout metrics shared by both apps, in CSS pixels.
pub mod layout {
    /// Slim top command bar.
    pub const TOPBAR_H: u16 = 52;
    /// Page navigation / zoom sub-bar.
    pub const SUBBAR_H: u16 = 40;
    /// Left navigation rail when collapsed to icons.
    pub const LEFT_RAIL_W: u16 = 56;
    /// Left panel when a tab (thumbnails/search/bookmarks) is expanded.
    pub const LEFT_PANEL_W: u16 = 280;
    /// Right Tools rail when collapsed to icons.
    pub const RIGHT_RAIL_W: u16 = 56;
    /// Right Tools/property panel when expanded.
    pub const RIGHT_PANEL_W: u16 = 320;
}

/// Font stacks.
pub mod font {
    /// UI sans — approximates Claude's Styrene with widely-available fonts.
    pub const SANS: &str =
        "\"Inter\", \"SF Pro Text\", \"Segoe UI\", system-ui, -apple-system, sans-serif";
    /// Display serif — used sparingly (welcome screen title), approximating
    /// Claude's Tiempos/Copernicus.
    pub const SERIF: &str = "\"Tiempos Text\", \"Iowan Old Style\", Georgia, serif";
    /// Monospace — object inspector, technical fields.
    pub const MONO: &str = "\"JetBrains Mono\", ui-monospace, \"SF Mono\", monospace";
}

/// Which palette is active.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Light,
    Dark,
}

impl Mode {
    /// The `data-theme` attribute value placed on the app root so `theme.css`
    /// can switch variable blocks (`[data-theme="dark"] { … }`).
    pub fn data_attr(&self) -> &'static str {
        match self {
            Mode::Light => "light",
            Mode::Dark => "dark",
        }
    }

    /// Toggle between light and dark.
    pub fn toggled(self) -> Self {
        match self {
            Mode::Light => Mode::Dark,
            Mode::Dark => Mode::Light,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_toggles_and_reports_attr() {
        assert_eq!(Mode::Light.data_attr(), "light");
        assert_eq!(Mode::Light.toggled(), Mode::Dark);
        assert_eq!(Mode::Dark.toggled(), Mode::Light);
    }

    #[test]
    fn swatches_present() {
        assert!(ANNOTATION_SWATCHES.iter().any(|(name, _)| *name == "Coral"));
    }
}
