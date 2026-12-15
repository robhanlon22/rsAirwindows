//! StereoChorus · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, math, noise, propagation::Air, resample,
};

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
    air: [Air; 2],
    flip: bool,
    interpolation: resample::Interpolator,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            p_l: vec![0; 65536].into_boxed_slice(),
            p_r: vec![0; 65536].into_boxed_slice(),
            sweep_l: std::f64::consts::PI / 2.7,
            sweep_r: std::f64::consts::PI,
            gcount: 0,
            air: Default::default(),
            flip: false,
            interpolation: resample::Interpolator::default(),
            noise: noise::Stereo::default(),
        }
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
        self.p_l.fill(0);
        self.p_r.fill(0);
        self.sweep_l = std::f64::consts::PI / 2.7;
        self.sweep_r = std::f64::consts::PI;
        self.gcount = 0;
        self.air = Default::default();
        self.flip = false;
        self.interpolation = resample::Interpolator::default();
        self.noise = noise::Stereo::default();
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
                input_sample_l = self.air[0].process(input_sample_l, self.flip);
                input_sample_r = self.air[1].process(input_sample_r, self.flip);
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
