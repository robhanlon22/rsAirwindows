//! Donut · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, bezi,
    filters::svf::{Section, Tuning},
    math, noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Donut",
    "rsdonu",
    &[
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("BaseFrq", 1.0),
        Parameter::new("MoveFrq", 0.5),
        Parameter::new("BaseRes", 0.0),
        Parameter::new("MoveRes", 0.5),
        Parameter::new("Output", 1.0),
    ],
);

const MAX_FREQUENCY: f64 = 1.225;

struct Modulation {
    attack: f64,
    release: f64,
    frequency: f64,
    damping: f64,
    range: [f64; 2],
}

#[derive(Debug, Default)]
struct Channel {
    peak: f64,
    envelope: bezi::Envelope,
    filter: Section,
}

impl Channel {
    fn process(&mut self, input: f64, tuning: Tuning, motion: &Modulation) -> f64 {
        self.peak = (self.peak - motion.release).max(input.abs());
        let level = self.envelope.track(self.peak, motion.attack);
        let modulated = tuning.modulate(
            level * motion.frequency,
            level * motion.damping,
            motion.range,
        );
        self.filter.process(input, modulated)
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    previous: Option<Tuning>,
    noise: noise::Stereo,
}

impl Kernel<7> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 7],
        left: &mut [f64],
        right: &mut [f64],
    ) {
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
        let speed = |control: f64| ((1.0 - control).powf(6.0) / scale).clamp(1e-5, 1.0);
        let motion = Modulation {
            attack: speed(attack),
            release: speed(release),
            frequency: move_freq * 2.0 - 1.0,
            damping: move_res * (-2.0) + 1.0,
            range: [0.004 / scale, MAX_FREQUENCY],
        };
        let target = Tuning::new([frequency, resonance, output], scale, MAX_FREQUENCY);
        let previous = self.previous.replace(target).unwrap_or(target);
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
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
