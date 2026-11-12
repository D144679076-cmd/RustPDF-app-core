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
//! ├──────────────── SubBar ──────────────────┤
//! ├──┬─────────────────────────────────┬─────┤
//! │L │                                 │Tools│
//! │e │        PageView (canvas)        │panel│
//! │ft│                                 │     │
//! └──┴─────────────────────────────────┴─────┘
//! ```

mod page_view;
mod rails;
mod sub_bar;
mod tools_panel;
mod top_bar;

pub use page_view::PageView;
pub use rails::{LeftPanel, LeftRail, LeftRailTab};
pub use sub_bar::SubBar;
pub use tools_panel::ToolsPanel;
pub use top_bar::TopBar;

use dioxus::prelude::*;

use crate::theme::Mode;
use crate::viewport::Viewport;

/// Top-level editor shell: composes the top bar, sub bar, left rail, page
/// canvas, and Tools panel into the full Acrobat-style layout.
///
/// The app supplies the open document's metadata and live signals for viewport
/// and page tracking; this component owns only layout.
#[component]
pub fn EditorShell(
    /// File name shown in the title bar.
    title: String,
    /// Total page count for the navigator.
    page_count: usize,
    /// Active light/dark mode (root `data-theme`).
    mode: Mode,
    /// Live zoom / fit-mode signal — mutated by SubBar and Ctrl+wheel.
    viewport: Signal<Viewport>,
    /// Session revision counter; bumped on every edit. Appended to page URLs
    /// so the webview cache is invalidated after write-back.
    revision: u64,
    /// Page sizes in PDF points `(width, height)`, indexed by page number.
    page_sizes: Vec<(f64, f64)>,
    /// Zero-based index of the page currently scrolled into view.
    current_page: Signal<usize>,
) -> Element {
    let first_page_size = page_sizes.first().copied().unwrap_or((595.0, 842.0));

    rsx! {
        div {
            class: "editor-shell",
            "data-theme": "{mode.data_attr()}",
            TopBar { title }
            SubBar {
                viewport,
                page_count,
                current_page,
                first_page_size,
            }
            div { class: "editor-body",
                // LeftRail is prop-free (its expandable panel comes in D1);
                // page tracking lives in the SubBar / PageView props above.
                LeftRail {}
                main {
                    class: "canvas-area",
                    // Ctrl+wheel: zoom in/out without scrolling the page list.
                    onwheel: move |e: WheelEvent| {
                        if e.modifiers().ctrl() {
                            e.prevent_default();
                            // WheelDelta is an enum (Pixels/Lines/Pages);
                            // strip_units() gives a unit-agnostic Vector3D.
                            let dir = if e.data().delta().strip_units().y > 0.0 { -1i32 } else { 1i32 };
                            viewport.with_mut(|v| *v = v.zoomed(dir));
                        }
                    },
                    PageView {
                        page_count,
                        viewport,
                        revision,
                        page_sizes,
                    }
                }
                ToolsPanel {}
            }
        }
    }
}
