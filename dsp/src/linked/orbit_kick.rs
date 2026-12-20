use super::Dynamics;

#[derive(Debug, Default)]
pub struct OrbitKick {
    orbit: f64,
    position: f64,
    speed: f64,
}
#[derive(Debug)]
pub struct Settings {
    drop: f64,
    zone: f64,
    start: f64,
    envelope: f64,
    threshold: f64,
    dry: f64,
    wet: f64,
}
impl OrbitKick {
    fn trigger(&mut self, sample: f64, s: &Settings) {
        if sample > self.speed * s.start * 2.0 && sample > s.threshold {
            self.speed = sample * s.start;
        }
    }
    fn oscillator(&mut self, s: &Settings) -> f64 {
        self.position += self.speed * s.start;
        self.speed /= s.drop + self.speed * s.zone * s.start;
        if self.position > 31415.92653589793 {
            self.position -= 31415.92653589793;
        }
        self.orbit += self.position.cos() * 0.001;
        self.orbit *= 0.998272;
        let envelope = self.speed.cbrt() * s.envelope;
        if envelope < 1.0 {
            self.orbit *= envelope;
        }
        self.orbit * 2.0
    }
}
/// Delay the overlapping dry signal by the trigger and oscillator
/// conversion time so their relative phase does not depend on the host.
impl crate::resample::Direct<6> for OrbitKick {
    fn direct(input: [f64; 2], params: &[f32; 6]) -> [f64; 2] {
        let dry = (2. - 2. * f64::from(params[5])).min(1.);
        input.map(|x| x * dry)
    }
}
impl Dynamics<6> for OrbitKick {
    type Settings = Settings;
    fn prepare<const N: usize>(&mut self, _sample_rate: f64, params: &[f32; 6]) -> Settings {
        let &[
            control_drop,
            control_shape,
            control_start,
            control_finish,
            control_thresh,
            control_dry_wet,
        ] = params;
        let drop: f64 = 1.0 + f64::from(control_drop) * 0.001;
        let zone = f64::from(control_shape) * 0.01;
        let start = f64::from(control_start);
        let mut envelope: f64 = 9.0 - (1.0 - f64::powf(1.0 - f64::from(control_finish), 2.0)) * 4.0;
        envelope *= start * 0.4 + 0.6;
        let threshold = f64::powf(f64::from(control_thresh), 3.0);
        let mut wet = f64::from(control_dry_wet) * 2.0;
        let mut dry: f64 = 2.0 - wet;
        if wet > 1.0 {
            wet = 1.0;
        }
        if dry > 1.0 {
            dry = 1.0;
        }
        Settings {
            drop,
            zone,
            start,
            envelope,
            threshold,
            dry,
            wet,
        }
    }

    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Settings) -> [f64; N] {
        self.trigger(dry[0], s);
        if N > 1 {
            self.trigger(dry[1], s);
        }
        let kick = self.oscillator(s);
        dry.map(|x| kick * s.wet + x * s.dry)
    }
}
