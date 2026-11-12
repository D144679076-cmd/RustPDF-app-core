//! Sub-command bar — page navigation and zoom controls.
//!
//! Sits between the top bar and the page canvas (see layout map in `mod.rs`).
//! Holds page prev/next, the page counter, a zoom slider, zoom-percent
//! display, zoom +/− buttons, and the fit-mode selector (Actual / Width / Page).
//!
//! Fit-mode "Width" and "Page" compute a one-shot scale using the first-page
//! size and a fixed 800 px canvas-width estimate; continuous resize tracking
//! is planned for a later phase.

use dioxus::prelude::*;

use crate::viewport::{FitMode, Viewport, MAX_SCALE, MIN_SCALE};

// `eval` lives under the `document` module in dioxus 0.6 — not re-exported
// at the prelude root.
use dioxus::document::eval;

use super::top_bar::Icon;

/// Page navigator + zoom bar displayed below the [`super::TopBar`].
///
/// # Parameters
/// - `viewport`: the live zoom/fit signal — mutated by every zoom action.
/// - `page_count`: total page count for the "n / total" display.
/// - `current_page`: the page currently scrolled into view (zero-based).
/// - `first_page_size`: width and height in PDF points of page 0, used to
///   compute the scale for Width / Page fit modes.
#[component]
pub fn SubBar(
    viewport: Signal<Viewport>,
    page_count: usize,
    current_page: Signal<usize>,
    first_page_size: (f64, f64),
) -> Element {
    let vp = *viewport.read();
    let scale_pct = (vp.scale * 100.0).round() as i32;
    let page = *current_page.read();
    let (page_w, page_h) = first_page_size;

    rsx! {
        div { class: "subbar",

            // ── Page navigation ─────────────────────────────────────────────
            div { class: "subbar-nav",
                button {
                    class: "icon-btn",
                    title: "Previous page",
                    disabled: page == 0,
                    onclick: move |_| {
                        let p = *current_page.read();
                        if p > 0 {
                            current_page.set(p - 1);
                            spawn(async move {
                                let i = p - 1;
                                let _ = eval(&format!(
                                    "document.getElementById('page-{i}')?.scrollIntoView({{behavior:'smooth'}})"
                                )).await;
                            });
                        }
                    },
                    Icon { name: "chevron-up" }
                }
                span { class: "subbar-page",
                    "{page + 1} / {page_count}"
                }
                button {
                    class: "icon-btn",
                    title: "Next page",
                    disabled: page + 1 >= page_count,
                    onclick: move |_| {
                        let p = *current_page.read();
                        if p + 1 < page_count {
                            current_page.set(p + 1);
                            spawn(async move {
                                let i = p + 1;
                                let _ = eval(&format!(
                                    "document.getElementById('page-{i}')?.scrollIntoView({{behavior:'smooth'}})"
                                )).await;
                            });
                        }
                    },
                    Icon { name: "chevron-down" }
                }
            }

            div { class: "subbar-sep" }

            // ── Zoom controls ────────────────────────────────────────────────
            div { class: "subbar-zoom",
                button {
                    class: "icon-btn",
                    title: "Zoom out (Ctrl+−)",
                    disabled: vp.scale <= MIN_SCALE,
                    onclick: move |_| {
                        viewport.with_mut(|v| *v = v.zoomed(-1));
                    },
                    Icon { name: "minus" }
                }
                input {
                    r#type: "range",
                    class: "zoom-slider",
                    min: "{(MIN_SCALE * 100.0) as i32}",
                    max: "{(MAX_SCALE * 100.0) as i32}",
                    step: "5",
                    value: "{scale_pct}",
                    title: "Zoom",
                    oninput: move |e| {
                        if let Ok(v) = e.value().parse::<f64>() {
                            let mut vp = *viewport.read();
                            vp.scale = Viewport::clamp_scale(v / 100.0);
                            vp.fit = FitMode::Actual;
                            viewport.set(vp);
                        }
                    },
                }
                button {
                    class: "icon-btn",
                    title: "Zoom in (Ctrl++)",
                    disabled: vp.scale >= MAX_SCALE,
                    onclick: move |_| {
                        viewport.with_mut(|v| *v = v.zoomed(1));
                    },
                    Icon { name: "plus" }
                }
                span { class: "subbar-scale", "{scale_pct}%" }
            }

            div { class: "subbar-sep" }

            // ── Fit-mode selector ────────────────────────────────────────────
            div { class: "subbar-fit",
                button {
                    class: if vp.fit == FitMode::Actual { "btn btn-ghost subbar-fit-btn subbar-fit-active" } else { "btn btn-ghost subbar-fit-btn" },
                    title: "Actual size",
                    onclick: move |_| {
                        let mut v = *viewport.read();
                        v.fit = FitMode::Actual;
                        viewport.set(v);
                    },
                    "Actual"
                }
                button {
                    class: if vp.fit == FitMode::Width { "btn btn-ghost subbar-fit-btn subbar-fit-active" } else { "btn btn-ghost subbar-fit-btn" },
                    title: "Fit to width",
                    onclick: move |_| {
                        // Compute scale that fills an 800 px canvas (conservative
                        // estimate); resize tracking is a follow-up for D4.
                        let avail_w = 800.0_f64;
                        let eff = Viewport::clamp_scale(avail_w / page_w);
                        let mut v = *viewport.read();
                        v.scale = eff;
                        v.fit = FitMode::Width;
                        viewport.set(v);
                    },
                    "Width"
                }
                button {
                    class: if vp.fit == FitMode::Page { "btn btn-ghost subbar-fit-btn subbar-fit-active" } else { "btn btn-ghost subbar-fit-btn" },
                    title: "Fit page",
                    onclick: move |_| {
                        let avail_w = 800.0_f64;
                        let avail_h = 1050.0_f64;
                        let vp_tmp = Viewport {
                            scale: 1.0,
                            dpr: 1.0,
                            fit: FitMode::Page,
                        };
                        let eff = vp_tmp.effective_scale(page_w, page_h, avail_w, avail_h);
                        let mut v = *viewport.read();
                        v.scale = eff;
                        v.fit = FitMode::Page;
                        viewport.set(v);
                    },
                    "Page"
                }
            }
        }
    }
}
