//! Cabs · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    bass::resonance::discharge,
    convolution::{History, Tap, cabinets},
    math, noise, resample, sag,
};
use metadata::MODES;

const SPEAKERS: [&[Tap]; 6] = [
    cabinets::HP_STACK,
    cabinets::VINTAGE,
    cabinets::BOUTIQUE,
    cabinets::LARGE_COMBO,
    cabinets::SMALL_COMBO,
    cabinets::BASS_AMP,
];

type Cabinet = History<{ cabinets::LARGE_COMBO.len() }>;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

struct Slew {
    rise: f64,
    fall: f64,
}

impl Slew {
    fn new(rise: f64) -> Self {
        Self {
            rise,
            fall: rise.cbrt(),
        }
    }

    fn limit(&self, input: f64, previous: &mut f64) -> f64 {
        let change = input - *previous;
        if change > self.rise {
            *previous += self.rise;
        } else if -change > self.fall {
            *previous -= self.fall;
        } else {
            *previous = input;
        }
        *previous
    }
}

struct Settings {
    speaker: &'static [Tap],
    intensity: f64,
    dynamics: f64,
    window: usize,
    slew: Slew,
    output_slew: Slew,
    trim: f64,
    resonance: f64,
    low_pad: f64,
    dc: f64,
    off_axis: f64,
    gain: f64,
}

impl Settings {
    fn new(params: &[f32; 6]) -> Self {
        let [_, intensity, loudness, size, axis, gain] = params.map(f64::from);
        let slew = Slew::new((1.0 - loudness).powf(5.0) + 0.021);
        let output_slew = Slew::new(slew.fall.sqrt());
        let resonance = 0.0298 + (1.0 - size) / 8.0;
        Self {
            speaker: SPEAKERS[MODES.index(params[0])],
            intensity: intensity.powf(4.0),
            dynamics: 5.0 * intensity.powf(2.0) * loudness.powf(2.0),
            window: 4 + (size * 5.0) as usize,
            slew,
            trim: output_slew.fall.sqrt(),
            output_slew,
            resonance,
            low_pad: 0.12 + resonance * 12.0,
            dc: resonance.powf(2.0) / 8.0,
            off_axis: axis.powf(3.0),
            gain: gain.powf(2.0),
        }
    }
}

#[derive(Default)]
struct Channel {
    inputs: [f64; 3],
    pre: [f64; 2],
    post: [f64; 2],
    output: f64,
    cabinet: Cabinet,
    envelope: sag::Envelope<10>,
    bass: [[f64; 2]; 2],
    differences: [f64; 2],
    previous_difference: f64,
    phase: usize,
}

impl Channel {
    fn midpoint(&mut self, input: f64) -> f64 {
        let [last, second, third] = self.inputs;
        self.inputs = [input, last, second];
        (input + last + (-second + third) * 0.05) / 2.0
    }

    fn cabinet_response(&mut self, input: f64, settings: &Settings) -> f64 {
        let level = self.envelope.response(input, settings.window, 0.0001, 13.0);
        let amount = level / settings.window as f64 * settings.dynamics;
        let response = self.cabinet.speaker(input, amount, settings.speaker);
        let mix = settings.intensity;
        (input * (1.0 - mix) + response * mix) / (1.0 + mix * 4.0)
    }

    fn head_bump(&mut self, path: usize, sample: f64, settings: &Settings) -> f64 {
        let bass = &mut self.bass[path][self.phase];
        *bass += sample * settings.resonance;
        *bass -= *bass * *bass * *bass * settings.resonance;
        *bass = discharge(*bass, settings.dc);
        if bass.abs() > 100.0 {
            self.bass = [[0.0; 2]; 2];
        }
        let lows = self.bass[path][self.phase] / settings.low_pad;
        sample * (1.0 - settings.off_axis) + lows * settings.off_axis
    }

    fn integrate_difference(&mut self, change: f64) -> f64 {
        self.differences[self.phase] = self.differences[self.phase] * 0.94 + change;
        self.differences[self.phase ^ 1] = self.differences[self.phase ^ 1] * 0.94 - change;
        self.differences[self.phase] * 0.94
    }

    fn process(&mut self, input: f64, settings: &Settings) -> f64 {
        let midpoint = self.midpoint(input);
        let direct = settings.slew.limit(input, &mut self.pre[0]);
        let offset = settings.slew.limit(midpoint, &mut self.pre[1]) - direct;
        let cabinet = self.cabinet_response(direct, settings);
        let full = settings.slew.limit(cabinet, &mut self.post[0]);
        let half = settings.slew.limit(offset + cabinet, &mut self.post[1]);
        let full = self.head_bump(0, full, settings);
        let half = self.head_bump(1, half, settings);

        // Both half-steps feed the same pair of integrators, midpoint first.
        let half_change = self.integrate_difference(half - midpoint);
        let change = self.integrate_difference(full - input);
        self.phase ^= 1;
        let reconstructed = input + (change + half_change + self.previous_difference);
        self.previous_difference = change / 2.0;
        let limited = settings.output_slew.limit(reconstructed, &mut self.output);
        limited / settings.trim * settings.gain
    }
}

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    interpolation: resample::Interpolator,
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(params);
        self.interpolation.configure(math::scale(rate));
        for (l, r) in left.iter_mut().zip(right) {
            if self.interpolation.advance() {
                let input = self.noise.high_gain_input(*l, *r);
                let frame = std::array::from_fn(|i| self.channels[i].process(input[i], &settings));
                self.interpolation.push(frame);
            }
            [*l, *r] = self.noise.output(self.interpolation.frame(), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bass_resonance_keeps_quiet_notes_and_the_normal_discharge() {
        for size in [0., 0.5, 1.] {
            let settings = Settings::new(&[0., 0., 0., size, 1., 1.]);
            for sample in [0.005, -0.005, 0.5, -0.5] {
                let mut ch = Channel::default();
                let output = ch.head_bump(0, sample, &settings);
                let initial = sample * settings.resonance;
                let resonant = initial - initial * initial * initial * settings.resonance;
                // The quiet signal survives even when one full step
                // would exceed its amplitude.
                if sample.abs() < 0.01 {
                    assert!(output * sample > 0.);
                    assert!(ch.bass[0][0].abs() < resonant.abs());
                } else {
                    assert_eq!(ch.bass[0][0], resonant - settings.dc.copysign(sample));
                }
            }
        }
    }

    #[test]
    fn every_speaker_can_reach_its_last_tap() {
        for speaker in SPEAKERS {
            let mut history = Cabinet::default();
            let mut impulse = 1.0;
            // Exercise a switch from the shortest model to a longer one.
            for _ in 0..speaker.len() {
                history.speaker(impulse, 0.0, cabinets::BASS_AMP);
                impulse = 0.0;
            }
            let final_tap = speaker[speaker.len() - 1];
            assert_eq!(history.speaker(0.0, 0.5, speaker), final_tap.gain(0.5));
            assert_eq!(history.speaker(0.0, 0.5, speaker), 0.0);
        }
    }
}
