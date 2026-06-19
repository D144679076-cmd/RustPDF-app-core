//! Right Tools panel — Acrobat's defining pattern, simplified.
//!
//! Collapsed to a thin icon strip by default. Selecting a tool category
//! (Edit / Annotate / Forms / Sign / Pages) expands the panel to reveal *only*
//! that tool's contextual controls (colour, opacity, stroke, font…). This is
//! the core "simple enough" move: no 40-icon ribbon, options appear on demand.

use dioxus::prelude::*;

use super::top_bar::Icon;
use crate::theme::ANNOTATION_SWATCHES;

/// The right-hand Tools rail + contextual property panel.
#[component]
pub fn ToolsPanel() -> Element {
    rsx! {
        section { class: "tools-panel",
            div { class: "tools-rail",
                ToolButton { icon: "mouse-pointer-2", label: "Select", active: true }
                ToolButton { icon: "type", label: "Edit", active: false }
                ToolButton { icon: "highlighter", label: "Annotate", active: false }
                ToolButton { icon: "form-input", label: "Forms", active: false }
                ToolButton { icon: "signature", label: "Sign", active: false }
                ToolButton { icon: "layout-grid", label: "Pages", active: false }
            }
            // Contextual property area — content swaps with the active tool.
            // Shown here for the Annotate tool as the representative example.
            div { class: "tools-props",
                div { class: "prop-group",
                    div { class: "prop-label", "Color" }
                    div { class: "swatch-row",
                        for (name, hex) in ANNOTATION_SWATCHES.iter() {
                            button {
                                key: "{name}",
                                class: "swatch",
                                title: "{name}",
                                style: "background:{hex}",
                            }
                        }
                    }
                }
                div { class: "prop-group",
                    div { class: "prop-label", "Opacity" }
                    input { r#type: "range", min: "0", max: "100", value: "40" }
                }
            }
        }
    }
}

/// One icon button in the Tools rail.
#[component]
fn ToolButton(icon: String, label: String, active: bool) -> Element {
    let cls = if active {
        "tool-btn tool-btn-active"
    } else {
        "tool-btn"
    };
    rsx! {
        button { class: "{cls}", title: "{label}", aria_label: "{label}",
            Icon { name: icon }
            span { class: "tool-btn-label", "{label}" }
        }
    }
}
