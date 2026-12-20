//! Cabs · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    bass::resonance::discharge,
    convolution::{StereoHistory, Tap, cabinets},
    noise, ramp, resample, sag,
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

type Cabinet = StereoHistory<MAX_TAPS>;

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
    intensity: f64,
    dynamics: f64,
    window: f64,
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
    // A model change shares the recording with its predecessor.
    // Continue recording even if the return is muted.
    fn response(&self, model: usize) -> &'static [Tap] {
        if self.intensity == 0. {
            &[]
        } else {
            SPEAKERS[model]
        }
    }

    fn new([intensity, loudness, size, axis, gain]: [f64; 5]) -> Self {
        let slew = Slew::new((1.0 - loudness).powf(5.0) + 0.021);
        let output_slew = Slew::new(slew.fall.sqrt());
        let resonance = 0.0298 + (1.0 - size) / 8.0;
        Self {
            intensity: intensity.powf(4.0),
            dynamics: 5.0 * intensity.powf(2.0) * loudness.powf(2.0),
            window: 4. + airwindows_dsp::stages::floor_depth(size * 5.),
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
        let level = self
            .envelope
            .response_at(direct, settings.window, 0.0001, 13.);
        Drive {
            midpoint,
            direct,
            offset,
            level: level / settings.window * settings.dynamics,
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
    band: airwindows_dsp::biquad::Stereo,
    previous: Option<([f64; 5], Settings)>,
    clock: resample::Parallel<[f32; 6]>,
    mode: ramp::Crossfade<usize>,
    levels: ramp::Levels<4>,
    size: ramp::Level,
    quiet: usize,
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            window: Default::default(),
            channels: Default::default(),
            cabinet: Default::default(),
            band: Default::default(),
            previous: Default::default(),
            clock: airwindows_dsp::resample::Parallel::prepared(c),
            mode: Default::default(),
            levels: Default::default(),
            size: Default::default(),
            quiet: Default::default(),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.window = 0;
        self.channels = Default::default();
        self.cabinet = Default::default();
        self.band = Default::default();
        self.previous = None;
        self.clock.reset();
        self.mode = Default::default();
        self.levels = Default::default();
        self.size = Default::default();
        self.quiet = 0;
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.clock.configure(rate);
        // The alternating correction emphasizes energy just below the
        // internal Nyquist frequency. Roll off there before reconstruction
        // so the two images cannot reinforce at the original rate.
        self.band.tune_lowpass(
            21300. / resample::WetClock::BASE,
            std::f64::consts::FRAC_1_SQRT_2,
        );
        for (l, r) in left.iter_mut().zip(right) {
            let sample = self.noise.high_gain_input(*l, *r);
            if let Some((input, controls)) = self.clock.capture(sample, [0.; 2], *params) {
                let [_, intense, loud, size, axis, output] = controls.map(f64::from);
                // After the last cabinet tap has cleared, use the
                // requested detector window on the first new attack.
                // An unrelated gain edit must not restart this ramp.
                if self.quiet >= MAX_TAPS {
                    self.size = Default::default();
                }
                self.quiet = if input[0].abs().max(input[1].abs()) < 1e-8 {
                    self.quiet.saturating_add(1)
                } else {
                    0
                };
                let size = self.size.follow(size, resample::WetClock::BASE);
                let [intense, loud, axis, output] = self
                    .levels
                    .follow([intense, loud, axis, output], resample::WetClock::BASE);
                let targets = [intense, loud, size, axis, output];
                if self
                    .previous
                    .as_ref()
                    .is_none_or(|(old, _)| *old != targets)
                {
                    self.previous = Some((targets, Settings::new(targets)));
                }
                let (_, settings) = self.previous.as_ref().expect("initialized cabinet");
                let window = settings.window as usize;
                if self.window != window {
                    for channel in &mut self.channels {
                        channel.envelope.resize(self.window, window);
                    }
                    self.window = window;
                }
                let drive: [Drive; 2] =
                    std::array::from_fn(|i| self.channels[i].drive(input[i], settings));
                let level = drive.each_ref().map(|d| d.level);
                let response = self.mode.render(
                    MODES.index(controls[0]),
                    resample::WetClock::BASE,
                    |model| self.cabinet.response(level, settings.response(model)),
                );
                self.cabinet.record(drive.each_ref().map(|d| d.direct));
                let frame = std::array::from_fn(|i| {
                    self.channels[i].output(input[i], &drive[i], response[i], settings)
                });
                self.clock.push(self.band.frame(frame));
            }
            [*l, *r] = self.noise.output(self.clock.frame().0, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bass_discharge_preserves_quiet_sample_polarity_and_full_level_decay() {
        for size in [0., 0.5, 1.] {
            let settings = Settings::new([0., 0., size, 1., 1.]);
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
        let muted = Settings::new([0., 0., 0., 0., 1.]);
        assert!(muted.response(5).is_empty());
        let mut cab = Cabinet::default();
        let active = cabinets::LARGE_COMBO;
        let level = [0.25, 0.75];
        for _ in 0..3 {
            for i in 0..MAX_TAPS {
                let frame = if i == 0 { [0.5, -0.25] } else { [0.; 2] };
                assert_eq!(cab.convolve(frame, level, muted.response(5)), [0.; 2]);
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
