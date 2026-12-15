//! StereoChorus · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, buffer, math, noise, resample};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "StereoChorus",
    "rsschs",
    &[Parameter::new("Speed", 0.0), Parameter::new("Depth", 0.0)],
);

#[derive(Debug)]
struct State {
    p_l: Box<[i32]>,
    p_r: Box<[i32]>,
    sweep_l: f64,
    sweep_r: f64,
    gcount: i32,
    air_prev_l: f64,
    air_even_l: f64,
    air_odd_l: f64,
    air_factor_l: f64,
    air_prev_r: f64,
    air_even_r: f64,
    air_odd_r: f64,
    air_factor_r: f64,
    flip: bool,
    interpolation: resample::Interpolator,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        let mut state = Self {
            p_l: buffer(old.as_deref_mut().map(|s| &mut s.p_l), 0, 65536),
            p_r: buffer(old.map(|s| &mut s.p_r), 0, 65536),
            sweep_l: 0.0,
            sweep_r: std::f64::consts::PI,
            gcount: 0,
            air_prev_l: 0.0,
            air_even_l: 0.0,
            air_odd_l: 0.0,
            air_factor_l: 0.0,
            air_prev_r: 0.0,
            air_even_r: 0.0,
            air_odd_r: 0.0,
            air_factor_r: 0.0,
            flip: false,
            interpolation: resample::Interpolator::default(),
            noise: noise::Stereo::default(),
        };
        state.sweep_l = std::f64::consts::PI / 2.7;
        state.flip = false;
        state
    }
}

fn delay(history: &mut [i32], cursor: usize, input: f64, depth: f64, sweep: f64) -> f64 {
    let sample = (input * 8388352.0) as i32;
    history[cursor] = sample;
    history[cursor + 32760] = sample;
    let offset = depth + depth * sweep.sin();
    let start = cursor + offset.floor() as usize;
    let fraction = offset - offset.floor();

    // The air stage can drive adjacent taps to opposite i32 limits.
    // Widen before subtracting and keep the per-tap integer truncation.
    let a = i64::from(history[start]);
    let b = i64::from(history[start + 1]);
    let c = i64::from(history[start + 2]);
    let weighted = (a as f64 * (1.0 - fraction)) as i64 + b + (c as f64 * fraction) as i64;
    let correction = ((a - b) - (b - c)) / 50;
    (weighted - correction) as f64 / 16776704.0
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_speed, control_depth] = params;
        let overallscale = math::scale(sample_rate);
        self.interpolation.configure(overallscale);
        let speed = f64::powf(0.32 + f64::from(control_speed / 6.0f32), 10.0);
        let depth: f64 = f64::from(control_depth / 60.0f32) / speed;
        let tupi: f64 = std::f64::consts::PI * 2.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if self.interpolation.advance() {
                self.air_factor_l = self.air_prev_l - input_sample_l;
                if self.flip {
                    self.air_even_l += self.air_factor_l;
                    self.air_odd_l -= self.air_factor_l;
                    self.air_factor_l = self.air_even_l;
                } else {
                    self.air_odd_l += self.air_factor_l;
                    self.air_even_l -= self.air_factor_l;
                    self.air_factor_l = self.air_odd_l;
                }
                self.air_odd_l =
                    (self.air_odd_l - (self.air_odd_l - self.air_even_l) / 256.0) / 1.0001;
                self.air_even_l =
                    (self.air_even_l - (self.air_even_l - self.air_odd_l) / 256.0) / 1.0001;
                self.air_prev_l = input_sample_l;
                input_sample_l += self.air_factor_l;
                self.air_factor_r = self.air_prev_r - input_sample_r;
                if self.flip {
                    self.air_even_r += self.air_factor_r;
                    self.air_odd_r -= self.air_factor_r;
                    self.air_factor_r = self.air_even_r;
                } else {
                    self.air_odd_r += self.air_factor_r;
                    self.air_even_r -= self.air_factor_r;
                    self.air_factor_r = self.air_odd_r;
                }
                self.air_odd_r =
                    (self.air_odd_r - (self.air_odd_r - self.air_even_r) / 256.0) / 1.0001;
                self.air_even_r =
                    (self.air_even_r - (self.air_even_r - self.air_odd_r) / 256.0) / 1.0001;
                self.air_prev_r = input_sample_r;
                input_sample_r += self.air_factor_r;
                self.flip = !self.flip;
                if self.gcount < 1 || self.gcount > 32760 {
                    self.gcount = 32760;
                }
                let cursor = self.gcount as usize;
                input_sample_l = delay(&mut self.p_l, cursor, input_sample_l, depth, self.sweep_l);
                input_sample_r = delay(&mut self.p_r, cursor, input_sample_r, depth, self.sweep_r);
                self.sweep_l += speed;
                self.sweep_r += speed;
                if self.sweep_l > tupi {
                    self.sweep_l -= tupi;
                }
                if self.sweep_r > tupi {
                    self.sweep_r -= tupi;
                }
                self.gcount -= 1;
                self.interpolation.push([input_sample_l, input_sample_r]);
            }
            [input_sample_l, input_sample_r] = self.interpolation.frame();
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}

#[test]
fn extreme_taps_do_not_wrap_the_curvature_correction() {
    let mut history = vec![0; 65536];
    // A one-sample offset reads these taps. Both differences and the
    // curvature exceed i32, even though the two weighted taps nearly cancel.
    history[1..=3].copy_from_slice(&[i32::MAX, i32::MIN, i32::MAX]);
    let corrected = delay(&mut history, 0, 0.0, 1.0, 0.0);
    assert_eq!(corrected, -171_798_692.0 / 16776704.0);
}
