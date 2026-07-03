//! Page canvas — the scrollable list of floating pages on the calm canvas.
//!
//! Each page is an `<img>` whose `src` is a [`crate::render_service`] URL, so
//! the webview fetches RGBA→PNG bytes straight from the Rust renderer via the
//! `pdfpage://` custom protocol. An absolutely-positioned overlay
//! (`page-overlay`) sits on top for selection, annotations, and form fields;
//! it reads pointer events and maps them back to PDF space via
//! [`crate::viewport::Viewport::css_to_pdf`].
//!
//! Each `.page-frame` is explicitly sized to `page_size × scale` before the
//! PNG loads so the layout is stable and scroll position is preserved during
//! image fetch. A skeleton background appears until `onload` fires.

use dioxus::prelude::*;

use crate::viewport::Viewport;

/// The vertical page list.
///
/// # Parameters
/// - `page_count`: number of pages to lay out.
/// - `viewport`: live zoom signal; scale and dpr are read on every render.
/// - `revision`: session revision counter appended to URLs for cache busting.
/// - `page_sizes`: PDF-point `(width, height)` per page for pre-sizing frames.
#[component]
pub fn PageView(
    page_count: usize,
    viewport: Signal<Viewport>,
    revision: u64,
    page_sizes: Vec<(f64, f64)>,
) -> Element {
    let vp = *viewport.read();

    rsx! {
        div { class: "pages-scroll",
            div { class: "pages-stack",
                for page in 0..page_count {
                    PageFrame {
                        key: "{page}",
                        page,
                        scale: vp.scale,
                        dpr: vp.dpr,
                        revision,
                        page_size: page_sizes.get(page).copied().unwrap_or((595.0, 842.0)),
                    }
                }
            }
        }
    }
}

/// A single page: the rendered image plus its interaction overlay.
///
/// The frame is sized to `page_size × scale` in CSS pixels so the layout
/// does not reflow when the PNG arrives. `id="page-{page}"` allows SubBar
/// prev/next and thumbnail clicks to scroll directly here.
#[component]
fn PageFrame(
    /// Zero-based page index.
    page: usize,
    /// Logical zoom factor.
    scale: f64,
    /// Device pixel ratio; actual render resolution is `scale × dpr`.
    dpr: f64,
    /// Session revision; appended to the URL so the webview reloads after edits.
    revision: u64,
    /// Page dimensions in PDF points `(width, height)`.
    page_size: (f64, f64),
) -> Element {
    let (w_pt, h_pt) = page_size;
    // Pre-size the frame so layout is stable before the PNG loads.
    let css_w = (w_pt * scale).round() as u32;
    let css_h = (h_pt * scale).round() as u32;

    rsx! {
        figure {
            id: "page-{page}",
            class: "page-frame",
            style: "width:{css_w}px;height:{css_h}px",
            img {
                class: "page-img",
                src: "pdfpage://render/{page}?scale={scale}&dpr={dpr}&rev={revision}",
                width: "{css_w}",
                height: "{css_h}",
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
