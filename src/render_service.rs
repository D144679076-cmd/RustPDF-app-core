//! Render service — turns rendered PDF pages into PNG bytes for the webview.
//!
//! Dioxus desktop/mobile draw their RSX chrome inside a system webview (wry).
//! PDF pages are pixels, not DOM, so we bridge them with a **custom protocol**
//! registered at app startup:
//!
//! ```text
//! pdfpage://render/{page}?scale={s}&dpr={d}
//! ```
//!
//! The app's protocol handler parses the URL into a [`PageRequest`], calls
//! [`render_png`], and returns `image/png` bytes. The UI then references pages
//! with plain `<img src="pdfpage://render/0?scale=1.5&dpr=2">`, so the webview
//! handles decoding, caching, and compositing — no base64 in the DOM.
//!
//! This module is engine-facing and framework-agnostic: it does not know about
//! wry. Each app wires [`render_png`] into its renderer's protocol callback
//! (`use_asset_handler` on desktop, the analogous mobile hook).

use pdf_core::parser::objects::PdfDocument;
use pdf_core::render::render_page_rgba;

use crate::Result;

/// A parsed `pdfpage://` request.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageRequest {
    /// Zero-based page index.
    pub page: usize,
    /// Logical zoom factor.
    pub scale: f64,
    /// Device pixel ratio; the actual render scale is `scale * dpr`.
    pub dpr: f64,
}

impl PageRequest {
    /// The scale to hand the rasteriser (`scale * dpr`), clamped to be positive.
    pub fn render_scale(&self) -> f64 {
        (self.scale * self.dpr).max(0.01)
    }
}

/// Parse a `pdfpage://render/{page}?scale={s}&dpr={d}` URI into a request.
///
/// Defaults `scale` to `1.0` and `dpr` to `1.0` when absent. Tolerates a
/// leading `pdfpage://render/` or a bare `render/{page}?…` path so it works
/// across the slightly different URI shapes wry hands us per platform.
///
/// # Returns
/// `Some(PageRequest)` when a page index is present and numeric, else `None`.
pub fn parse_request(uri: &str) -> Option<PageRequest> {
    // Strip scheme/host if present, leaving `…/{page}?query`.
    let path = uri
        .trim_start_matches("pdfpage://")
        .trim_start_matches("render/")
        .trim_start_matches('/');

    let (page_part, query) = match path.split_once('?') {
        Some((p, q)) => (p, q),
        None => (path, ""),
    };
    // The page index is the last path segment (handles `render/3`).
    let page: usize = page_part.rsplit('/').next()?.parse().ok()?;

    let mut scale = 1.0_f64;
    let mut dpr = 1.0_f64;
    for pair in query.split('&').filter(|s| !s.is_empty()) {
        if let Some((k, v)) = pair.split_once('=') {
            match k {
                "scale" => {
                    if let Ok(f) = v.parse::<f64>() {
                        scale = f;
                    }
                }
                "dpr" => {
                    if let Ok(f) = v.parse::<f64>() {
                        dpr = f;
                    }
                }
                _ => {}
            }
        }
    }
    Some(PageRequest { page, scale, dpr })
}

/// Render one page of `doc` to PNG bytes per the given request.
///
/// # Parameters
/// - `doc`: the parsed document to render from (read-only).
/// - `req`: the page/scale/dpr to render.
///
/// # Returns
/// PNG-encoded bytes (RGBA, 8-bit), ready to return as `image/png` from the
/// custom-protocol handler, or a [`pdf_core::error::PdfError`] on failure.
pub fn render_png(doc: &PdfDocument, req: PageRequest) -> Result<Vec<u8>> {
    let (w, h, rgba) = render_page_rgba(doc, req.page, req.render_scale())?;
    Ok(encode_png(w, h, &rgba))
}

/// Encode straight RGBA8 pixels as a PNG.
///
/// Kept separate from [`render_png`] so it can be unit-tested without a
/// document and reused by the thumbnail cache.
fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width.max(1), height.max(1));
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        // `write_header` and the row write can only fail on an I/O error against
        // our in-memory `Vec`, which does not happen; fall back to empty bytes
        // rather than panicking to honour the no-panic rule.
        if let Ok(mut writer) = encoder.write_header() {
            let _ = writer.write_image_data(rgba);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn parse_full_uri() {
        let r = parse_request("pdfpage://render/3?scale=1.5&dpr=2").unwrap();
        assert_eq!(r.page, 3);
        assert_eq!(r.scale, 1.5);
        assert_eq!(r.dpr, 2.0);
        assert_eq!(r.render_scale(), 3.0);
    }

    #[test]
    fn parse_defaults_when_query_absent() {
        let r = parse_request("pdfpage://render/0").unwrap();
        assert_eq!(r.page, 0);
        assert_eq!(r.scale, 1.0);
        assert_eq!(r.dpr, 1.0);
    }

    #[test]
    fn parse_bare_path() {
        let r = parse_request("render/7?scale=2").unwrap();
        assert_eq!(r.page, 7);
        assert_eq!(r.scale, 2.0);
    }

    #[test]
    fn parse_rejects_non_numeric_page() {
        assert!(parse_request("pdfpage://render/abc").is_none());
    }

    #[test]
    fn encode_png_has_signature() {
        // 1×1 transparent pixel.
        let png_bytes = encode_png(1, 1, &[0, 0, 0, 0]);
        // PNG magic number.
        assert_eq!(&png_bytes[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    }
}
