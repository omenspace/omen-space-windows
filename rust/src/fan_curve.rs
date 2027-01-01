#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FanCurvePoint {
    pub temperature_celsius: i32,
    pub fan_speed_percent: u8,
}

/// Evaluate the worker's step curve. The last point wins at a shared threshold.
/// This calculation does not access hardware.
pub fn step_target_speed(points: &[FanCurvePoint], temperature_celsius: i32) -> u8 {
    let lowest = points.iter().min_by_key(|point| point.temperature_celsius);
    points
        .iter()
        .filter(|point| point.temperature_celsius <= temperature_celsius)
        .max_by_key(|point| point.temperature_celsius)
        .or(lowest)
        .map_or(0, |point| point.fan_speed_percent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_unsorted_steps_and_duplicate_thresholds() {
        let point = |temperature_celsius, fan_speed_percent| FanCurvePoint {
            temperature_celsius,
            fan_speed_percent,
        };
        let points = [point(70, 75), point(40, 20), point(70, 80), point(90, 100)];
        assert_eq!(step_target_speed(&points, 25), 20);
        assert_eq!(step_target_speed(&points, 69), 20);
        assert_eq!(step_target_speed(&points, 70), 80);
        assert_eq!(step_target_speed(&points, 97), 100);
        assert_eq!(step_target_speed(&[], 70), 0);
    }
}
