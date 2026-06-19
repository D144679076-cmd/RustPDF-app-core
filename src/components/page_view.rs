//! Page canvas — the scrollable list of floating pages on the calm canvas.
//!
//! Each page is an `<img>` whose `src` is a [`crate::render_service`] URL, so
//! the webview fetches RGBA→PNG bytes straight from the Rust renderer. An
//! absolutely-positioned overlay (`page-overlay`) sits on top for selection,
//! annotations, and form fields; it reads pointer events and maps them back to
//! PDF space via [`crate::viewport::Viewport::css_to_pdf`].

use dioxus::prelude::*;

/// The vertical page list.
#[component]
pub fn PageView(
    /// Number of pages to lay out.
    page_count: usize,
) -> Element {
    rsx! {
        div { class: "pages-scroll",
            div { class: "pages-stack",
                for page in 0..page_count {
                    PageFrame { key: "{page}", page }
                }
            }
        }
    }
}

/// A single page: the rendered image plus its interaction overlay.
#[component]
fn PageFrame(page: usize) -> Element {
    // Scale/dpr are bound to the viewport signal by the app; defaults shown.
    rsx! {
        figure { class: "page-frame",
            img {
                class: "page-img",
                src: "pdfpage://render/{page}?scale=1.0&dpr=2",
                loading: "lazy",
                alt: "Page {page + 1}",
            }
            div {
                class: "page-overlay",
                "data-page": "{page}",
                // Selection rects, annotation handles, and form widgets are
                // rendered here by the active tool's overlay (D1–D3).
            }
        }
    }
}
