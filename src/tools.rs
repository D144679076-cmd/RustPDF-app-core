//! Tool state machine — the currently active editor tool.
//!
//! The right-hand Tools panel selects a [`Tool`]; the page overlay reads the
//! active tool to decide how to interpret pointer events (select text, drag a
//! highlight, drop a stamp, fill a field…). Tool-specific settings (colour,
//! stroke width, font) live in [`ToolSettings`] so the property panel can bind
//! to them directly.

/// The annotation sub-kinds reachable from the Annotate tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnnotKind {
    Highlight,
    Underline,
    StrikeOut,
    FreeText,
    Ink,
    Stamp,
    Note,
}

/// The active editor tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    /// Default: select/copy text, click links, pick annotations.
    Select,
    /// Hand tool — drag to pan the page.
    Pan,
    /// Edit existing text content in place.
    TextEdit,
    /// Create an annotation of the given kind.
    Annotate(AnnotKind),
    /// Fill AcroForm fields.
    Form,
    /// Place / draw a signature.
    Sign,
    /// Page organiser (rotate, delete, reorder, extract).
    Pages,
}

impl Default for Tool {
    fn default() -> Self {
        Tool::Select
    }
}

impl Tool {
    /// A stable identifier used for CSS classes and the Lucide icon name.
    pub fn icon(&self) -> &'static str {
        match self {
            Tool::Select => "mouse-pointer-2",
            Tool::Pan => "hand",
            Tool::TextEdit => "type",
            Tool::Annotate(_) => "highlighter",
            Tool::Form => "form-input",
            Tool::Sign => "signature",
            Tool::Pages => "layout-grid",
        }
    }

    /// Human-readable label for the Tools panel.
    pub fn label(&self) -> &'static str {
        match self {
            Tool::Select => "Select",
            Tool::Pan => "Pan",
            Tool::TextEdit => "Edit Text",
            Tool::Annotate(_) => "Annotate",
            Tool::Form => "Forms",
            Tool::Sign => "Sign",
            Tool::Pages => "Pages",
        }
    }
}

/// An sRGB colour as four 0–255 channels (matches the design-token palette).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);

/// Mutable per-tool settings surfaced in the property panel.
#[derive(Clone, Copy, Debug)]
pub struct ToolSettings {
    /// Fill/draw colour for annotations and ink.
    pub color: Rgba,
    /// Stroke width in points (ink, underline, shapes).
    pub stroke_width: f32,
    /// Opacity 0.0–1.0 (highlights default to ~0.4).
    pub opacity: f32,
    /// Font size in points for FreeText / text edit.
    pub font_size: f32,
}

impl Default for ToolSettings {
    fn default() -> Self {
        Self {
            // Claude coral, the default annotation accent.
            color: Rgba(0xCC, 0x78, 0x5C, 0xFF),
            stroke_width: 2.0,
            opacity: 1.0,
            font_size: 12.0,
        }
    }
}

/// The full tool subsystem state: active tool plus its settings.
#[derive(Clone, Copy, Debug, Default)]
pub struct ToolState {
    pub active: Tool,
    pub settings: ToolSettings,
}

impl ToolState {
    /// Switch the active tool, keeping the current settings.
    pub fn select(&mut self, tool: Tool) {
        self.active = tool;
    }

    /// Whether the active tool draws an interactive overlay on the page.
    pub fn has_overlay(&self) -> bool {
        !matches!(self.active, Tool::Pan)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_tool_is_select() {
        assert_eq!(ToolState::default().active, Tool::Select);
    }

    #[test]
    fn select_switches_tool() {
        let mut s = ToolState::default();
        s.select(Tool::Annotate(AnnotKind::Highlight));
        assert_eq!(s.active, Tool::Annotate(AnnotKind::Highlight));
        assert!(s.has_overlay());
    }

    #[test]
    fn pan_has_no_overlay() {
        let mut s = ToolState::default();
        s.select(Tool::Pan);
        assert!(!s.has_overlay());
    }
}
