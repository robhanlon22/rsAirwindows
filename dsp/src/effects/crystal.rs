//! Crystal · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Crystal",
    "rscrys",
    &[
        Parameter::new("Hardnss", 0.7),
        Parameter::new("Personl", 1.0),
        Parameter::new("Drive", 0.333).linear(0.0, 3.0),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    b_l: [f64; 35],
    last_sample_l: f64,
    b_r: [f64; 35],
    last_sample_r: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            b_l: [0.0; 35],
            last_sample_l: 0.0,
            b_r: [0.0; 35],
            last_sample_r: 0.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_hardnss, control_personl, control_drive, control_output] = params;
        let threshold = f64::from(control_hardnss);

        let breakup: f64 = (1.0 - threshold / 2.0) * 3.14159265358979;
        let mut bridgerectifier: f64;
        let mut sqdrive = f64::from(control_personl);
        if sqdrive > 1.0 {
            sqdrive *= sqdrive;
        }
        sqdrive = f64::sqrt(sqdrive);
        let mut indrive = f64::from(control_drive) * 3.0;
        if indrive > 1.0 {
            indrive *= indrive;
        }
        indrive *= 1.0 - 0.1695 * sqdrive;
        let mut randy: f64;
        let outlevel = f64::from(control_output);
        let hardness: f64 = if threshold < 1.0 {
            1.0 / (1.0 - threshold)
        } else {
            1e+21
        };
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l *= indrive;
            input_sample_r *= indrive;
            if sqdrive > 0.0 {
                self.b_l[23] = self.b_l[22];
                self.b_l[22] = self.b_l[21];
                self.b_l[21] = self.b_l[20];
                self.b_l[20] = self.b_l[19];
                self.b_l[19] = self.b_l[18];
                self.b_l[18] = self.b_l[17];
                self.b_l[17] = self.b_l[16];
                self.b_l[16] = self.b_l[15];
                self.b_l[15] = self.b_l[14];
                self.b_l[14] = self.b_l[13];
                self.b_l[13] = self.b_l[12];
                self.b_l[12] = self.b_l[11];
                self.b_l[11] = self.b_l[10];
                self.b_l[10] = self.b_l[9];
                self.b_l[9] = self.b_l[8];
                self.b_l[8] = self.b_l[7];
                self.b_l[7] = self.b_l[6];
                self.b_l[6] = self.b_l[5];
                self.b_l[5] = self.b_l[4];
                self.b_l[4] = self.b_l[3];
                self.b_l[3] = self.b_l[2];
                self.b_l[2] = self.b_l[1];
                self.b_l[1] = self.b_l[0];
                self.b_l[0] = input_sample_l * sqdrive;
                input_sample_l += self.b_l[1]
                    * (0.38856694371895023 + 0.1400117783011549 * f64::abs(self.b_l[1]));
                input_sample_l -= self.b_l[2]
                    * (0.1746948898454611 + 0.05204541941091459 * f64::abs(self.b_l[2]));
                input_sample_l += self.b_l[3]
                    * (0.11643521461774288 - 0.01193121216518472 * f64::abs(self.b_l[3]));
                input_sample_l -= self.b_l[4]
                    * (0.08874416268268183 - 0.05867502375036486 * f64::abs(self.b_l[4]));
                input_sample_l += self.b_l[5]
                    * (0.07222999223073785 - 0.08519974113692971 * f64::abs(self.b_l[5]));
                input_sample_l -= self.b_l[6]
                    * (0.06103207678880003 - 0.0923067498344915 * f64::abs(self.b_l[6]));
                input_sample_l += self.b_l[7]
                    * (0.05277389277465404 - 0.08487342372497046 * f64::abs(self.b_l[7]));
                input_sample_l -= self.b_l[8]
                    * (0.04631144388636078 - 0.06976851898821038 * f64::abs(self.b_l[8]));
                input_sample_l += self.b_l[9]
                    * (0.04102721072495113 - 0.05337974329110802 * f64::abs(self.b_l[9]));
                input_sample_l -= self.b_l[10]
                    * (0.03656047655964371 - 0.03990914278458497 * f64::abs(self.b_l[10]));
                input_sample_l += self.b_l[11]
                    * (0.03268677450573373 - 0.03090433934018759 * f64::abs(self.b_l[11]));
                input_sample_l -= self.b_l[12]
                    * (0.02926012259262895 - 0.02585223214266682 * f64::abs(self.b_l[12]));
                input_sample_l += self.b_l[13]
                    * (0.02618257163789973 - 0.02326667039588473 * f64::abs(self.b_l[13]));
                input_sample_l -= self.b_l[14]
                    * (0.02338568277879992 - 0.02167067760829789 * f64::abs(self.b_l[14]));
                input_sample_l += self.b_l[15]
                    * (0.02082142324645262 - 0.02013392273267951 * f64::abs(self.b_l[15]));
                input_sample_l -= self.b_l[16]
                    * (0.01845525966656259 - 0.01833038930966512 * f64::abs(self.b_l[16]));
                input_sample_l += self.b_l[17]
                    * (0.01626113504980445 - 0.01631893218593511 * f64::abs(self.b_l[17]));
                input_sample_l -= self.b_l[18]
                    * (0.01422084088669267 - 0.01427828125219885 * f64::abs(self.b_l[18]));
                input_sample_l += self.b_l[19]
                    * (0.01231993595709338 - 0.01233991521342998 * f64::abs(self.b_l[19]));
                input_sample_l -= self.b_l[20]
                    * (0.01054774630451013 - 0.01054774630542346 * f64::abs(self.b_l[20]));
                input_sample_l += self.b_l[21]
                    * (0.00889548162355088 - 0.00889548162263755 * f64::abs(self.b_l[21]));
                input_sample_l -= self.b_l[22]
                    * (0.00735749099304526 - 0.0073574909939586 * f64::abs(self.b_l[22]));
                input_sample_l += self.b_l[23]
                    * (0.00592812350468 - 0.00592812350376666 * f64::abs(self.b_l[23]));
            }
            if sqdrive > 0.0 {
                self.b_r[23] = self.b_r[22];
                self.b_r[22] = self.b_r[21];
                self.b_r[21] = self.b_r[20];
                self.b_r[20] = self.b_r[19];
                self.b_r[19] = self.b_r[18];
                self.b_r[18] = self.b_r[17];
                self.b_r[17] = self.b_r[16];
                self.b_r[16] = self.b_r[15];
                self.b_r[15] = self.b_r[14];
                self.b_r[14] = self.b_r[13];
                self.b_r[13] = self.b_r[12];
                self.b_r[12] = self.b_r[11];
                self.b_r[11] = self.b_r[10];
                self.b_r[10] = self.b_r[9];
                self.b_r[9] = self.b_r[8];
                self.b_r[8] = self.b_r[7];
                self.b_r[7] = self.b_r[6];
                self.b_r[6] = self.b_r[5];
                self.b_r[5] = self.b_r[4];
                self.b_r[4] = self.b_r[3];
                self.b_r[3] = self.b_r[2];
                self.b_r[2] = self.b_r[1];
                self.b_r[1] = self.b_r[0];
                self.b_r[0] = input_sample_r * sqdrive;
                input_sample_r += self.b_r[1]
                    * (0.38856694371895023 + 0.1400117783011549 * f64::abs(self.b_r[1]));
                input_sample_r -= self.b_r[2]
                    * (0.1746948898454611 + 0.05204541941091459 * f64::abs(self.b_r[2]));
                input_sample_r += self.b_r[3]
                    * (0.11643521461774288 - 0.01193121216518472 * f64::abs(self.b_r[3]));
                input_sample_r -= self.b_r[4]
                    * (0.08874416268268183 - 0.05867502375036486 * f64::abs(self.b_r[4]));
                input_sample_r += self.b_r[5]
                    * (0.07222999223073785 - 0.08519974113692971 * f64::abs(self.b_r[5]));
                input_sample_r -= self.b_r[6]
                    * (0.06103207678880003 - 0.0923067498344915 * f64::abs(self.b_r[6]));
                input_sample_r += self.b_r[7]
                    * (0.05277389277465404 - 0.08487342372497046 * f64::abs(self.b_r[7]));
                input_sample_r -= self.b_r[8]
                    * (0.04631144388636078 - 0.06976851898821038 * f64::abs(self.b_r[8]));
                input_sample_r += self.b_r[9]
                    * (0.04102721072495113 - 0.05337974329110802 * f64::abs(self.b_r[9]));
                input_sample_r -= self.b_r[10]
                    * (0.03656047655964371 - 0.03990914278458497 * f64::abs(self.b_r[10]));
                input_sample_r += self.b_r[11]
                    * (0.03268677450573373 - 0.03090433934018759 * f64::abs(self.b_r[11]));
                input_sample_r -= self.b_r[12]
                    * (0.02926012259262895 - 0.02585223214266682 * f64::abs(self.b_r[12]));
                input_sample_r += self.b_r[13]
                    * (0.02618257163789973 - 0.02326667039588473 * f64::abs(self.b_r[13]));
                input_sample_r -= self.b_r[14]
                    * (0.02338568277879992 - 0.02167067760829789 * f64::abs(self.b_r[14]));
                input_sample_r += self.b_r[15]
                    * (0.02082142324645262 - 0.02013392273267951 * f64::abs(self.b_r[15]));
                input_sample_r -= self.b_r[16]
                    * (0.01845525966656259 - 0.01833038930966512 * f64::abs(self.b_r[16]));
                input_sample_r += self.b_r[17]
                    * (0.01626113504980445 - 0.01631893218593511 * f64::abs(self.b_r[17]));
                input_sample_r -= self.b_r[18]
                    * (0.01422084088669267 - 0.01427828125219885 * f64::abs(self.b_r[18]));
                input_sample_r += self.b_r[19]
                    * (0.01231993595709338 - 0.01233991521342998 * f64::abs(self.b_r[19]));
                input_sample_r -= self.b_r[20]
                    * (0.01054774630451013 - 0.01054774630542346 * f64::abs(self.b_r[20]));
                input_sample_r += self.b_r[21]
                    * (0.00889548162355088 - 0.00889548162263755 * f64::abs(self.b_r[21]));
                input_sample_r -= self.b_r[22]
                    * (0.00735749099304526 - 0.0073574909939586 * f64::abs(self.b_r[22]));
                input_sample_r += self.b_r[23]
                    * (0.00592812350468 - 0.00592812350376666 * f64::abs(self.b_r[23]));
            }
            if f64::abs(input_sample_l) > threshold {
                bridgerectifier = (f64::abs(input_sample_l) - threshold) * hardness;
                if bridgerectifier > breakup {
                    bridgerectifier = breakup;
                }
                bridgerectifier = f64::sin(bridgerectifier) / hardness;
                if input_sample_l > 0.0 {
                    input_sample_l = bridgerectifier + threshold;
                } else {
                    input_sample_l = -(bridgerectifier + threshold);
                }
            }
            if f64::abs(input_sample_r) > threshold {
                bridgerectifier = (f64::abs(input_sample_r) - threshold) * hardness;
                if bridgerectifier > breakup {
                    bridgerectifier = breakup;
                }
                bridgerectifier = f64::sin(bridgerectifier) / hardness;
                if input_sample_r > 0.0 {
                    input_sample_r = bridgerectifier + threshold;
                } else {
                    input_sample_r = -(bridgerectifier + threshold);
                }
            }
            randy = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.022;
            bridgerectifier =
                (input_sample_l * (1.0 - randy) + self.last_sample_l * randy) * outlevel;
            self.last_sample_l = input_sample_l;
            input_sample_l = bridgerectifier;
            randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.022;
            bridgerectifier =
                (input_sample_r * (1.0 - randy) + self.last_sample_r * randy) * outlevel;
            self.last_sample_r = input_sample_r;
            input_sample_r = bridgerectifier;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
