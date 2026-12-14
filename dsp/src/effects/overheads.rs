//! Overheads · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Overheads",
    "rsover",
    &[
        Parameter::new("Compr", 0.0),
        Parameter::new("Sharp", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    ovh_gain: f64,
    ovh_l: Box<[f64]>,
    ovh_r: Box<[f64]>,
    ovh_count: i32,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            ovh_gain: 1.0,
            ovh_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.ovh_l), 0.0, 130),
            ovh_r: crate::buffer(old.map(|s| &mut s.ovh_r), 0.0, 130),
            ovh_count: 0,
        }
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_compr, control_sharp, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut ovh_trim = f64::powf(f64::from(control_compr), 3.0);
        ovh_trim += 1.0;
        ovh_trim *= ovh_trim;
        let offset: i32 =
            (f64::powf(f64::from(control_sharp), 7.0) * 16.0 * overallscale + 1.0) as i32;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= ovh_trim;
            input_sample_r *= ovh_trim;
            self.ovh_count -= 1;
            if self.ovh_count < 0 || self.ovh_count > 128 {
                self.ovh_count = 128;
            }
            self.ovh_l[self.ovh_count as usize] = input_sample_l;
            self.ovh_r[self.ovh_count as usize] = input_sample_r;
            let mut ovh_clamp: f64 = f64::sin(
                f64::abs(
                    input_sample_l
                        - self.ovh_l[(self.ovh_count + offset
                            - (if self.ovh_count + offset > 128 {
                                129
                            } else {
                                0
                            })) as usize],
                ) * (ovh_trim - 1.0)
                    * 64.0,
            );
            self.ovh_gain *= 1.0 - ovh_clamp;
            self.ovh_gain += (1.0 - ovh_clamp) * ovh_clamp;
            ovh_clamp = f64::sin(
                f64::abs(
                    input_sample_r
                        - self.ovh_r[(self.ovh_count + offset
                            - (if self.ovh_count + offset > 128 {
                                129
                            } else {
                                0
                            })) as usize],
                ) * (ovh_trim - 1.0)
                    * 64.0,
            );
            self.ovh_gain *= 1.0 - ovh_clamp;
            self.ovh_gain += (1.0 - ovh_clamp) * ovh_clamp;
            self.ovh_gain = self.ovh_gain.clamp(0.0, 1.0);
            input_sample_l *= self.ovh_gain;
            input_sample_r *= self.ovh_gain;
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
