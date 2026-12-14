//! BitGlitter · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BitGlitter",
    "rsbtgt",
    &[
        Parameter::new("Input", 0.5).linear(-18.0, 18.0),
        Parameter::new("Glitter", 0.0),
        Parameter::new("Output", 0.5).linear(-18.0, 18.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    ata_last_sample_l: f64,
    ata_halfway_sample_l: f64,
    ata_dry_sample_l: f64,
    last_sample_l: f64,
    held_sample_al: f64,
    held_sample_bl: f64,
    position_al: f64,
    position_bl: f64,
    last_output_sample_l: f64,
    ata_last_sample_r: f64,
    ata_halfway_sample_r: f64,
    ata_dry_sample_r: f64,
    last_sample_r: f64,
    held_sample_ar: f64,
    held_sample_br: f64,
    position_ar: f64,
    position_br: f64,
    last_output_sample_r: f64,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input, control_glitter, control_output, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut factor = f64::from(control_glitter) + 1.0;
        factor = f64::powf(factor, 7.0) + 2.0;
        let divvy: i32 = (factor * overallscale) as i32;
        let rate_a: f64 = 1.0 / f64::from(divvy);
        let rez_a: f64 = 0.0016666666666667;
        let rate_b: f64 = 1.61803398875 / f64::from(divvy);
        let rez_b: f64 = 0.0026666666666667;
        let mut offset: f64;
        let ingain = f64::powf(10.0, (f64::from(control_input) * 36.0 - 18.0) / 14.0);
        let outgain = f64::powf(10.0, (f64::from(control_output) * 36.0 - 18.0) / 14.0);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= ingain;
            input_sample_r *= ingain;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_l *= 1.2533141373155;
            input_sample_l = f64::sin(input_sample_l * f64::abs(input_sample_l))
                / (if f64::abs(input_sample_l) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_l)
                });
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_r *= 1.2533141373155;
            input_sample_r = f64::sin(input_sample_r * f64::abs(input_sample_r))
                / (if f64::abs(input_sample_r) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_r)
                });
            self.ata_dry_sample_l = input_sample_l;
            self.ata_halfway_sample_l = (input_sample_l + self.ata_last_sample_l) / 2.0;
            self.ata_last_sample_l = input_sample_l;
            self.ata_dry_sample_r = input_sample_r;
            self.ata_halfway_sample_r = (input_sample_r + self.ata_last_sample_r) / 2.0;
            self.ata_last_sample_r = input_sample_r;
            self.position_al += rate_a;
            let mut output_sample_l: f64 = self.held_sample_al;
            if self.position_al > 1.0 {
                self.position_al -= 1.0;
                self.held_sample_al = self.last_sample_l * self.position_al
                    + input_sample_l * (1.0 - self.position_al);
                output_sample_l = output_sample_l * 0.5 + self.held_sample_al * 0.5;
            }
            if output_sample_l > 0.0 {
                offset = output_sample_l;
                while offset > 0.0 {
                    offset -= rez_a;
                }
                output_sample_l -= offset;
            }
            if output_sample_l < 0.0 {
                offset = output_sample_l;
                while offset < 0.0 {
                    offset += rez_a;
                }
                output_sample_l -= offset;
            }
            output_sample_l *= 1.0 - rez_a;
            if f64::abs(output_sample_l) < rez_a {
                output_sample_l = 0.0;
            }
            input_sample_l = output_sample_l;
            self.position_ar += rate_a;
            let mut output_sample_r: f64 = self.held_sample_ar;
            if self.position_ar > 1.0 {
                self.position_ar -= 1.0;
                self.held_sample_ar = self.last_sample_r * self.position_ar
                    + input_sample_r * (1.0 - self.position_ar);
                output_sample_r = output_sample_r * 0.5 + self.held_sample_ar * 0.5;
            }
            if output_sample_r > 0.0 {
                offset = output_sample_r;
                while offset > 0.0 {
                    offset -= rez_a;
                }
                output_sample_r -= offset;
            }
            if output_sample_r < 0.0 {
                offset = output_sample_r;
                while offset < 0.0 {
                    offset += rez_a;
                }
                output_sample_r -= offset;
            }
            output_sample_r *= 1.0 - rez_a;
            if f64::abs(output_sample_r) < rez_a {
                output_sample_r = 0.0;
            }
            input_sample_r = output_sample_r;
            self.position_bl += rate_b;
            output_sample_l = self.held_sample_bl;
            if self.position_bl > 1.0 {
                self.position_bl -= 1.0;
                self.held_sample_bl = self.last_sample_l * self.position_bl
                    + self.ata_halfway_sample_l * (1.0 - self.position_bl);
                output_sample_l = output_sample_l * 0.5 + self.held_sample_bl * 0.5;
            }
            if output_sample_l > 0.0 {
                offset = output_sample_l;
                while offset > 0.0 {
                    offset -= rez_b;
                }
                output_sample_l -= offset;
            }
            if output_sample_l < 0.0 {
                offset = output_sample_l;
                while offset < 0.0 {
                    offset += rez_b;
                }
                output_sample_l -= offset;
            }
            output_sample_l *= 1.0 - rez_b;
            if f64::abs(output_sample_l) < rez_b {
                output_sample_l = 0.0;
            }
            self.ata_halfway_sample_l = output_sample_l;
            self.position_br += rate_b;
            output_sample_r = self.held_sample_br;
            if self.position_br > 1.0 {
                self.position_br -= 1.0;
                self.held_sample_br = self.last_sample_r * self.position_br
                    + self.ata_halfway_sample_r * (1.0 - self.position_br);
                output_sample_r = output_sample_r * 0.5 + self.held_sample_br * 0.5;
            }
            if output_sample_r > 0.0 {
                offset = output_sample_r;
                while offset > 0.0 {
                    offset -= rez_b;
                }
                output_sample_r -= offset;
            }
            if output_sample_r < 0.0 {
                offset = output_sample_r;
                while offset < 0.0 {
                    offset += rez_b;
                }
                output_sample_r -= offset;
            }
            output_sample_r *= 1.0 - rez_b;
            if f64::abs(output_sample_r) < rez_b {
                output_sample_r = 0.0;
            }
            self.ata_halfway_sample_r = output_sample_r;
            input_sample_l += self.ata_halfway_sample_l;
            input_sample_l /= 2.0;
            input_sample_r += self.ata_halfway_sample_r;
            input_sample_r /= 2.0;
            output_sample_l =
                input_sample_l * (1.0 - wet / 2.0) + self.last_output_sample_l * (wet / 2.0);
            self.last_output_sample_l = input_sample_l;
            output_sample_l *= outgain;
            output_sample_r =
                input_sample_r * (1.0 - wet / 2.0) + self.last_output_sample_r * (wet / 2.0);
            self.last_output_sample_r = input_sample_r;
            output_sample_r *= outgain;
            if wet < 1.0 {
                output_sample_l = dry_sample_l * (1.0 - wet) + output_sample_l * wet;
                output_sample_r = dry_sample_r * (1.0 - wet) + output_sample_r * wet;
            }
            input_sample_l = output_sample_l;
            input_sample_r = output_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
