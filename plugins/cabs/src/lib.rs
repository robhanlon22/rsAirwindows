//! Cabs · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    bass::resonance::discharge,
    convolution::{Tap, cabinets},
    math, noise, resample, sag,
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

const SPEAKERS: [&[Tap]; 6] = [
    cabinets::HP_STACK,
    cabinets::VINTAGE,
    cabinets::BOUTIQUE,
    cabinets::LARGE_COMBO,
    cabinets::SMALL_COMBO,
    cabinets::BASS_AMP,
];

const MAX_TAPS: usize = cabinets::LARGE_COMBO.len();

// Store the 87 stereo frames in delay order. The tap coefficients are
// shared, but each side uses its own level and summation order.
struct Cabinet {
    samples: [[f64; 2]; 2 * MAX_TAPS],
    newest: usize,
}

impl Default for Cabinet {
    fn default() -> Self {
        Self {
            samples: [[0.; 2]; 2 * MAX_TAPS],
            newest: 0,
        }
    }
}

impl Cabinet {
    fn convolve(&mut self, input: [f64; 2], level: [f64; 2], response: &[Tap]) -> [f64; 2] {
        debug_assert!(response.len() <= MAX_TAPS);
        let mut output = [0.0; 2];
        for (&[left, right], &tap) in self.samples[self.newest..].iter().zip(response) {
            output[0] += left * tap.gain(level[0]);
            output[1] += right * tap.gain(level[1]);
        }
        // Mirror the input so the next set of taps stays contiguous across wrap.
        self.newest = self.newest.checked_sub(1).unwrap_or(MAX_TAPS - 1);
        self.samples[self.newest] = input;
        self.samples[self.newest + MAX_TAPS] = input;
        output
    }
}

struct Drive {
    midpoint: f64,
    direct: f64,
    offset: f64,
    level: f64,
}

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
            // Keep recording the input at zero Intense. A model switch
            // can use any of those samples on the next frame.
            speaker: if intensity == 0.0 {
                &[]
            } else {
                SPEAKERS[MODES.index(params[0])]
            },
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
    envelope: sag::Envelope<10>,
    bass: [[f64; 2]; 2],
    previous_change: f64,
    phase: usize,
}

impl Channel {
    fn midpoint(&mut self, input: f64) -> f64 {
        let [last, second, third] = self.inputs;
        self.inputs = [input, last, second];
        (input + last + (-second + third) * 0.05) / 2.0
    }

    fn drive(&mut self, input: f64, settings: &Settings) -> Drive {
        let midpoint = self.midpoint(input);
        let direct = settings.slew.limit(input, &mut self.pre[0]);
        let offset = settings.slew.limit(midpoint, &mut self.pre[1]) - direct;
        let level = self.envelope.response(direct, settings.window, 0.0001, 13.);
        Drive {
            midpoint,
            direct,
            offset,
            level: level / settings.window as f64 * settings.dynamics,
        }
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

    fn reconstruct(&mut self, input: f64, midpoint: f64, full: f64, half: f64) -> f64 {
        // The two integrators were exact negatives. The phase flips
        // once per pair, so the midpoint starts with the previous
        // full-step correction negated. Keep the two roundings separate.
        let half_change = ((half - midpoint) - self.previous_change) * 0.94;
        let change = (half_change + (full - input)) * 0.94;
        let sample = input + (change + half_change + self.previous_change / 2.0);
        self.previous_change = change;
        sample
    }

    fn output(&mut self, input: f64, drive: &Drive, response: f64, settings: &Settings) -> f64 {
        let Drive {
            direct,
            midpoint,
            offset,
            ..
        } = *drive;
        let mix = settings.intensity;
        let cabinet = (direct * (1. - mix) + response * mix) / (1. + mix * 4.);
        let full = settings.slew.limit(cabinet, &mut self.post[0]);
        let half = settings.slew.limit(offset + cabinet, &mut self.post[1]);
        let full = self.head_bump(0, full, settings);
        let half = self.head_bump(1, half, settings);

        self.phase ^= 1;
        let reconstructed = self.reconstruct(input, midpoint, full, half);
        let limited = settings.output_slew.limit(reconstructed, &mut self.output);
        limited / settings.trim * settings.gain
    }
}

#[derive(Default)]
struct State {
    window: usize,
    channels: [Channel; 2],
    cabinet: Cabinet,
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
        if self.window != settings.window && self.interpolation.updates(left.len()).has_tick() {
            for channel in &mut self.channels {
                channel.envelope.resize(self.window, settings.window);
            }
            self.window = settings.window;
        }
        for (l, r) in left.iter_mut().zip(right) {
            if self.interpolation.advance() {
                let input = self.noise.high_gain_input(*l, *r);
                let drive: [Drive; 2] =
                    std::array::from_fn(|i| self.channels[i].drive(input[i], &settings));
                let response = self.cabinet.convolve(
                    drive.each_ref().map(|d| d.direct),
                    drive.each_ref().map(|d| d.level),
                    settings.speaker,
                );
                let frame = std::array::from_fn(|i| {
                    self.channels[i].output(input[i], &drive[i], response[i], &settings)
                });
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
    fn bass_discharge_preserves_quiet_sample_polarity_and_full_level_decay() {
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
    fn zero_intensity_still_records_the_longest_response() {
        let muted = Settings::new(&[1., 0., 0., 0., 0., 1.]);
        assert!(muted.speaker.is_empty());
        let mut cab = Cabinet::default();
        let active = cabinets::LARGE_COMBO;
        let level = [0.25, 0.75];
        for _ in 0..3 {
            for i in 0..MAX_TAPS {
                let frame = if i == 0 { [0.5, -0.25] } else { [0.; 2] };
                assert_eq!(cab.convolve(frame, level, muted.speaker), [0.; 2]);
            }
            let last = active[MAX_TAPS - 1];
            assert_eq!(
                cab.convolve([0.; 2], level, active),
                [0.5 * last.gain(level[0]), -0.25 * last.gain(level[1])]
            );
        }
    }

    #[test]
    fn a_single_correction_matches_the_two_alternating_integrators() {
        let mut channel = Channel::default();
        let mut states = [0.; 2];
        let mut previous = 0.;
        let mut seed = 1234567u32;
        let mut sample = || {
            noise::xorshift(&mut seed);
            f64::from(seed) / f64::from(u32::MAX) - 0.5
        };
        for i in 0..10_000 {
            let [input, midpoint, full, half] = std::array::from_fn(|_| sample());
            let phase = i % 2;
            let mut step = |difference| {
                states[phase] = states[phase] * 0.94 + difference;
                states[phase ^ 1] = states[phase ^ 1] * 0.94 - difference;
                states[phase] * 0.94
            };
            let half_change = step(half - midpoint);
            let change = step(full - input);
            let expected = input + (change + half_change + previous);
            previous = change / 2.;
            assert_eq!(channel.reconstruct(input, midpoint, full, half), expected);
        }
    }

    #[test]
    fn every_speaker_can_reach_its_last_tap() {
        for speaker in SPEAKERS {
            let mut history = Cabinet::default();
            let mut impulse = 1.0;
            // Exercise a switch from the shortest model to a longer one.
            for _ in 0..speaker.len() {
                history.convolve([impulse; 2], [0.; 2], cabinets::BASS_AMP);
                impulse = 0.0;
            }
            let final_tap = speaker[speaker.len() - 1];
            assert_eq!(
                history.convolve([0.; 2], [0.5; 2], speaker),
                [final_tap.gain(0.5); 2]
            );
            assert_eq!(history.convolve([0.; 2], [0.5; 2], speaker), [0.; 2]);
        }
    }
}
