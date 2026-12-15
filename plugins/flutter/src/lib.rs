//! Flutter · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, buffer, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Flutter", "rsflut", &[Parameter::new("Flutter", 0.0)]);

#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    cursor: i32,
    speed: f64,
    sweep: f64,
    target: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            d_l: buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 1002),
            d_r: buffer(old.map(|s| &mut s.d_r), 0.0, 1002),
            cursor: 0,
            speed: 0.5,
            sweep: std::f64::consts::PI,
            target: 0.5,
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<1> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_flutter] = params;
        let overallscale = math::scale(sample_rate);
        let depth = f64::powf(f64::from(control_flutter), 2.0) * overallscale * 70.0;
        let step: f64 = 0.0024 * f64::powf(f64::from(control_flutter), 2.0) / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            if self.cursor < 0 || self.cursor > 999 {
                self.cursor = 999;
            }
            self.d_l[self.cursor as usize] = input_sample_l;
            self.d_r[self.cursor as usize] = input_sample_r;
            let offset = depth + depth * self.speed.powf(2.0) * self.sweep.sin();
            let frame = [
                interpolate(&self.d_l, self.cursor, offset),
                interpolate(&self.d_r, self.cursor, offset),
            ];
            self.advance(step);
            [*left_sample, *right_sample] = self.noise.output(frame, precision);
        }
    }
}

impl State {
    fn advance(&mut self, step: f64) {
        self.speed = self.speed * (1.0 - step) + self.target * step;
        self.sweep += self.speed * step;
        if self.sweep >= std::f64::consts::PI * 2.0 {
            self.sweep -= std::f64::consts::PI;
            self.target = 0.24 + f64::from(self.noise.left) / noise::UINT_MAX * 0.74;
        }
        self.cursor -= 1;
    }
}

fn interpolate(delay: &[f64], cursor: i32, offset: f64) -> f64 {
    let first = (cursor as usize + offset.floor() as usize) % 1000;
    let second = (first + 1) % 1000;
    delay[first] * (1.0 - offset.fract()) + delay[second] * offset.fract()
}
