//! TapeHack · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TapeHack",
    "rsthak",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input, control_output, control_dry_wet] = params;
        let input_gain = f64::from(control_input) * 10.0;
        let output_gain = f64::from(control_output) * 0.9239;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l =
                (input_sample_l * input_gain).clamp(-2.305929007734908, 2.305929007734908);
            let mut addtwo: f64 = input_sample_l * input_sample_l;
            let mut empower: f64 = input_sample_l * addtwo;
            input_sample_l -= empower / 6.0;
            empower *= addtwo;
            input_sample_l += empower / 69.0;
            empower *= addtwo;
            input_sample_l -= empower / 2530.08;
            empower *= addtwo;
            input_sample_l += empower / 224985.6;
            empower *= addtwo;
            input_sample_l -= empower / f64::from(9979200.0f32);
            input_sample_r =
                (input_sample_r * input_gain).clamp(-2.305929007734908, 2.305929007734908);
            addtwo = input_sample_r * input_sample_r;
            empower = input_sample_r * addtwo;
            input_sample_r -= empower / 6.0;
            empower *= addtwo;
            input_sample_r += empower / 69.0;
            empower *= addtwo;
            input_sample_r -= empower / 2530.08;
            empower *= addtwo;
            input_sample_r += empower / 224985.6;
            empower *= addtwo;
            input_sample_r -= empower / f64::from(9979200.0f32);
            input_sample_l = input_sample_l * output_gain * wet + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * output_gain * wet + dry_sample_r * (1.0 - wet);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
