//! Deckwrecka · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, bass::Subsonic, clip, math, noise};

// Each phase and its random drive advance together. Preserve the full-band direct signal.
impl airwindows_dsp::resample::Direct<1> for State {
    fn direct(input: [f64; 2], p: &[f32; 1]) -> [f64; 2] {
        input.map(|x| x * (1. - f64::from(p[0]).powi(2)))
    }
}
type Clocked = airwindows_dsp::resample::Calibrated<State, 1>;
airwindows_dsp::plugin!(stereo,airwindows_dsp::ramp::Continuous<Clocked,1>,metadata::METADATA);

struct State {
    phase: usize,
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            phase: 1,
            channels: Default::default(),
            noise: Default::default(),
        }
    }
}

#[derive(Default)]
struct Channel {
    bumps: [f64; 3],
    dc: Subsonic,
}

fn random_drive(seed: &mut u32, amount: f64) -> f64 {
    let mut sum = f64::from(*seed) / noise::UINT_MAX;
    for _ in 1..6 {
        noise::xorshift(seed);
        sum += f64::from(*seed) / noise::UINT_MAX;
    }
    sum / 6.0 * amount
}

impl Channel {
    fn excite(&mut self, phase: usize, input: f64, frequency: f64) -> f64 {
        let x = &mut self.bumps[phase];
        *x += input;
        math::cubic_feedback(x, frequency);
        self.bumps[0] + self.bumps[1] + self.bumps[2]
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let wreck = f64::from(params[0]).powf(2.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r].map(noise::flush_tiny);
            let drive = [
                random_drive(&mut self.noise.left, wreck),
                random_drive(&mut self.noise.right, wreck),
            ];
            let frame = std::array::from_fn(|i| {
                let channel = &mut self.channels[i];
                channel
                    .dc
                    .release(input[i] * wreck, scale, [&mut channel.bumps]);
                let bump = channel.excite(self.phase, input[i] * drive[i], 0.01 / scale);
                let ac = channel.dc.remove(bump, 1.4e-6 / scale, 0.) * (1.0 - wreck / 2.0);
                let level = ac.abs().min(clip::SINE_LIMIT).sin();
                let clipped = if ac > 0.0 { level } else { -level };
                input[i] * (1.0 - wreck) + clipped * wreck
            });
            self.phase = (self.phase + 1) % 3;
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
