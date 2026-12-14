//! Pafnuty2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Pafnuty2",
    "rspaf2",
    &[
        Parameter::new("Second", 0.5).linear(-1.0, 1.0),
        Parameter::new("Third", 0.5).linear(-1.0, 1.0),
        Parameter::new("Fourth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Fifth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Sixth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Seventh", 0.5).linear(-1.0, 1.0),
        Parameter::new("Eighth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Ninth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tenth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Inv/Wet", 0.5).linear(-1.0, 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_second, control_third, control_fourth, control_fifth, control_sixth, control_seventh, control_eighth, control_ninth, control_tenth, control_inv_wet] =
            params;
        let mut chebyshev: f64;
        let mut effxct: f64;
        let mut in_p2: f64;
        let mut in_p3: f64;
        let mut in_p4: f64;
        let mut in_p5: f64;
        let mut in_p6: f64;
        let mut in_p7: f64;
        let mut in_p8: f64;
        let mut in_p9: f64;
        let mut in_p10: f64;
        let mut second = (f64::from(control_second) * 2.0 - 1.0) * 1.0;
        second = second * f64::abs(second);
        let mut third: f64 = -((f64::from(control_third) * 2.0 - 1.0) * 0.6);
        third = third * f64::abs(third);
        let mut fourth: f64 = -((f64::from(control_fourth) * 2.0 - 1.0) * 0.6);
        fourth = fourth * f64::abs(fourth);
        let mut fifth = (f64::from(control_fifth) * 2.0 - 1.0) * 0.45;
        fifth = fifth * f64::abs(fifth);
        let mut sixth = (f64::from(control_sixth) * 2.0 - 1.0) * 0.45;
        sixth = sixth * f64::abs(sixth);
        let mut seventh: f64 = -((f64::from(control_seventh) * 2.0 - 1.0) * 0.38);
        seventh = seventh * f64::abs(seventh);
        let mut eighth: f64 = -((f64::from(control_eighth) * 2.0 - 1.0) * 0.38);
        eighth = eighth * f64::abs(eighth);
        let mut ninth = (f64::from(control_ninth) * 2.0 - 1.0) * 0.35;
        ninth = ninth * f64::abs(ninth);
        let mut tenth = (f64::from(control_tenth) * 2.0 - 1.0) * 0.35;
        tenth = tenth * f64::abs(tenth);
        let mut amount = f64::from(control_inv_wet) * 2.0 - 1.0;
        amount = amount * f64::abs(amount);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            // Outside [-1, 1] the high-order Chebyshev terms grow
            // exponentially with order. Restrict only the harmonic generator.
            let (dry_l, dry_r) = (input_sample_l, input_sample_r);
            input_sample_l = dry_l.clamp(-1.0, 1.0);
            input_sample_r = dry_r.clamp(-1.0, 1.0);
            effxct = 0.0;
            in_p2 = input_sample_l * input_sample_l;
            in_p3 = in_p2 * input_sample_l;
            in_p4 = in_p3 * input_sample_l;
            in_p5 = in_p4 * input_sample_l;
            in_p6 = in_p5 * input_sample_l;
            in_p7 = in_p6 * input_sample_l;
            in_p8 = in_p7 * input_sample_l;
            in_p9 = in_p8 * input_sample_l;
            in_p10 = in_p9 * input_sample_l;
            if second != 0.0 {
                chebyshev = 2.0 * in_p2;
                effxct += chebyshev * second;
            }
            if third != 0.0 {
                chebyshev = 4.0 * in_p3 - 3.0 * input_sample_l;
                effxct += chebyshev * third;
            }
            if fourth != 0.0 {
                chebyshev = 8.0 * in_p4 - 8.0 * in_p2;
                effxct += chebyshev * fourth;
            }
            if fifth != 0.0 {
                chebyshev = 16.0 * in_p5 - 20.0 * in_p3 + 5.0 * input_sample_l;
                effxct += chebyshev * fifth;
            }
            if sixth != 0.0 {
                chebyshev = 32.0 * in_p6 - 48.0 * in_p4 + 18.0 * in_p2;
                effxct += chebyshev * sixth;
            }
            if seventh != 0.0 {
                chebyshev = 64.0 * in_p7 - 112.0 * in_p5 + 56.0 * in_p3 - 7.0 * input_sample_l;
                effxct += chebyshev * seventh;
            }
            if eighth != 0.0 {
                chebyshev = 128.0 * in_p8 - 256.0 * in_p6 + 160.0 * in_p4 - 32.0 * in_p2;
                effxct += chebyshev * eighth;
            }
            if ninth != 0.0 {
                chebyshev = 256.0 * in_p9 - 576.0 * in_p7 + 432.0 * in_p5 - 120.0 * in_p3
                    + 9.0 * input_sample_l;
                effxct += chebyshev * ninth;
            }
            if tenth != 0.0 {
                chebyshev =
                    512.0 * in_p10 - 1280.0 * in_p8 + 1120.0 * in_p6 - 400.0 * in_p4 + 50.0 * in_p2;
                effxct += chebyshev * tenth;
            }
            input_sample_l = dry_l + effxct * amount;
            effxct = 0.0;
            in_p2 = input_sample_r * input_sample_r;
            in_p3 = in_p2 * input_sample_r;
            in_p4 = in_p3 * input_sample_r;
            in_p5 = in_p4 * input_sample_r;
            in_p6 = in_p5 * input_sample_r;
            in_p7 = in_p6 * input_sample_r;
            in_p8 = in_p7 * input_sample_r;
            in_p9 = in_p8 * input_sample_r;
            in_p10 = in_p9 * input_sample_r;
            if second != 0.0 {
                chebyshev = 2.0 * in_p2;
                effxct += chebyshev * second;
            }
            if third != 0.0 {
                chebyshev = 4.0 * in_p3 - 3.0 * input_sample_r;
                effxct += chebyshev * third;
            }
            if fourth != 0.0 {
                chebyshev = 8.0 * in_p4 - 8.0 * in_p2;
                effxct += chebyshev * fourth;
            }
            if fifth != 0.0 {
                chebyshev = 16.0 * in_p5 - 20.0 * in_p3 + 5.0 * input_sample_r;
                effxct += chebyshev * fifth;
            }
            if sixth != 0.0 {
                chebyshev = 32.0 * in_p6 - 48.0 * in_p4 + 18.0 * in_p2;
                effxct += chebyshev * sixth;
            }
            if seventh != 0.0 {
                chebyshev = 64.0 * in_p7 - 112.0 * in_p5 + 56.0 * in_p3 - 7.0 * input_sample_r;
                effxct += chebyshev * seventh;
            }
            if eighth != 0.0 {
                chebyshev = 128.0 * in_p8 - 256.0 * in_p6 + 160.0 * in_p4 - 32.0 * in_p2;
                effxct += chebyshev * eighth;
            }
            if ninth != 0.0 {
                chebyshev = 256.0 * in_p9 - 576.0 * in_p7 + 432.0 * in_p5 - 120.0 * in_p3
                    + 9.0 * input_sample_r;
                effxct += chebyshev * ninth;
            }
            if tenth != 0.0 {
                chebyshev =
                    512.0 * in_p10 - 1280.0 * in_p8 + 1120.0 * in_p6 - 400.0 * in_p4 + 50.0 * in_p2;
                effxct += chebyshev * tenth;
            }
            input_sample_r = dry_r + effxct * amount;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
