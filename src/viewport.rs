//! Viewport model — zoom, fit modes, and PDF↔screen coordinate transforms.
//!
//! Ported from the TypeScript `packages/pdf-ui-core` (`canvas.ts`, `dpi.ts`,
//! viewport math) so desktop and mobile share one implementation in Rust.
//!
//! PDF user space has its origin at the bottom-left with Y increasing upward.
//! Screen/CSS space has its origin at the top-left with Y increasing downward.
//! [`Viewport::pdf_to_css`] performs the flip plus scale; [`Viewport::css_to_pdf`]
//! is its inverse (used to map pointer events back to PDF coordinates for hit
//! testing annotations, form fields, and text selection).

/// Minimum zoom factor (25%).
pub const MIN_SCALE: f64 = 0.25;
/// Maximum zoom factor (500%).
pub const MAX_SCALE: f64 = 5.0;
/// Zoom increment for the +/- buttons and Ctrl+wheel steps.
pub const ZOOM_STEP: f64 = 0.25;

/// How a page should be sized relative to the available viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitMode {
    /// Use the explicit [`Viewport::scale`] value.
    Actual,
    /// Scale so the page width fills the viewport width.
    Width,
    /// Scale so the whole page fits within the viewport.
    Page,
}

/// A rectangle in any coordinate space, as `(x, y, width, height)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// The viewing transform for the page list.
#[derive(Clone, Copy, Debug)]
pub struct Viewport {
    /// Logical zoom factor (1.0 == 100% == 72 DPI).
    pub scale: f64,
    /// Device pixel ratio. Render at `scale * dpr` for crisp output on HiDPI.
    pub dpr: f64,
    /// Active fit mode; `Actual` honours `scale` directly.
    pub fit: FitMode,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            scale: 1.0,
            dpr: 1.0,
            fit: FitMode::Width,
        }
    }
}

impl Viewport {
    /// The scale to pass to the renderer for a crisp bitmap (`scale * dpr`).
    pub fn render_scale(&self) -> f64 {
        self.scale * self.dpr
    }

    /// Clamp a desired zoom factor into `[MIN_SCALE, MAX_SCALE]`.
    pub fn clamp_scale(scale: f64) -> f64 {
        scale.clamp(MIN_SCALE, MAX_SCALE)
    }

    /// Return a copy zoomed by one [`ZOOM_STEP`] in the given direction.
    ///
    /// # Parameters
    /// - `direction`: positive to zoom in, negative to zoom out.
    pub fn zoomed(self, direction: i32) -> Self {
        let delta = if direction >= 0 {
            ZOOM_STEP
        } else {
            -ZOOM_STEP
        };
        Self {
            scale: Self::clamp_scale(self.scale + delta),
            fit: FitMode::Actual,
            ..self
        }
    }

    /// Compute the effective scale for a page under the current fit mode.
    ///
    /// # Parameters
    /// - `page_w_pt`, `page_h_pt`: page size in PDF points.
    /// - `avail_w`, `avail_h`: available viewport size in CSS pixels.
    pub fn effective_scale(
        &self,
        page_w_pt: f64,
        page_h_pt: f64,
        avail_w: f64,
        avail_h: f64,
    ) -> f64 {
        let s = match self.fit {
            FitMode::Actual => self.scale,
            FitMode::Width => safe_div(avail_w, page_w_pt),
            FitMode::Page => safe_div(avail_w, page_w_pt).min(safe_div(avail_h, page_h_pt)),
        };
        Self::clamp_scale(s)
    }

    /// Convert a PDF-space rectangle to a CSS-space rectangle.
    ///
    /// # Parameters
    /// - `rect`: rectangle in PDF user space (origin bottom-left).
    /// - `page_h_pt`: page height in points (needed to flip the Y axis).
    /// - `scale`: effective scale (logical CSS scale, not multiplied by DPR).
    pub fn pdf_to_css(&self, rect: Rect, page_h_pt: f64, scale: f64) -> Rect {
        Rect {
            x: rect.x * scale,
            // Flip Y: CSS top = (page height − PDF top) × scale.
            y: (page_h_pt - (rect.y + rect.height)) * scale,
            width: rect.width * scale,
            height: rect.height * scale,
        }
    }

    /// Convert a CSS-space point back to PDF user space (for hit testing).
    ///
    /// # Parameters
    /// - `css_x`, `css_y`: point in CSS pixels relative to the page's top-left.
    /// - `page_h_pt`: page height in points.
    /// - `scale`: effective scale.
    ///
    /// # Returns
    /// `(pdf_x, pdf_y)` in PDF user space.
    pub fn css_to_pdf(&self, css_x: f64, css_y: f64, page_h_pt: f64, scale: f64) -> (f64, f64) {
        let pdf_x = safe_div(css_x, scale);
        let pdf_y = page_h_pt - safe_div(css_y, scale);
        (pdf_x, pdf_y)
    }
}

/// Divide, returning 0.0 when the denominator is 0 to avoid NaN/Inf in layout.
fn safe_div(num: f64, den: f64) -> f64 {
    if den == 0.0 {
        0.0
    } else {
        num / den
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn clamp_scale_bounds() {
        assert_eq!(Viewport::clamp_scale(0.0), MIN_SCALE);
        assert_eq!(Viewport::clamp_scale(10.0), MAX_SCALE);
        assert_eq!(Viewport::clamp_scale(1.5), 1.5);
    }

    #[test]
    fn fit_width_scales_to_viewport() {
        let vp = Viewport {
            fit: FitMode::Width,
            ..Default::default()
        };
        // A 600pt-wide page in a 1200px viewport → 2.0×.
        assert_eq!(vp.effective_scale(600.0, 800.0, 1200.0, 1000.0), 2.0);
    }

    #[test]
    fn pdf_to_css_flips_y() {
        let vp = Viewport::default();
        // A 100×20 box sitting at PDF y=700 on an 800pt-tall page, at 1×:
        // CSS top = 800 − (700 + 20) = 80.
        let css = vp.pdf_to_css(
            Rect {
                x: 50.0,
                y: 700.0,
                width: 100.0,
                height: 20.0,
            },
            800.0,
            1.0,
        );
        assert_eq!(css.x, 50.0);
        assert_eq!(css.y, 80.0);
        assert_eq!(css.height, 20.0);
    }

    #[test]
    fn css_to_pdf_is_inverse_of_pdf_to_css() {
        let vp = Viewport::default();
        let (px, py) = vp.css_to_pdf(50.0, 80.0, 800.0, 1.0);
        assert_eq!(px, 50.0);
        assert_eq!(py, 720.0); // 800 − 80
    }

    #[test]
    fn safe_div_guards_zero() {
        assert_eq!(safe_div(10.0, 0.0), 0.0);
        assert_eq!(safe_div(10.0, 2.0), 5.0);
    }
}
