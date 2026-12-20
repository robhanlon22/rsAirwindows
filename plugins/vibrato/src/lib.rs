//! Vibrato · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::{emphasis, modulation},
    math, noise,
    ramp::{Continuous, Crossfade},
};

airwindows_dsp::plugin!(stereo, Continuous<State, 5,0b11100>, metadata::METADATA);

#[derive(Debug)]
struct State {
    // At minimum speed and full depth the design tap reaches 8002.
    line: modulation::ModulatedDelay<34_848>,
    depth: Crossfade<f64>,
    bank: [airwindows_dsp::delay::TapBank<1, 3>; 2],
    sweep: f64,
    sweep_b: f64,
    emphasis: emphasis::Filter,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            line: Default::default(),
            depth: Crossfade::default(),
            bank: Default::default(),
            sweep: std::f64::consts::FRAC_PI_2,
            sweep_b: std::f64::consts::FRAC_PI_2,
            emphasis: Default::default(),
            noise: noise::Stereo::default(),
        }
    }
}

impl State {
    fn advance(&mut self, speed: f64, fm_speed: f64, excursion: f64, phase: f64) {
        use std::f64::consts::TAU;
        self.sweep += speed + excursion * (self.sweep_b + phase).sin();
        self.sweep_b += fm_speed;
        if self.sweep > TAU {
            self.sweep -= TAU;
        }
        if self.sweep < 0.0 {
            self.sweep += TAU;
        }
        if self.sweep_b > TAU {
            self.sweep_b -= TAU;
        }
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.line.reset();
        self.depth = Crossfade::default();
        self.sweep = std::f64::consts::FRAC_PI_2;
        self.sweep_b = std::f64::consts::FRAC_PI_2;
        self.emphasis = Default::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [speed, depth, mod_speed, mod_depth, mix] = params.map(f64::from);
        let speed = (0.1 + speed).powf(6.0);
        let depth = depth.powf(3.0) / speed.sqrt() * 4.0;
        let mod_speed = (0.1 + mod_speed).powf(6.0);
        let mod_depth = mod_depth.powf(3.0) / mod_speed.sqrt();
        let scale = math::scale(rate);
        let grid = airwindows_dsp::delay::DelayGrid::new(rate);
        let tone = emphasis::Tuning::new(rate);
        // The design adds a sampled sine to the main phase. Integrate
        // its fractional interval so the sum still agrees on each design
        // tick, even when the FM rate is close to Nyquist.
        let step = mod_speed / scale;
        let phase = (step - mod_speed) * 0.5;
        let excursion = mod_speed * mod_depth * ((0.5 * step).sin() / (0.5 * mod_speed).sin());
        let wet = mix * 2.0 - 1.0;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            self.line.record(self.emphasis.process(dry, &tone));
            let swing = self.sweep.sin();
            let output = self
                .depth
                .render_with(depth, rate, &mut self.bank, |d, bank| {
                    self.line
                        .tap_on(d + d * swing, &grid, bank)
                        .map(|x| x * 0.5)
                });
            self.advance(speed / scale, step, excursion, phase);
            let frame = if wet != 1.0 {
                std::array::from_fn(|ch| output[ch] * wet + dry[ch] * (1.0 - wet.abs()))
            } else {
                output
            };
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn both_oscillators_reach_the_same_phase_after_ten_ms() {
    for controls in [[0., 1., 0., 1., 1.], [0.4, 0.6, 0.58, 0.8, 1.], [1.; 5]] {
        let phases = |frames: usize| {
            let mut state = State::default();
            state.render(
                Precision::Double,
                frames as f64 * 100.,
                &controls,
                &mut vec![0.; frames],
                &mut vec![0.; frames],
            );
            [state.sweep, state.sweep_b]
        };
        let expected = phases(441);
        for n in [480, 882, 960, 1323, 1764, 1920] {
            for (a, b) in phases(n).into_iter().zip(expected) {
                assert!((a - b).abs() < 1e-9, "after {n} frames, {a} vs {b}");
            }
        }
    }
}
