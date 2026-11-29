//! GTK-independent canvas geometry and site hit semantics.

/// Result of interpreting a primary click on the Voronoi canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasSiteAction {
    Ignore,
    Select(u64),
    Add,
}

/// Whether a point in logical pixels hits the 14-pixel site marker radius.
pub fn marker_hit_test(dx: f64, dy: f64) -> bool {
    dx.powi(2) + dy.powi(2) <= 14.0_f64.powi(2)
}

/// Convert a logical canvas x coordinate to a normalized split position.
pub fn divider_from_canvas_x(x: f64, canvas_width: i32) -> f64 {
    if canvas_width <= 0 {
        0.5
    } else {
        (x / f64::from(canvas_width)).clamp(0.0, 1.0)
    }
}

/// Test the 12-logical-pixel direct-manipulation target around the split divider.
pub fn split_divider_hit(x: f64, canvas_width: i32, divider: f64) -> bool {
    canvas_width > 0 && (x - f64::from(canvas_width) * divider).abs() <= 12.0
}

/// Chooses selection for a hit site and addition for empty artwork.
pub fn canvas_site_action(hit: Option<u64>) -> CanvasSiteAction {
    hit.map_or(CanvasSiteAction::Add, CanvasSiteAction::Select)
}

/// Returns the creator-facing one-based label for a stable site row.
pub fn site_label(index: usize) -> String {
    format!("Site {}", index + 1)
}

/// Returns the semantic label exposed to assistive technology.
pub fn accessible_site_label(index: usize) -> String {
    site_label(index)
}

/// View state uses source-pixel scale; all drawing, hit testing and drags share this transform.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Viewport {
    pub scale: Option<f64>,
    pub pan: [f64; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageRect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}
impl Viewport {
    pub fn actual_pixels(scale_factor: i32) -> Self {
        Self {
            scale: Some(1.0 / scale_factor.max(1) as f64),
            pan: [0.0; 2],
        }
    }

    pub fn rect(self, source: [u32; 2], canvas: [f64; 2]) -> ImageRect {
        let fit = (canvas[0] / source[0].max(1) as f64).min(canvas[1] / source[1].max(1) as f64);
        let scale = self.scale.unwrap_or(fit);
        let width = source[0] as f64 * scale;
        let height = source[1] as f64 * scale;
        ImageRect {
            left: (canvas[0] - width) / 2.0 + self.pan[0],
            top: (canvas[1] - height) / 2.0 + self.pan[1],
            width,
            height,
        }
    }
}
impl ImageRect {
    pub fn position(self, point: [f64; 2]) -> Option<[f64; 2]> {
        let x = (point[0] - self.left) / self.width;
        let y = (point[1] - self.top) / self.height;
        ((0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y)).then_some([x, y])
    }
    pub fn point(self, position: [f64; 2]) -> [f64; 2] {
        [
            self.left + position[0] * self.width,
            self.top + position[1] * self.height,
        ]
    }
}
