//! Shared Dioxus components — the Acrobat-style editor shell.
//!
//! These RSX components are platform-agnostic and consume the CSS variables
//! defined in `assets/theme.css`. The desktop app mounts them in fixed side
//! rails; the mobile app re-parents [`LeftPanel`] and [`ToolsPanel`] into
//! bottom sheets via the `mobile` feature, but the markup and classes are the
//! same so the look stays consistent.
//!
//! Layout map (see `DESIGN.md`):
//! ```text
//! ┌───────────────── TopBar ─────────────────┐
//! ├──┬───────────── SubBar ────────────┬──────┤
//! │L │                                 │ Tools│
//! │e │        PageView (canvas)        │ panel│
//! │ft│                                 │      │
//! └──┴─────────────────────────────────┴──────┘
//! ```

mod page_view;
mod rails;
mod top_bar;
mod tools_panel;

pub use page_view::PageView;
pub use rails::{LeftPanel, LeftRailTab};
pub use top_bar::TopBar;
pub use tools_panel::ToolsPanel;

use dioxus::prelude::*;

use crate::theme::Mode;

/// Top-level editor shell: composes the top bar, left rail, page canvas, and
/// Tools panel into the full Acrobat-style layout.
///
/// The app supplies the open document's page count and the live signals for
/// theme mode, current page, and zoom; this component owns only layout.
#[component]
pub fn EditorShell(
    /// File name shown in the title bar.
    title: String,
    /// Total page count for the navigator.
    page_count: usize,
    /// Active light/dark mode (root `data-theme`).
    mode: Mode,
) -> Element {
    rsx! {
        div {
            class: "editor-shell",
            "data-theme": "{mode.data_attr()}",
            TopBar { title }
            div { class: "editor-body",
                rails::LeftRail {}
                main { class: "canvas-area",
                    PageView { page_count }
                }
                ToolsPanel {}
            }
        }
    }
}
