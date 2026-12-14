//! Pear · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Pear",
    "rspear",
    &[
        Parameter::new("bitFreq", 1.0),
        Parameter::new("Poles", 0.5),
        Parameter::new("Inv/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct Pole {
    previous: f64,
    slew: f64,
}

impl Pole {
    fn process(&mut self, input: f64, frequency: f64) -> f64 {
        let slew = (input - self.previous + self.slew) * frequency * 0.5;
        self.previous = frequency * input + (1.0 - frequency) * (self.previous + self.slew);
        self.slew = slew;
        self.previous
    }
}

#[derive(Debug, Default)]
struct State {
    poles: [[Pole; 2]; 10],
    noise: crate::noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[bit_frequency, poles, mix] = params;
        let octave = (crate::math::scale(sample_rate).floor() as i32).clamp(1, 3) - 1;
        let shift = (10.0 - f64::from(bit_frequency) * 10.0 + f64::from(octave)) as i32;
        let frequency = 2.0_f64.powi(-shift);
        // The original loop runs one more stage for any fractional remainder.
        let count = (poles * 10.0).ceil() as usize;
        let wet = f64::from(mix) * 2.0 - 1.0;
        let dry = (2.0 - f64::from(mix) * 2.0).min(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let [dry_l, dry_r] = self.noise.input(*l, *r);
            let (mut a, mut b) = (dry_l, dry_r);
            for [left_pole, right_pole] in &mut self.poles[..count] {
                a = left_pole.process(a, frequency);
                b = right_pole.process(b, frequency);
            }
            [*l, *r] = self
                .noise
                .output([a * wet + dry_l * dry, b * wet + dry_r * dry], precision);
        }
    }
}
