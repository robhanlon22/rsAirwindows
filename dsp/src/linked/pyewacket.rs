use super::{Dynamics, control, peak};

const GOLDEN: f64 = 0.6180339887498949;
const LIMIT: f64 = crate::clip::SINE_LIMIT;

#[derive(Debug)]
pub struct Pyewacket {
    level: f64,
    previous: [crate::delay::Interval; 2],
}
impl Default for Pyewacket {
    fn default() -> Self {
        Self {
            level: 1.0,
            previous: Default::default(),
        }
    }
}
#[derive(Debug)]
pub struct Settings {
    input: f64,
    output: f64,
    attack: f64,
    decay: f64,
    spacing: crate::delay::FractionalTap,
}
impl Pyewacket {
    fn follow(&mut self, peak: f64, s: &Settings) {
        if self.level < peak {
            self.level += s.attack;
        }
        self.level = self.level.min(1.0);
        if self.level > peak {
            self.level -= s.decay;
        }
        self.level = self.level.max(0.0);
    }
    fn rectify(&mut self, index: usize, input: f64, spacing: crate::delay::FractionalTap) -> f64 {
        let x = input.clamp(-LIMIT, LIMIT);
        let blur = self.level * (1.0 - GOLDEN);
        let current = 1.0 - x.abs().cos();
        let filtered = self.previous[index].delay(current, spacing) * blur + current * (1.0 - blur);
        let wet = if self.level > GOLDEN {
            GOLDEN - (self.level - GOLDEN)
        } else {
            self.level
        };
        let dry = x * (1.0 - self.level);
        if x > 0.0 {
            dry + filtered * wet
        } else {
            dry - filtered * wet
        }
    }
}
impl Settings {
    fn gain<const N: usize>(value: f32) -> f64 {
        10.0_f64.powf(control::<N>(f64::from(value) * 24.0 - 12.0) / 20.0)
    }
    fn timing(scale: f64, release: f32) -> (f64, f64) {
        (
            (f64::from(release) + 0.5) * 0.006 / scale,
            (f64::from(release) + 0.01) * 0.0004 / scale,
        )
    }
}
impl Dynamics<3> for Pyewacket {
    const HIGH_GAIN: bool = true;

    type Settings = Settings;
    fn prepare<const N: usize>(
        &mut self,
        rate: f64,
        &[input, release, output]: &[f32; 3],
    ) -> Settings {
        let scale = crate::math::scale(rate);
        let (attack, decay) = Settings::timing(scale, release);
        Settings {
            input: Settings::gain::<N>(input),
            output: Settings::gain::<N>(output),
            spacing: crate::delay::FractionalTap::new(scale),
            attack,
            decay,
        }
    }
    fn edit<const N: usize>(
        &mut self,
        rate: f64,
        old: &[f32; 3],
        p: &[f32; 3],
        s: &mut Self::Settings,
    ) {
        let scale = crate::math::scale(rate);
        if old[0] != p[0] {
            s.input = Settings::gain::<N>(p[0]);
        }
        if old[2] != p[2] {
            s.output = Settings::gain::<N>(p[2]);
        }
        if old[1] != p[1] {
            (s.attack, s.decay) = Settings::timing(scale, p[1]);
        }
    }
    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Settings) -> [f64; N] {
        let driven = dry.map(|x| x * s.input);
        self.follow(peak(driven), s);
        std::array::from_fn(|i| self.rectify(i, driven[i], s.spacing) * s.output)
    }
}
