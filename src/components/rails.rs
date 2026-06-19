//! Left navigation rail and its expandable panel.
//!
//! Mirrors Acrobat's left pane: a thin icon rail (thumbnails / search /
//! bookmarks) that expands into a 280px panel when a tab is chosen. On mobile
//! the panel becomes a bottom sheet (see the `mobile` feature in the apps).

use dioxus::prelude::*;

use super::top_bar::Icon;

/// Which left-rail tab is active (also the expanded-panel content).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeftRailTab {
    Thumbnails,
    Search,
    Bookmarks,
}

/// The thin icon rail on the left edge.
#[component]
pub fn LeftRail() -> Element {
    rsx! {
        nav { class: "left-rail",
            button { class: "rail-btn rail-btn-active", title: "Thumbnails",
                Icon { name: "gallery-thumbnails" }
            }
            button { class: "rail-btn", title: "Search",
                Icon { name: "search" }
            }
            button { class: "rail-btn", title: "Bookmarks",
                Icon { name: "bookmark" }
            }
        }
    }
}

/// The expandable left panel body for the active tab.
#[component]
pub fn LeftPanel(tab: LeftRailTab) -> Element {
    let heading = match tab {
        LeftRailTab::Thumbnails => "Pages",
        LeftRailTab::Search => "Search",
        LeftRailTab::Bookmarks => "Bookmarks",
    };
    rsx! {
        aside { class: "left-panel",
            div { class: "panel-header", "{heading}" }
            div { class: "panel-body",
                // Tab-specific content (thumbnail strip, search box + hits,
                // outline tree) is injected by the app in D1.
            }
        }
    }
}
