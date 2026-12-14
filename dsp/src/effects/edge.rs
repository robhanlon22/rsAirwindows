//! Edge · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Edge",
    "rsedge",
    &[
        Parameter::new("Gain", 0.1),
        Parameter::new("Lowpass", 1.0),
        Parameter::new("Highpass", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    bass: [f64; 2],
    filters: [crate::biquad::Stereo; 7],
}

impl State {
    fn retune(&mut self, cutoff: f64) {
        if self.filters[0].freq == cutoff {
            return;
        }
        let resonance = [
            4.46570214, 1.51387132, 0.93979296, 0.70710678, 0.59051105, 0.52972649, 0.50316379,
        ];
        for (filter, q) in self.filters.iter_mut().zip(resonance) {
            filter.freq = cutoff;
            filter.reso = q;
            filter.retune_lowpass();
        }
        // Only the last section feeds the output directly. When its poles
        // approach DC or Nyquist, a mismatch between the old integrators
        // can ring for hundreds of samples, even if both are small.
        let stage = &mut self.filters[6];
        let headroom = 4.0 * (1.0 - stage.b1.abs() + stage.b2).sqrt();
        for (first, second) in [
            (&mut stage.s_l1, &mut stage.s_l2),
            (&mut stage.s_r1, &mut stage.s_r2),
        ] {
            let mismatch = (*first - stage.b1.signum() * *second).abs();
            if mismatch > headroom {
                let gain = headroom / mismatch;
                *first *= gain;
                *second *= gain;
            }
        }
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [gain, lowpass, highpass, pad, wet] = params.map(f64::from);
        let gain = gain * 4.0 + 0.5;
        let cutoff = (lowpass * 25000.0 / rate).clamp(0.001, 0.49);
        let amount = (highpass.powf(3.0) * 0.5).max(1e-8) / crate::math::scale(rate);
        self.retune(cutoff);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let dry = [*l, *r];
            let mut frame: [f64; 2] = std::array::from_fn(|i| {
                if self.bass[i].abs() < 1.18e-33 {
                    self.bass[i] = 0.0;
                }
                crate::console::channel::highpass(input[i], &mut self.bass[i], amount)
            });
            for (index, filter) in self.filters.iter_mut().enumerate() {
                if index != 0 {
                    frame = frame.map(|x| (x * gain).clamp(-1.0, 1.0));
                }
                frame = [filter.left(frame[0]), filter.right(frame[1])];
            }
            let output = std::array::from_fn(|i| frame[i] * wet * pad + dry[i] * (1.0 - wet));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
