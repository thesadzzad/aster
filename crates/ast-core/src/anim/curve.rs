//! Easing curves.
//!
//! Each curve maps 0 to 0 and 1 to 1, so an animation always starts and
//! ends where it should.

/// How a value moves from one point to another.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Curve {
    /// The standard curve for something appearing. Fast out, gentle in.
    Standard,
    /// The curve for something moving between two places.
    Emphasized,
    /// No easing at all.
    Linear,
}

impl Curve {
    /// The cubic bezier control points, as wgpu and CSS both use them.
    pub fn control_points(&self) -> [f32; 4] {
        match self {
            Curve::Standard => [0.2, 0.0, 0.0, 1.0],
            Curve::Emphasized => [0.4, 0.0, 0.2, 1.0],
            Curve::Linear => [0.0, 0.0, 1.0, 1.0],
        }
    }

    /// Apply the curve to a progress value from 0 to 1.
    pub fn apply(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        let [x1, y1, x2, y2] = self.control_points();
        cubic_bezier(x1, y1, x2, y2, t)
    }
}

/// Solve a cubic bezier for a given x, then return the matching y.
///
/// Newton-Raphson with a bisection fallback, which is what browsers do.
fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }

    // The parametric curve, and its derivative.
    let sample = |t: f32| {
        let inverse = 1.0 - t;
        3.0 * inverse * inverse * t * x1 + 3.0 * inverse * t * t * x2 + t * t * t
    };
    let sample_y = |t: f32| {
        let inverse = 1.0 - t;
        3.0 * inverse * inverse * t * y1 + 3.0 * inverse * t * t * y2 + t * t * t
    };
    let derivative = |t: f32| {
        let inverse = 1.0 - t;
        3.0 * inverse * inverse * x1 + 6.0 * inverse * t * (x2 - x1) + 3.0 * t * t * (1.0 - x2)
    };

    // Newton-Raphson.
    let mut t = x;
    for _ in 0..8 {
        let error = sample(t) - x;
        if error.abs() < 1e-6 {
            return sample_y(t);
        }
        let slope = derivative(t);
        if slope.abs() < 1e-6 {
            break;
        }
        t -= error / slope;
    }

    // Fall back to bisection when Newton cannot make progress.
    let mut low = 0.0f32;
    let mut high = 1.0f32;
    t = x;
    for _ in 0..32 {
        let value = sample(t);
        if (value - x).abs() < 1e-6 {
            break;
        }
        if value > x {
            high = t;
        } else {
            low = t;
        }
        t = (low + high) / 2.0;
    }
    sample_y(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_curve_starts_at_zero() {
        for curve in [Curve::Standard, Curve::Emphasized, Curve::Linear] {
            assert_eq!(curve.apply(0.0), 0.0, "{curve:?}");
        }
    }

    #[test]
    fn every_curve_ends_at_one() {
        for curve in [Curve::Standard, Curve::Emphasized, Curve::Linear] {
            assert!((curve.apply(1.0) - 1.0).abs() < 1e-5, "{curve:?}");
        }
    }

    #[test]
    fn linear_is_the_identity() {
        for step in 0..=10 {
            let t = step as f32 / 10.0;
            assert!((Curve::Linear.apply(t) - t).abs() < 1e-5);
        }
    }

    #[test]
    fn values_are_monotonic() {
        for curve in [Curve::Standard, Curve::Emphasized] {
            let mut previous = 0.0;
            for step in 0..=100 {
                let t = step as f32 / 100.0;
                let value = curve.apply(t);
                assert!(value >= previous, "{curve:?} went backwards at {t}");
                previous = value;
            }
        }
    }

    #[test]
    fn out_of_range_is_clamped() {
        assert_eq!(Curve::Standard.apply(-1.0), 0.0);
        assert_eq!(Curve::Standard.apply(2.0), 1.0);
    }
}
