//! DeBez · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    de_rez::{self, Quantizer},
    noise,
    reverb::{CaptureFade, Clock},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<
    airwindows_dsp::resample::Calibrated<State, 3, airwindows_dsp::resample::Linear<2, true>>,
    3,
    0b111,
>;

fn quantizer(resolution: f64) -> Quantizer {
    let control = resolution - 1.0;
    let bits = ((1.0 - control.abs()) * 16.0).clamp(0.5, 16.0);
    if control < 0.0 {
        Quantizer::biased(bits)
    } else {
        Quantizer::new(bits)
    }
}

#[derive(Debug, Default, Clone)]
struct Channel {
    sum: f64,
    previous_sum: f64,
    points: [f64; 3],
    previous_output: f64,
}

impl Channel {
    fn capture(&mut self, quantizer: Quantizer) {
        let total = std::mem::take(&mut self.sum);
        let average = (total + self.previous_sum) * 0.5;
        self.previous_sum = total;
        self.points = [quantizer.quantize(average), self.points[0], self.points[1]];
    }

    fn reconstruct(&mut self, t: f64) -> f64 {
        let output = de_rez::quadratic_sum(self.points, t) * 0.125;
        output + std::mem::replace(&mut self.previous_output, output)
    }
}

#[derive(Debug, Clone)]
struct Capture {
    channels: [Channel; 2],
    phase: f64,
}

impl Default for Capture {
    fn default() -> Self {
        Self {
            channels: Default::default(),
            phase: 1.,
        }
    }
}

impl Capture {
    fn process(&mut self, clock: &Clock, input: [f64; 2], quantizer: Quantizer) -> [f64; 2] {
        for (channel, x) in self.channels.iter_mut().zip(input) {
            channel.sum += x * clock.step;
        }
        if clock.advance(&mut self.phase) {
            for channel in &mut self.channels {
                channel.capture(quantizer);
            }
        }
        std::array::from_fn(|ch| self.channels[ch].reconstruct(self.phase * clock.trim()))
    }
}

#[derive(Debug, Default)]
struct State {
    sampler: CaptureFade<Capture>,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[frequency, resolution, mix] = params;
        let clock = Clock::capture(frequency);
        let quantizer = quantizer(f64::from(resolution) * 2.);
        let mix = f64::from(mix) * 2.;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let captured = self.sampler.render(clock, rate, |state, clock| {
                state.process(clock, input, quantizer)
            });
            let blend = mix - 1.0;
            let dry = (1.0 - blend).clamp(0.0, 1.0);
            let wet = blend.clamp(-1.0, 1.0);
            let output = std::array::from_fn(|ch| wet * captured[ch] + dry * input[ch]);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepped_and_continuous_clocks_differ_only_after_crossing_one() {
        for (control, expected) in [(0.25, 0.0), (0.75, 0.125)] {
            let clock = Clock::capture(control);
            let mut phase = 0.875;
            assert!(!clock.advance(&mut phase));
            assert!(clock.advance(&mut phase));
            assert_eq!(phase, expected);
        }
    }
}
