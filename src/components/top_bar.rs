//! Top command bar — slim, file-level actions only (progressive disclosure).
//!
//! Holds the menu toggle, document title, the primary Open/Save actions, the
//! Share action, and the light/dark toggle. The long tail of tools lives in
//! the right [`super::ToolsPanel`], never here — this keeps the top bar to
//! ~5 actions so first-timers are not overwhelmed.

use dioxus::prelude::*;

/// The application top bar.
#[component]
pub fn TopBar(
    /// File name shown centred-left in the bar.
    title: String,
) -> Element {
    rsx! {
        header { class: "topbar",
            button { class: "icon-btn", title: "Menu", aria_label: "Menu",
                Icon { name: "menu" }
            }
            span { class: "topbar-title", "{title}" }
            div { class: "topbar-actions",
                button { class: "btn btn-ghost",
                    Icon { name: "folder-open" }
                    span { "Open" }
                }
                button { class: "btn btn-primary",
                    Icon { name: "save" }
                    span { "Save" }
                }
                div { class: "topbar-sep" }
                button { class: "icon-btn", title: "Share",
                    Icon { name: "share-2" }
                }
                button { class: "icon-btn", title: "Toggle theme",
                    Icon { name: "sun-moon" }
                }
            }
        }
    }
}

/// Minimal inline-SVG icon slot.
///
/// Real builds swap this for a Lucide sprite (`<use href="#{name}">`); the
/// `name` values used across components map 1:1 to Lucide icon ids. Kept as a
/// component so the icon system can change in one place.
#[component]
pub fn Icon(name: String) -> Element {
    rsx! {
        svg {
            class: "icon",
            width: "18",
            height: "18",
            view_box: "0 0 24 24",
            "aria-hidden": "true",
            // Placeholder glyph; replaced by the Lucide sprite in D0.
            "data-icon": "{name}",
            use { href: "#lucide-{name}" }
        }
    }
}
