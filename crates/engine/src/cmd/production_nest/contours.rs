//! Upright stock placement by the top and bottom of the printable contour in narrow vertical strips.
//! The column profile encloses the whole curve between samples. Holes are reserved for the panel.
const COLUMNS: usize = 320;

pub struct Profile {
    strips: Vec<(f64, f64)>,
    width: f64,
    height: f64,
}

#[derive(Clone)]
pub struct Strip {
    width: f64,
    height: f64,
    pitch: f64,
    pad: f64,
    bottom: Vec<f64>,
}

impl Strip {
    pub fn new(width: f64, height: f64, spacing: f64, tolerance: f64) -> Self {
        let pad = spacing / 2.0 + tolerance;
        let pitch = (width.max(0.0) + 2.0 * pad).max(1e-9) / COLUMNS as f64;
        Self { width, height, pitch, pad, bottom: vec![f64::NEG_INFINITY; COLUMNS] }
    }

    /// Coordinates are local to the exact bounds of the unpadded, outward bleed contour.
    pub fn profile(&self, edges: impl IntoIterator<Item = ([f64; 2], [f64; 2])>, width: f64, height: f64) -> Option<Profile> {
        if width <= 0.0 || height <= 0.0 || width > self.width || height > self.height {
            return None;
        }
        let count = (((width + 2.0 * self.pad) / self.pitch).ceil() as usize).clamp(1, COLUMNS);
        let mut strips = vec![(f64::INFINITY, f64::NEG_INFINITY); count];
        for (mut a, mut b) in edges {
            if a[0] > b[0] {
                std::mem::swap(&mut a, &mut b);
            }
            let start = (a[0] / self.pitch).floor() as usize;
            let end = (((b[0] + 2.0 * self.pad) / self.pitch).floor() as usize).min(count - 1);
            for (i, span) in strips.iter_mut().enumerate().take(end + 1).skip(start.min(count - 1)) {
                // A physical strip starts pad units before the placement origin. Project the
                // edge within its horizontal padding, then expand its vertical support as well.
                let (mut low, mut high) = (a[1], b[1]);
                if b[0] > a[0] {
                    let at = |x: f64| a[1] + (b[1] - a[1]) * ((x - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
                    low = at(i as f64 * self.pitch - 2.0 * self.pad);
                    high = at((i + 1) as f64 * self.pitch);
                }
                span.0 = span.0.min(low.min(high) - self.pad);
                span.1 = span.1.max(low.max(high) + self.pad);
            }
        }
        strips.iter().any(|s| s.0.is_finite()).then_some(Profile { strips, width, height })
    }

    pub fn place(&mut self, shape: &Profile) -> Option<(f64, f64)> {
        let mut best = None;
        for (column, occupied) in self.bottom.windows(shape.strips.len()).enumerate() {
            let x = column as f64 * self.pitch;
            if x + shape.width > self.width + 1e-9 {
                break;
            }
            let y = occupied.iter().zip(&shape.strips).map(|(bottom, (top, _))| bottom - top).fold(0.0, f64::max);
            if y + shape.height <= self.height + 1e-9 && best.is_none_or(|(_, best_y)| y < best_y) {
                best = Some((column, y));
            }
        }
        let (column, y) = best?;
        for (bottom, (_, edge)) in self.bottom[column..].iter_mut().zip(&shape.strips) {
            *bottom = bottom.max(y + edge);
        }
        Some((column as f64 * self.pitch, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sloping_edges_share_stock_width_without_changing_the_requested_clearance() {
        // A pair of complementary triangular panel silhouettes in a 102 × 100 sheet.
        let mut strip = Strip::new(102.0, 102.0, 3.0, 0.01);
        let build = |verts: [[f64; 2]; 3]| strip.profile((0..3).map(|i| (verts[i], verts[(i + 1) % 3])), 90.0, 90.0).unwrap();
        let upper = build([[0.0, 0.0], [90.0, 0.0], [0.0, 90.0]]);
        let lower = build([[90.0, 0.0], [90.0, 90.0], [0.0, 90.0]]);
        let (ax, ay) = strip.place(&upper).unwrap();
        let (bx, by) = strip.place(&lower).unwrap();
        assert!((bx - ax + by - ay) / 2.0_f64.sqrt() >= 3.0);
        assert!(by < ay + 90.0 && bx < ax + 90.0);
    }
}
