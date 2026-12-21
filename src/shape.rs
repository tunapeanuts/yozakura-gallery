//! Edges and outlines: a soft edge between two values, and a line through
//! a few points for a ridge, a roofline or the top of a crag.

/// 0 up to `from`, 1 from `to` on, and an eased climb between them, flat
/// at both ends: for the soft edge of a glow, the fall of light down a
/// wall, or the haze thickening toward the horizon. `from` may lie above
/// `to` for a value that falls instead.
///
/// ```
/// use yozakura_terminal::shape::smoothstep;
///
/// // A moon's glow: full at its edge, 8 pixels across, gone 30 out.
/// let glow = |distance: f64| 1.0 - smoothstep(4.0, 30.0, distance);
/// assert_eq!(glow(3.0), 1.0);
/// assert_eq!(glow(17.0), 0.5);
/// assert_eq!(glow(40.0), 0.0);
/// ```
pub fn smoothstep(from: f64, to: f64, x: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The height at `x` of the line through `points`, each `(x, height)` and
/// in order of `x`, joined straight and level beyond the first and the
/// last. With no points it is not a number.
///
/// ```
/// use yozakura_terminal::shape::profile;
///
/// // A headland: rising from the shore to its top, then dropping to a
/// // cliff.
/// let headland = [(0.0, 2.0), (30.0, 14.0), (38.0, 15.0), (44.0, 1.0)];
/// assert_eq!(profile(&headland, 15.0), 8.0);
/// assert_eq!(profile(&headland, -5.0), 2.0);
/// assert_eq!(profile(&headland, 90.0), 1.0);
/// ```
pub fn profile(points: &[(f64, f64)], x: f64) -> f64 {
    let (Some(&first), Some(&last)) = (points.first(), points.last()) else {
        return f64::NAN;
    };
    if x <= first.0 {
        return first.1;
    }
    if x >= last.0 {
        return last.1;
    }
    points
        .windows(2)
        .find(|pair| x >= pair[0].0 && x <= pair[1].0)
        .map_or(last.1, |pair| {
            let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
            y0 + (y1 - y0) * (x - x0) / (x1 - x0)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoothstep_is_flat_at_both_ends_and_can_fall() {
        assert_eq!(smoothstep(2.0, 4.0, 1.0), 0.0);
        assert_eq!(smoothstep(2.0, 4.0, 3.0), 0.5);
        assert_eq!(smoothstep(2.0, 4.0, 9.0), 1.0);
        assert_eq!(smoothstep(4.0, 2.0, 1.0), 1.0);
        assert!(smoothstep(2.0, 4.0, 2.1) < 0.05);
    }

    #[test]
    fn a_profile_of_one_point_is_level_and_of_none_is_not_a_number() {
        assert_eq!(profile(&[(3.0, 7.0)], -1.0), 7.0);
        assert_eq!(profile(&[(3.0, 7.0)], 3.0), 7.0);
        assert_eq!(profile(&[(3.0, 7.0)], 8.0), 7.0);
        assert!(profile(&[], 1.0).is_nan());
    }
}
