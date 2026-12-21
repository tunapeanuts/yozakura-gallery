//! Variety without randomness: numbers that look random but come out the
//! same every time for the same place.
//!
//! A scene drawn with a random number generator would change each time it
//! is drawn, and flicker. Here every window, star and wave asks [`hash`]
//! about where it is instead, so the same window is lit in every frame, at
//! every size and on every machine. [`noise`] and [`noise2`] smooth those
//! numbers out into ridges, clouds and ripples that wander rather than
//! jump.

use crate::shape::smoothstep;

/// A number from 0 up to but not including 1 for the point `(x, y)`, the
/// same each time it is asked for, and unrelated to the number for any
/// other point. `salt` gives another set of numbers for the same points,
/// so that, say, which windows are lit and how bright they are do not
/// follow each other.
///
/// ```
/// use yozakura_terminal::noise::hash;
///
/// // One star in about two hundred pixels, always the same ones.
/// let star = |x: i64, row: i64| hash(x, row, 7) < 0.005;
/// assert_eq!(star(12, 3), star(12, 3));
/// ```
pub fn hash(x: i64, y: i64, salt: u64) -> f64 {
    let mut h = (x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (y as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
        ^ salt.wrapping_mul(0x1656_67b1_9e37_79f9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 32;
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// A number from 0 to 1 that wanders smoothly along `x`: a [`hash`] at
/// each whole number, eased from one to the next. Scale `x` to set how
/// quickly it wanders; add the clock to `x` and it drifts.
///
/// ```
/// use yozakura_terminal::noise::noise;
///
/// // A far ridge, between 4 and 10 pixels above the horizon, with a rise
/// // or a dip about every 12 pixels across.
/// let ridge = |x: f64| 4.0 + 6.0 * noise(x / 12.0, 3);
/// assert!((4.0..=10.0).contains(&ridge(57.0)));
/// ```
pub fn noise(x: f64, salt: u64) -> f64 {
    let cell = x.floor();
    let (a, b) = (hash(cell as i64, 0, salt), hash(cell as i64 + 1, 0, salt));
    a + (b - a) * smoothstep(0.0, 1.0, x - cell)
}

/// A number from 0 to 1 that wanders smoothly over the plane, as
/// [`noise`] does along a line: for clouds, foliage and the grain of
/// stone.
pub fn noise2(x: f64, y: f64, salt: u64) -> f64 {
    let (cx, cy) = (x.floor(), y.floor());
    let (tx, ty) = (smoothstep(0.0, 1.0, x - cx), smoothstep(0.0, 1.0, y - cy));
    let at = |dx: i64, dy: i64| hash(cx as i64 + dx, cy as i64 + dy, salt);
    let upper = at(0, 0) + (at(1, 0) - at(0, 0)) * tx;
    let lower = at(0, 1) + (at(1, 1) - at(0, 1)) * tx;
    upper + (lower - upper) * ty
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_stay_below_one_and_differ_by_place_and_salt() {
        let all: Vec<f64> = (-50..50).map(|x| hash(x, 3, 1)).collect();
        assert!(all.iter().all(|h| (0.0..1.0).contains(h)));
        let mean = all.iter().sum::<f64>() / all.len() as f64;
        assert!((0.35..0.65).contains(&mean), "{mean}");
        assert_ne!(hash(4, 5, 1), hash(5, 4, 1));
        assert_ne!(hash(4, 5, 1), hash(4, 5, 2));
    }

    #[test]
    fn noise_meets_the_hashes_at_whole_numbers_and_wanders_between() {
        for x in -5..5 {
            assert_eq!(noise(f64::from(x), 9), hash(i64::from(x), 0, 9));
            assert_eq!(noise2(f64::from(x), 2.0, 9), hash(i64::from(x), 2, 9));
        }
        let (a, b) = (noise(3.0, 9), noise(4.0, 9));
        let middle = noise(3.5, 9);
        assert!(middle >= a.min(b) && middle <= a.max(b));
        assert!((noise(3.001, 9) - a).abs() < 0.001);
    }
}
