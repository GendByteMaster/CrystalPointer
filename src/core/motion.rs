//! Motion math utilities.

use std::f32::consts::SQRT_2;

/// Compute a per-tick delta from direction, speed, and elapsed time.
///
/// The `direction` tuple is a unit vector of -1, 0, or 1 per axis. When
/// `normalize_diagonal` is set, diagonals are scaled so total speed stays
/// consistent with cardinal movement.
pub fn compute_delta(
    direction: (i32, i32),
    speed: f32,
    dt: f32,
    normalize_diagonal: bool,
) -> (f32, f32) {
    let (x, y) = direction;
    if x == 0 && y == 0 {
        return (0.0, 0.0);
    }

    let mut dx = x as f32;
    let mut dy = y as f32;

    if normalize_diagonal && x != 0 && y != 0 {
        let scale = 1.0 / SQRT_2;
        dx *= scale;
        dy *= scale;
    }

    let distance = speed * dt;
    (dx * distance, dy * distance)
}

#[cfg(test)]
mod tests {
    use super::compute_delta;

    #[test]
    fn diagonal_is_normalized() {
        let (dx, dy) = compute_delta((1, 1), 100.0, 1.0, true);
        let length = (dx * dx + dy * dy).sqrt();
        assert!((length - 100.0).abs() < 0.001);
    }

    #[test]
    fn diagonal_is_raw_when_disabled() {
        let (dx, dy) = compute_delta((1, 1), 100.0, 1.0, false);
        assert_eq!(dx, 100.0);
        assert_eq!(dy, 100.0);
    }
}
