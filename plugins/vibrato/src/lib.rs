//! Vibrato · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Precision,
    delay::{emphasis, modulation},
    math, noise,
    ramp::{self, Crossfade, Retraced},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = Retraced<ramp::Batched<State>, 5, 0b11100>;

#[derive(Clone, Debug)]
struct Voice {
    bank: airwindows_dsp::delay::TapBank<1, 4>,
    phase: f64,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            bank: Default::default(),
            phase: std::f64::consts::FRAC_PI_2,
        }
    }
}

#[derive(Debug)]
struct State {
    grid: airwindows_dsp::delay::DelayGrid,
    tone: emphasis::Tuning,
    // At minimum speed and full depth the design tap reaches 8003.
    line: modulation::ModulatedDelay<34_848>,
    motion: Crossfade<(f64, f64)>,
    voices: [Voice; 2],
    sweep_b: f64,
    emphasis: emphasis::Filter,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            grid: Default::default(),
            tone: emphasis::Tuning::new(airwindows_dsp::delay::ALIGNMENT_HZ),
            line: Default::default(),
            motion: Default::default(),
            voices: Default::default(),
            sweep_b: std::f64::consts::FRAC_PI_2,
            emphasis: Default::default(),
            noise: noise::Stereo::default(),
        }
    }
}

fn advance(phase: &mut f64, step: f64) {
    use std::f64::consts::TAU;
    *phase += step;
    if *phase > TAU {
        *phase -= TAU;
    } else if *phase < 0. {
        *phase += TAU;
    }
}

impl ramp::Segments<5> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            grid: Default::default(),
            tone: emphasis::Tuning::new(airwindows_dsp::delay::ALIGNMENT_HZ),

            line: modulation::ModulatedDelay::prepared(c),
            motion: Default::default(),
            voices: Default::default(),
            sweep_b: std::f64::consts::FRAC_PI_2,
            emphasis: Default::default(),
            noise: noise::Stereo::default(),
        }
    }
    fn reset(&mut self) {
        self.line.reset();
        self.motion = Default::default();
        for voice in &mut self.voices {
            voice.phase = std::f64::consts::FRAC_PI_2;
        }
        self.sweep_b = std::f64::consts::FRAC_PI_2;
        self.emphasis = Default::default();
        self.noise = noise::Stereo::default();
    }

    fn process<'a>(
        &mut self,
        precision: Precision,
        rate: f64,
        segments: impl ExactSizeIterator<Item = ramp::Segment<'a, 5>>,
    ) {
        let scale = math::scale(rate);
        if self.grid.rate() != rate {
            self.grid = airwindows_dsp::delay::DelayGrid::new(rate);
            self.tone = emphasis::Tuning::new(rate);
        }
        let grid = &self.grid;
        // Only the FM and mix controls are ramped within a segment run.
        let mut segments = segments.peekable();
        let Some((first, _, _)) = segments.peek() else {
            return;
        };
        let [speed, depth, ..] = first.map(f64::from);
        let speed = (0.1 + speed).powf(6.0);
        let depth = depth.powf(3.0) / speed.sqrt() * 4.0;
        for (params, left, right) in segments {
            let [_, _, mod_speed, mod_depth, mix] = params.map(f64::from);
            let mod_speed = (0.1 + mod_speed).powf(6.0);
            let mod_depth = mod_depth.powf(3.0) / mod_speed.sqrt();
            // The design adds a sampled sine to the main phase. Integrate
            // its fractional interval so the sum still agrees on each design
            // tick, even when the FM rate is close to Nyquist.
            let step = mod_speed / scale;
            let phase = (step - mod_speed) * 0.5;
            let excursion = mod_speed * mod_depth * ((0.5 * step).sin() / (0.5 * mod_speed).sin());
            let wet = mix * 2.0 - 1.0;
            for (l, r) in left.iter_mut().zip(right) {
                let dry = self.noise.input(*l, *r);
                self.line.record(self.emphasis.process(dry, &self.tone));
                // Speed also changes the maximum delay. Advancing the old
                // head at the new speed can move it thousands of samples
                // before its depth has faded. Run each trajectory separately.
                let fm = excursion * (self.sweep_b + phase).sin();
                let output = self.motion.render_with(
                    (depth, speed),
                    rate,
                    &mut self.voices,
                    |(d, s), voice| {
                        let swing = voice.phase.sin();
                        advance(&mut voice.phase, s / scale + fm);
                        self.line
                            .tap_on(d + d * swing, grid, &mut voice.bank)
                            .map(|x| x * 0.5)
                    },
                );
                advance(&mut self.sweep_b, step);
                let frame = if wet != 1.0 {
                    std::array::from_fn(|ch| output[ch] * wet + dry[ch] * (1.0 - wet.abs()))
                } else {
                    output
                };
                [*l, *r] = self.noise.output(frame, precision);
            }
        }
    }
}

#[test]
fn both_oscillators_reach_the_same_phase_after_ten_ms() {
    for controls in [[0., 1., 0., 1., 1.], [0.4, 0.6, 0.58, 0.8, 1.], [1.; 5]] {
        let phases = |frames: usize| {
            let mut state = State::default();
            let mut l = vec![0.; frames];
            let mut r = vec![0.; frames];
            ramp::Segments::process(
                &mut state,
                Precision::Double,
                frames as f64 * 100.,
                std::iter::once((&controls, l.as_mut_slice(), r.as_mut_slice())),
            );
            [state.voices[0].phase, state.sweep_b]
        };
        let expected = phases(441);
        for n in [480, 882, 960, 1323, 1764, 1920] {
            for (a, b) in phases(n).into_iter().zip(expected) {
                assert!((a - b).abs() < 1e-9, "after {n} frames, {a} vs {b}");
            }
        }
    }
}
