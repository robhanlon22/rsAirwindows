//! BeziComp · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BeziComp",
    "rsbzcp",
    &[
        Parameter::new("Comp", 0.5),
        Parameter::new("Speed", 0.5),
        Parameter::new("Dry/Wet", 0.5),
    ],
)
.with_latency(1);

const BEZ_AL: usize = 0;
const BEZ_BL: usize = 1;
const BEZ_CL: usize = 2;
const BEZ_SAMP_L: usize = 5;
const BEZ_CYCLE: usize = 6;
#[derive(Debug)]
struct State {
    bez_comp: [f64; 7],
    last_sample_l: f64,
    intermediate_l: [f64; 16],
    was_pos_clip_l: bool,
    was_neg_clip_l: bool,
    last_sample_r: f64,
    intermediate_r: [f64; 16],
    was_pos_clip_r: bool,
    was_neg_clip_r: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            bez_comp: [0.0; 7],
            last_sample_l: 0.0,
            intermediate_l: [0.0; 16],
            was_pos_clip_l: false,
            was_neg_clip_l: false,
            last_sample_r: 0.0,
            intermediate_r: [0.0; 16],
            was_pos_clip_r: false,
            was_neg_clip_r: false,
            noise: crate::noise::Stereo::default(),
        };
        state.bez_comp[BEZ_CYCLE] = 1.0;
        state.was_pos_clip_l = false;
        state.was_neg_clip_l = false;
        state.was_pos_clip_r = false;
        state.was_neg_clip_r = false;
        state
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_comp, control_speed, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale) as i32;
        spacing = spacing.clamp(1, 16);
        let bez_c_thresh = f64::powf(f64::from(control_comp), 2.0) * 64.0;
        let bez_make_up = f64::sqrt(bez_c_thresh + 1.0);
        let mut bez_rez: f64 = (f64::powf(f64::from(control_speed), 6.0) + 0.0001) / overallscale;
        if bez_rez > 1.0 {
            bez_rez = 1.0;
        }
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.bez_comp[BEZ_CYCLE] += bez_rez;
            self.bez_comp[BEZ_SAMP_L] +=
                f64::max(f64::abs(input_sample_l), f64::abs(input_sample_r)) * bez_rez;
            if self.bez_comp[BEZ_CYCLE] > 1.0 {
                self.bez_comp[BEZ_CYCLE] -= 1.0;
                self.bez_comp[BEZ_CL] = self.bez_comp[BEZ_BL];
                self.bez_comp[BEZ_BL] = self.bez_comp[BEZ_AL];
                self.bez_comp[BEZ_AL] = self.bez_comp[BEZ_SAMP_L];
                self.bez_comp[BEZ_SAMP_L] = 0.0;
            }
            let cbl: f64 = self.bez_comp[BEZ_CL] * (1.0 - self.bez_comp[BEZ_CYCLE])
                + self.bez_comp[BEZ_BL] * self.bez_comp[BEZ_CYCLE];
            let bal: f64 = self.bez_comp[BEZ_BL] * (1.0 - self.bez_comp[BEZ_CYCLE])
                + self.bez_comp[BEZ_AL] * self.bez_comp[BEZ_CYCLE];
            let cbal: f64 = (self.bez_comp[BEZ_BL]
                + cbl * (1.0 - self.bez_comp[BEZ_CYCLE])
                + bal * self.bez_comp[BEZ_CYCLE])
                * 0.5;
            input_sample_l *= 1.0 - f64::min(cbal * bez_c_thresh, 1.0);
            input_sample_l *= bez_make_up;
            input_sample_r *= 1.0 - f64::min(cbal * bez_c_thresh, 1.0);
            input_sample_r *= bez_make_up;
            if wet < 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            input_sample_l = input_sample_l.clamp(-4.0, 4.0);
            if self.was_pos_clip_l {
                if input_sample_l < self.last_sample_l {
                    self.last_sample_l = 0.7058208 + input_sample_l * 0.2609148;
                } else {
                    self.last_sample_l = 0.2491717 + self.last_sample_l * 0.7390851;
                }
            }
            self.was_pos_clip_l = false;
            if input_sample_l > 0.9549925859 {
                self.was_pos_clip_l = true;
                input_sample_l = 0.7058208 + self.last_sample_l * 0.2609148;
            }
            if self.was_neg_clip_l {
                if input_sample_l > self.last_sample_l {
                    self.last_sample_l = -0.7058208 + input_sample_l * 0.2609148;
                } else {
                    self.last_sample_l = -0.2491717 + self.last_sample_l * 0.7390851;
                }
            }
            self.was_neg_clip_l = false;
            if input_sample_l < -0.9549925859 {
                self.was_neg_clip_l = true;
                input_sample_l = -0.7058208 + self.last_sample_l * 0.2609148;
            }
            self.intermediate_l[spacing as usize] = input_sample_l;
            input_sample_l = self.last_sample_l;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_l[(x - 1) as usize] = self.intermediate_l[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_l = self.intermediate_l[0];
            input_sample_r = input_sample_r.clamp(-4.0, 4.0);
            if self.was_pos_clip_r {
                if input_sample_r < self.last_sample_r {
                    self.last_sample_r = 0.7058208 + input_sample_r * 0.2609148;
                } else {
                    self.last_sample_r = 0.2491717 + self.last_sample_r * 0.7390851;
                }
            }
            self.was_pos_clip_r = false;
            if input_sample_r > 0.9549925859 {
                self.was_pos_clip_r = true;
                input_sample_r = 0.7058208 + self.last_sample_r * 0.2609148;
            }
            if self.was_neg_clip_r {
                if input_sample_r > self.last_sample_r {
                    self.last_sample_r = -0.7058208 + input_sample_r * 0.2609148;
                } else {
                    self.last_sample_r = -0.2491717 + self.last_sample_r * 0.7390851;
                }
            }
            self.was_neg_clip_r = false;
            if input_sample_r < -0.9549925859 {
                self.was_neg_clip_r = true;
                input_sample_r = -0.7058208 + self.last_sample_r * 0.2609148;
            }
            self.intermediate_r[spacing as usize] = input_sample_r;
            input_sample_r = self.last_sample_r;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_r[(x - 1) as usize] = self.intermediate_r[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_r = self.intermediate_r[0];
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
