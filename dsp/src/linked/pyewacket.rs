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
impl Dynamics<3> for Pyewacket {
    const HIGH_GAIN: bool = true;

    type Settings = Settings;
    fn prepare<const N: usize>(
        &mut self,
        rate: f64,
        &[input, release, output]: &[f32; 3],
    ) -> Settings {
        let scale = crate::math::scale(rate);
        let gain = |v: f32| 10.0_f64.powf(control::<N>(f64::from(v) * 24.0 - 12.0) / 20.0);
        Settings {
            input: gain(input),
            output: gain(output),
            spacing: crate::delay::FractionalTap::new(scale),
            attack: (f64::from(release) + 0.5) * 0.006 / scale,
            decay: (f64::from(release) + 0.01) * 0.0004 / scale,
        }
    }
    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Settings) -> [f64; N] {
        let driven = dry.map(|x| x * s.input);
        self.follow(peak(driven), s);
        std::array::from_fn(|i| self.rectify(i, driven[i], s.spacing) * s.output)
    }
}
