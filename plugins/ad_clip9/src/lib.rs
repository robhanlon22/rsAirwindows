//! ADClip9 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Precision,
    clip::{
        Lookahead, SlewLimits,
        clock::{Clock, PHASES, STEPS},
    },
    noise,
    ramp::{Batched, Crossfade, Segment, Segments},
};
use metadata::MODES;

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Batched<State>, 5, 0b1111>,
    metadata::METADATA
);

#[derive(Clone, Copy)]
struct Clipper {
    phases: [Stereo; PHASES],
    tick: usize,
    pending: Option<Output>,
    source: [Option<([f64; 2], f64)>; 5],
    cursor: usize,
}

impl Default for Clipper {
    fn default() -> Self {
        Self {
            phases: [Stereo::default(); PHASES],
            tick: 0,
            pending: None,
            source: [None; 5],
            cursor: 0,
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

type Stereo = [Lookahead; 2];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Mode {
    Boost,
    Match,
    ClipOnly,
}

fn gain(control: f32) -> f64 {
    10.0_f64.powf(f64::from(control) * 18.0 / 20.0)
}

fn limits([_, _, noise, ceiling, _]: [f32; 5]) -> SlewLimits {
    let threshold = 1.0 - (1.0 - f64::from(noise)).powf(2.0);
    SlewLimits {
        threshold,
        ceiling: 1.0 - (1.0 - f64::from(ceiling)).powf(2.0),
        variation: 1.0 - threshold,
        spacing: 1,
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
            clip.source.fill(None);
            clip.cursor = 0;
        }
    }
}

impl Segments<5> for State {
    fn reset(&mut self) {
        self.clock.reset();
        self.clear_clips();
        self.fade = Default::default();
        self.noise = Default::default();
    }

    fn process<'a>(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        segments: impl ExactSizeIterator<Item = Segment<'a, 5>>,
    ) {
        // Match ClipOnly3's lift without exceeding it at zero Noise.
        const EDGE: SlewLimits = SlewLimits::clip_only3(1);
        const MAX_LIFT: f64 = EDGE.ceiling / EDGE.threshold;
        if self.clock.prepare(sample_rate) {
            self.clear_clips();
        }
        let receive = self.clock.receive();
        let pad = self.clock.pad();
        let phases = self.clock.phases();
        let interval = phases.div_ceil(self.clock.steps());
        let mut frames = [[0.; 2]; STEPS];
        let mut gains = [None; 2];
        for (params, left, right) in segments {
            let limits = limits(*params);
            let mode = match MODES.index(params[4]) {
                1 => Mode::Match,
                2 => Mode::ClipOnly,
                _ => Mode::Boost,
            };
            for (l, r) in left.iter_mut().zip(right) {
                let input = [*l, *r].map(noise::flush_tiny);
                let visits = self.clock.samples(input, &mut frames);
                [*l, *r] =
                    self.fade
                        .render_with(mode, sample_rate, &mut self.clips, |choice, clips| {
                            // Only compute a drive for an audible monitor.
                            let index = usize::from(choice == Mode::Match);
                            let gain = match gains[index] {
                                Some((control, drive)) if control == params[index] => drive,
                                _ => {
                                    let drive = gain(params[index]);
                                    gains[index] = Some((params[index], drive));
                                    drive
                                }
                            };
                            // Only the exact host sample is returned on a
                            // future visit. Keep its drive and gain once per
                            // frame, independently for each side of the fade.
                            let dry = input.map(|x| x * gain);
                            let (previous_dry, previous_gain) = clips.source[clips.cursor]
                                .replace((dry, gain))
                                .unwrap_or(([0.; 2], gain));
                            clips.cursor += 1;
                            if clips.cursor == interval {
                                clips.cursor = 0;
                            }
                            let mut result = None;
                            for (k, x) in visits.iter().enumerate() {
                                let stereo = &mut clips.phases[clips.tick];
                                clips.tick += 1;
                                if clips.tick == phases {
                                    clips.tick = 0;
                                }
                                let driven = x.map(|v| v * gain);
                                if k != receive {
                                    stereo[0].advance_slew(driven[0], self.noise.left, limits);
                                    stereo[1].advance_slew(driven[1], self.noise.right, limits);
                                    continue;
                                }
                                let seeds = [self.noise.left, self.noise.right];
                                let wet = std::array::from_fn(|ch| {
                                    let peak = previous_dry[ch].abs() * MAX_LIFT;
                                    stereo[ch]
                                        .slew_clip(driven[ch], seeds[ch], limits)
                                        .clamp(-peak, peak)
                                });
                                result = Some(Output {
                                    wet,
                                    dry: previous_dry,
                                    gain: previous_gain,
                                });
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
}

#[test]
fn gain_match_uses_the_exact_host_sample_and_its_drive() {
    for rate in [
        44_100., 44_100.1, 47_952.048, 48_000., 88_200., 96_000., 192_000.,
    ] {
        let mut state = State::default();
        let delay = airwindows_dsp::clip::lookahead_latency(rate) as usize;
        for _ in 0..2 {
            state.reset();
            let mut due = [[0.; 2]; 6];
            for i in 0..256usize {
                let x = ((i % 29) as f64 - 14.) * 0.0001;
                let mut left = [x];
                let mut right = [-0.7 * x];
                let params = [0., (i % 23) as f32 / 22., 1., 1., 0.5];
                let gain = gain(params[1]);
                due[(i + delay) % 6] = [left[0], right[0]].map(|v| v * gain / gain);
                state.process(
                    Precision::Double,
                    rate,
                    std::iter::once((&params, &mut left[..], &mut right[..])),
                );
                assert_eq!([left[0], right[0]], due[i % 6], "rate {rate}, frame {i}");
            }
        }
    }
}
