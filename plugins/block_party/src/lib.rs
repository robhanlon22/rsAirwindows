//! BlockParty · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, linked::squish, math, noise};

// Two interleaved limiters both modify the audible sample and the next thresholds.
impl airwindows_dsp::resample::Direct<2> for State {
    fn direct(input: [f64; 2], p: &[f32; 2]) -> [f64; 2] {
        input.map(|v| v.clamp(-0.999, 0.999) * (1. - f64::from(p[1])))
    }
}
type Clocked = airwindows_dsp::resample::Calibrated<State, 2>;
type Smoothed = airwindows_dsp::ramp::Continuous<
    Limiter,
    2,
    { u64::MAX },
    airwindows_dsp::ramp::Reversible<0b01>,
>;
airwindows_dsp::plugin!(stereo, Smoothed, metadata::METADATA);

#[derive(Default)]
struct Limiter(Clocked);
impl Kernel<2> for Limiter {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self(airwindows_dsp::Kernel::prepared(c))
    }
    fn reset(&mut self) {
        self.0.reset();
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0.render(precision, sample_rate, params, left, right);
        if sample_rate != 44_100. {
            // The reconstruction filter can overshoot a hard edge.
            for sample in left.iter_mut().chain(right) {
                *sample = sample.clamp(-0.999, 0.999);
            }
        }
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

#[derive(Debug)]
struct Channel {
    compressor: squish::Compressor,
    thresholds: [f64; 2],
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            compressor: Default::default(),
            thresholds: [1.0; 2],
        }
    }
}

impl Channel {
    fn process(&mut self, input: f64, target: f64, voicing: f64, scale: f64) -> f64 {
        let (drive, makeup) = squish::makeup(self.thresholds[0]);
        let mut sample = input * drive;
        let gain = self.compressor.process(scale, |bank| {
            // Unlike PurestSquish, the first limiter reshapes the signal
            // that reaches the second, and both affect the audible sample.
            let threshold = &mut self.thresholds[usize::from(bank >= 3)];
            if sample.abs() <= *threshold {
                *threshold = target;
                return (sample.abs(), None);
            }
            let edge = target * (1.0 - voicing);
            sample = sample * voicing + edge.copysign(sample);
            *threshold = sample.abs();
            let ratio = target / *threshold;
            let attack = if ratio < *threshold { target } else { ratio };
            (sample.abs(), Some(attack))
        });
        sample * gain * makeup
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[pound, wet] = params;
        let scale = math::scale(sample_rate);
        let target = squish::threshold(pound);
        let voicing = 0.6180339887498949;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let frame =
                std::array::from_fn(|i| self.channels[i].process(dry[i], target, voicing, scale));
            let mixed = math::mix(dry, frame, f64::from(wet));
            [*l, *r] = self
                .noise
                .output(mixed.map(|x| x.clamp(-0.999, 0.999)), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dry_mix_keeps_the_final_ceiling() {
        let mut state = State::default();
        let mut left = [1.5];
        let mut right = [-1.5];
        state.render(
            Precision::Double,
            44100.0,
            &[1.0, 0.0],
            &mut left,
            &mut right,
        );
        assert_eq!([left[0], right[0]], [0.999, -0.999]);
    }
}
