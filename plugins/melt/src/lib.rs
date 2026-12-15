//! Melt · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Melt",
    "rsmelt",
    &[
        Parameter::new("Depth", 0.25),
        Parameter::new("Range", 0.75),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    d_l: Box<[f32]>,
    d_r: Box<[f32]>,
    combine_l: f32,
    combine_r: f32,
    scalefactor_l: f32,
    scalefactor_r: f32,
    min_tap: [i32; 30],
    max_tap: [i32; 30],
    position: [i32; 30],
    step_tap: [i32; 30],
    step_count: i32,
    slow_count: i32,
    gcount: i32,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            d_l: vec![0.0; 32002].into_boxed_slice(),
            d_r: vec![0.0; 32002].into_boxed_slice(),
            combine_l: 0.0f32,
            combine_r: 0.0f32,
            scalefactor_l: 0.999f32,
            scalefactor_r: 0.999f32,
            min_tap: [0; 30],
            max_tap: [0; 30],
            position: [1; 30],
            step_tap: [1; 30],
            step_count: 0,
            slow_count: 0,
            gcount: 0,
            noise: noise::Stereo::default(),
        }
    }
}
impl State {
    fn tune(&mut self, depth: f64, range: f64) {
        const RATIOS: [f64; 30] = [
            2.0, 3.0, 5.0, 7.0, 11.0, 13.0, 17.0, 19.0, 23.0, 29.0, 31.0, 37.0, 41.0, 43.0, 47.0,
            53.0, 59.0, 61.0, 67.0, 71.0, 73.0, 79.0, 83.0, 89.0, 97.0, 101.0, 103.0, 107.0, 109.0,
            113.0,
        ];
        let max = range * 139.5 + 2.0;
        let min = max * (1.0 - depth);
        for (i, ratio) in RATIOS.into_iter().enumerate() {
            self.min_tap[i] = (ratio * min).floor() as i32;
            self.max_tap[i] = (ratio * max).floor() as i32;
        }
    }

    fn advance(&mut self, rate: f64) {
        if f64::from(self.slow_count) > rate {
            self.slow_count = 0;
            self.step_count = (self.step_count + 1) % 30;
            let i = self.step_count as usize;
            self.position[i] += self.step_tap[i];
            if self.position[i] < self.min_tap[i] {
                self.position[i] = self.min_tap[i];
                self.step_tap[i] = 1;
            }
            if self.position[i] > self.max_tap[i] {
                self.position[i] = self.max_tap[i];
                self.step_tap[i] = -1;
            }
        }
        self.slow_count += 1;
    }
}

fn combine(line: &[f32], positions: &[i32], scale: &mut f32, sum: &mut f32) -> f64 {
    *scale = (f64::from(*scale) * 0.9999) as f32;
    *scale = (f64::from(*scale) + (100.0 - f64::from(*sum).abs()) * 1e-06) as f32;
    for pair in positions.chunks_exact(2).rev() {
        *sum *= *scale;
        *sum -= line[pair[1] as usize];
        *sum += line[pair[0] as usize];
    }
    f64::from(*sum)
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.d_l.fill(0.0);
        self.d_r.fill(0.0);
        self.combine_l = 0.0f32;
        self.combine_r = 0.0f32;
        self.scalefactor_l = 0.999f32;
        self.scalefactor_r = 0.999f32;
        self.min_tap = [0; 30];
        self.max_tap = [0; 30];
        self.position = [1; 30];
        self.step_tap = [1; 30];
        self.step_count = 0;
        self.slow_count = 0;
        self.gcount = 0;
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_depth,
            control_range,
            control_output,
            control_dry_wet,
        ] = params;
        let rate_val: f64 = 1.0 / (f64::powf(f64::from(control_depth), 2.0) + 0.001);
        let output = f64::from(control_output) * 0.05;
        let wet = f64::from(control_dry_wet);
        let dry: f64 = 1.0 - wet;

        self.tune(f64::from(control_depth), f64::from(control_range));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            self.advance(rate_val);
            if self.gcount < 0 {
                self.gcount = 16000;
            }
            let write = self.gcount as usize;
            let mix = |sample: f64, line: &mut [f32], scale: &mut f32, sum: &mut f32| {
                line[write] = sample as f32;
                line[write + 16000] = sample as f32;
                let result = combine(&line[write..], &self.position, scale, sum);
                let result = if output < 1.0 {
                    result * output
                } else {
                    result
                };
                if wet < 1.0 {
                    sample * dry + result * wet
                } else {
                    result
                }
            };
            let frame = [
                mix(
                    input[0],
                    &mut self.d_l,
                    &mut self.scalefactor_l,
                    &mut self.combine_l,
                ),
                mix(
                    input[1],
                    &mut self.d_r,
                    &mut self.scalefactor_r,
                    &mut self.combine_r,
                ),
            ];
            self.gcount -= 1;
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
