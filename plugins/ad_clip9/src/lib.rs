//! ADClip9 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    clip::{
        Lookahead, SlewLimits,
        clock::{Clock, PHASES, STEPS},
    },
    noise,
    ramp::Crossfade,
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 5, 0b1111>, metadata::METADATA);

#[derive(Clone, Copy)]
struct Clipper {
    phases: [Stereo; PHASES],
    tick: usize,
    pending: Option<Output>,
}

impl Default for Clipper {
    fn default() -> Self {
        Self {
            phases: [Stereo::default(); PHASES],
            tick: 0,
            pending: None,
        }
    }
}

#[derive(Clone, Copy)]
struct Output {
    wet: [f64; 2],
    dry: [f64; 2],
    gain: f64,
}

impl Output {
    fn monitor(self, mode: Mode) -> [f64; 2] {
        match mode {
            Mode::Boost => self.wet,
            Mode::Match => self.wet.map(|x| x / self.gain),
            Mode::ClipOnly => std::array::from_fn(|ch| (self.wet[ch] - self.dry[ch]) / self.gain),
        }
    }
}

#[derive(Default)]
struct State {
    clips: [Clipper; 2],
    clock: Clock,
    fade: Crossfade<Mode>,
    noise: noise::Stereo,
}

#[derive(Debug, Default, Clone, Copy)]
struct Stereo {
    left: Channel,
    right: Channel,
    previous_gain: Option<f64>,
}

#[derive(Debug, Default, Clone, Copy)]
struct Channel {
    clipper: Lookahead,
    dry: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Mode {
    Boost,
    Match,
    ClipOnly,
}

struct Settings {
    gain: f64,
    matched: f64,
    limits: SlewLimits,
}

impl Settings {
    fn new([boost, match_gain, noise, ceiling, _]: [f32; 5]) -> Self {
        let gain = |x: f32| 10.0_f64.powf(f64::from(x) * 18.0 / 20.0);
        let threshold = 1.0 - (1.0 - f64::from(noise)).powf(2.0);
        let limits = SlewLimits {
            threshold,
            ceiling: 1.0 - (1.0 - f64::from(ceiling)).powf(2.0),
            variation: 1.0 - threshold,
            spacing: 1,
        };
        Self {
            gain: gain(boost),
            matched: gain(match_gain),
            limits,
        }
    }
}

impl Channel {
    fn process(&mut self, input: f64, seed: u32, gain: f64, limits: SlewLimits) -> (f64, f64) {
        // Preserve ClipOnly3's threshold-to-ceiling transition. Even
        // at zero Noise, limit that lift relative to the driven sample.
        const EDGE: SlewLimits = SlewLimits::clip_only3(1);
        const MAX_LIFT: f64 = EDGE.ceiling / EDGE.threshold;
        let driven = input * gain;
        let previous_dry = std::mem::replace(&mut self.dry, driven);
        let peak = previous_dry.abs() * MAX_LIFT;
        let wet = self
            .clipper
            .slew_clip(driven, seed, limits)
            .clamp(-peak, peak);
        (wet, previous_dry)
    }
}

impl State {
    fn clear_clips(&mut self) {
        // Only the selected phases can run. A change of spacing clears
        // the newly selected range before either monitor can read it.
        for clip in &mut self.clips {
            clip.phases[..self.clock.phases()].fill(Stereo::default());
            clip.tick = 0;
            clip.pending = None;
        }
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.clock.reset();
        self.clear_clips();
        self.fade = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if self.clock.prepare(sample_rate) {
            self.clear_clips();
        }
        let settings = Settings::new(*params);
        let mode = match MODES.index(params[4]) {
            1 => Mode::Match,
            2 => Mode::ClipOnly,
            _ => Mode::Boost,
        };
        let receive = self.clock.receive();
        let pad = self.clock.pad();
        let phases = self.clock.phases();
        let mut frames = [[0.; 2]; STEPS];
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r].map(noise::flush_tiny);
            let visits = self.clock.samples(input, &mut frames);
            [*l, *r] =
                self.fade
                    .render_with(mode, sample_rate, &mut self.clips, |choice, clips| {
                        let gain = if choice == Mode::Match {
                            settings.matched
                        } else {
                            settings.gain
                        };
                        let mut result = None;
                        for (k, x) in visits.iter().enumerate() {
                            let stereo = &mut clips.phases[clips.tick];
                            clips.tick += 1;
                            if clips.tick == phases {
                                clips.tick = 0;
                            }
                            // Match and Clip Only must use the gain that drove
                            // the sample leaving this particular phase.
                            let previous = stereo.previous_gain.replace(gain).unwrap_or(gain);
                            let (l, dry_l) =
                                stereo
                                    .left
                                    .process(x[0], self.noise.left, gain, settings.limits);
                            let (r, dry_r) =
                                stereo
                                    .right
                                    .process(x[1], self.noise.right, gain, settings.limits);
                            if k == receive {
                                result = Some(Output {
                                    wet: [l, r],
                                    dry: [dry_l, dry_r],
                                    gain: previous,
                                });
                            }
                        }
                        // Pad audio, never the live monitor switch, at
                        // rates just above a whole lookahead period.
                        if pad {
                            std::mem::swap(&mut clips.pending, &mut result);
                        }
                        result.map_or([0.; 2], |frame| frame.monitor(choice))
                    });
            self.noise.advance_decorrelated();
        }
    }
}
