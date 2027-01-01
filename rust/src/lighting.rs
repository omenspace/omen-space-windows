use std::time::Duration;

pub type Rgb = [u8; 3];
pub type ZoneFrame = [Rgb; 4];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    Static(ZoneFrame),
    Breathing { color: Rgb, cycles_per_second: f64 },
    ColorCycle { cycles_per_second: f64, brightness: f64 },
    Wave { cycles_per_second: f64, brightness: f64 },
}

impl Effect {
    pub fn frame_at(self, elapsed: Duration) -> ZoneFrame {
        let seconds = elapsed.as_secs_f64();
        match self {
            Self::Static(zones) => zones,
            Self::Breathing { color, cycles_per_second } => {
                let phase = cycle_phase(seconds, cycles_per_second);
                let intensity = ((phase * std::f64::consts::TAU).sin() + 1.0) * 0.5;
                [color.map(|channel| (f64::from(channel) * intensity) as u8); 4]
            }
            Self::ColorCycle { cycles_per_second, brightness } => {
                [rainbow(cycle_phase(seconds, cycles_per_second), brightness); 4]
            }
            Self::Wave { cycles_per_second, brightness } => {
                let phase = cycle_phase(seconds, cycles_per_second);
                std::array::from_fn(|zone| rainbow(phase + 0.1 * zone as f64, brightness))
            }
        }
    }
}

fn cycle_phase(seconds: f64, cycles_per_second: f64) -> f64 {
    let cycles = seconds * cycles_per_second;
    if cycles.is_finite() {
        cycles.rem_euclid(1.0)
    } else {
        0.0
    }
}

fn rainbow(hue: f64, brightness: f64) -> Rgb {
    let sector = hue.rem_euclid(1.0) * 6.0;
    let fraction = sector.fract();
    let value = brightness.clamp(0.0, 1.0) * 255.0;
    let full = value.round_ties_even() as u8;
    let rising = (value * fraction).round_ties_even() as u8;
    let falling = (value * (1.0 - fraction)).round_ties_even() as u8;

    match sector.floor() as u8 % 6 {
        0 => [full, rising, 0],
        1 => [falling, full, 0],
        2 => [0, full, rising],
        3 => [0, falling, full],
        4 => [rising, 0, full],
        _ => [full, 0, falling],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_keeps_each_zone_color() {
        let frame = [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255; 3]];
        assert_eq!(Effect::Static(frame).frame_at(Duration::from_secs(60)), frame);
    }

    #[test]
    fn breathing_reaches_full_brightness_and_black() {
        let color = [255, 120, 40];
        let effect = Effect::Breathing { color, cycles_per_second: 0.5 };
        assert_eq!(effect.frame_at(Duration::ZERO), [[127, 60, 20]; 4]);
        assert_eq!(effect.frame_at(Duration::from_millis(500)), [color; 4]);
        assert_eq!(effect.frame_at(Duration::from_millis(1500)), [[0; 3]; 4]);
    }

    #[test]
    fn color_cycle_wraps_and_respects_brightness() {
        let effect = Effect::ColorCycle { cycles_per_second: 0.25, brightness: 0.5 };
        assert_eq!(effect.frame_at(Duration::ZERO), [[128, 0, 0]; 4]);
        assert_eq!(effect.frame_at(Duration::from_secs(1)), [[64, 128, 0]; 4]);
        assert_eq!(effect.frame_at(Duration::from_secs(4)), [[128, 0, 0]; 4]);
    }

    #[test]
    fn wave_offsets_the_four_zones() {
        let effect = Effect::Wave { cycles_per_second: 0.5, brightness: 1.0 };
        assert_eq!(
            effect.frame_at(Duration::ZERO),
            [[255, 0, 0], [255, 153, 0], [204, 255, 0], [51, 255, 0]]
        );
        assert_eq!(effect.frame_at(Duration::from_secs(2)), effect.frame_at(Duration::ZERO));
    }
}
