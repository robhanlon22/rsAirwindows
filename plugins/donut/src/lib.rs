//! Donut · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, bezi,
    filters::svf::{Filter, Tuning},
    math, noise, ramp,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

const MAX_FREQUENCY: f64 = 1.225;

struct Modulation {
    attack: f64,
    release: f64,
    frequency: f64,
    damping: f64,
    scale: f64,
}

#[derive(Debug, Default)]
struct Channel {
    peak: f64,
    level: f64,
    envelope: bezi::Envelope,
    filter: Filter,
}

impl Channel {
    fn detect(&mut self, input: f64, motion: &Modulation) {
        self.peak = (self.peak - motion.release).max(input.abs());
        self.level = self.envelope.track(self.peak, motion.attack);
    }

    fn process(&mut self, input: f64, tuning: Tuning, motion: &Modulation) -> f64 {
        let level = self.level;
        let modulated = tuning.modulate(
            level * motion.frequency,
            level * motion.damping,
            [0.004, MAX_FREQUENCY],
        );
        let (active, shift) = modulated.at_scale(motion.scale);
        self.filter.process_aligned(input, active, shift)
    }
}

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    channels: [Channel; 2],
    detector: airwindows_dsp::resample::Detector,
    previous: Option<Tuning>,
    noise: noise::Stereo,
}

impl Kernel<7> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 7],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let [
            attack,
            release,
            frequency,
            move_freq,
            resonance,
            move_res,
            output,
        ] = params.map(f64::from);
        let scale = math::scale(rate);
        let speed = |control: f64| (1.0 - control).powf(6.0).clamp(1e-5, 1.0);
        let motion = Modulation {
            attack: speed(attack),
            release: speed(release),
            frequency: move_freq * 2.0 - 1.0,
            damping: move_res * (-2.0) + 1.0,
            scale,
        };
        let target = Tuning::design([frequency, resonance, output], MAX_FREQUENCY);
        let previous = span.retarget(&mut self.previous, target, Tuning::interpolate);
        for (l, r, ramp) in span.frames(left, right) {
            let input = self.noise.input(*l, *r);
            if let Some(measured) = self.detector.input(input, rate) {
                for (channel, x) in self.channels.iter_mut().zip(measured) {
                    channel.detect(x, &motion);
                }
            }
            let tuning = previous.interpolate(target, ramp);
            let output =
                std::array::from_fn(|ch| self.channels[ch].process(input[ch], tuning, &motion));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alternating_resonance_at_full_frequency_keeps_the_filter_bounded() {
        for rate in [44100.0, 192000.0] {
            let mut state = State::default();
            for block in 0..5200 {
                let (resonance, x) = if block % 2 == 0 {
                    (1.0, 0.125)
                } else {
                    (0.0, -0.25)
                };
                let mut l = [x];
                let mut r = [x * -0.75];
                state.render(
                    Precision::Double,
                    rate,
                    &[0.5, 0.5, 1.0, 0.5, resonance, 0.5, 1.0],
                    &mut l,
                    &mut r,
                );
                assert!(
                    l[0].abs() < 4096.0 && r[0].abs() < 4096.0,
                    "{rate} Hz, block {block} gave {l:?} {r:?}"
                );
            }
        }
    }
}
