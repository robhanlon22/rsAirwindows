//! Huge · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Huge",
    "rshuge",
    &[Parameter::new("Huge", 0.2), Parameter::new("Nasty", 0.2)],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    prev3_l: f64,
    prev5_l: f64,
    prev7_l: f64,
    prev9_l: f64,
    prev11_l: f64,
    prev13_l: f64,
    prev_out_l: f64,
    limit3_l: f64,
    limit5_l: f64,
    limit7_l: f64,
    limit9_l: f64,
    limit11_l: f64,
    limit13_l: f64,
    prev3_r: f64,
    prev5_r: f64,
    prev7_r: f64,
    prev9_r: f64,
    prev11_r: f64,
    prev13_r: f64,
    prev_out_r: f64,
    limit3_r: f64,
    limit5_r: f64,
    limit7_r: f64,
    limit9_r: f64,
    limit11_r: f64,
    limit13_r: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            prev3_l: 0.0,
            prev5_l: 0.0,
            prev7_l: 0.0,
            prev9_l: 0.0,
            prev11_l: 0.0,
            prev13_l: 0.0,
            prev_out_l: 0.0,
            limit3_l: 1.0,
            limit5_l: 1.0,
            limit7_l: 1.0,
            limit9_l: 1.0,
            limit11_l: 1.0,
            limit13_l: 1.0,
            prev3_r: 0.0,
            prev5_r: 0.0,
            prev7_r: 0.0,
            prev9_r: 0.0,
            prev11_r: 0.0,
            prev13_r: 0.0,
            prev_out_r: 0.0,
            limit3_r: 1.0,
            limit5_r: 1.0,
            limit7_r: 1.0,
            limit9_r: 1.0,
            limit11_r: 1.0,
            limit13_r: 1.0,
        }
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_huge, control_nasty] = params;
        let overallscale = crate::math::scale(sample_rate);
        let huge = f64::from(control_huge);
        let threshold = f64::from(control_nasty) * 0.05 + 0.05;
        let attack: f64 = threshold * 8.0 / overallscale;
        let release: f64 = threshold * 8.0 / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l *= huge;
            input_sample_r *= huge;
            // Outside [-1, 1] the high-order Chebyshev terms grow
            // exponentially with order. Restrict only the harmonic generator.
            let (dry_l, dry_r) = (input_sample_l, input_sample_r);
            input_sample_l = dry_l.clamp(-1.0, 1.0);
            input_sample_r = dry_r.clamp(-1.0, 1.0);
            let in_p3_l: f64 = input_sample_l * input_sample_l * input_sample_l;
            let out_p3_l: f64 = (4.0 * in_p3_l - 3.0 * input_sample_l) * -0.36;
            let in_p5_l: f64 = in_p3_l * input_sample_l * input_sample_l;
            let out_p5_l: f64 = (16.0 * in_p5_l - 20.0 * in_p3_l + 5.0 * input_sample_l) * 0.2025;
            let in_p7_l: f64 = in_p5_l * input_sample_l * input_sample_l;
            let out_p7_l: f64 = (64.0 * in_p7_l - 112.0 * in_p5_l + 56.0 * in_p3_l
                - 7.0 * input_sample_l)
                * -0.1444;
            let in_p9_l: f64 = in_p7_l * input_sample_l * input_sample_l;
            let out_p9_l: f64 = (256.0 * in_p9_l - 576.0 * in_p7_l + 432.0 * in_p5_l
                - 120.0 * in_p3_l
                + 9.0 * input_sample_l)
                * 0.1225;
            let in_p11_l: f64 = in_p9_l * input_sample_l * input_sample_l;
            let out_p11_l: f64 = (1024.0 * in_p11_l - 2816.0 * in_p9_l + 2816.0 * in_p7_l
                - 1232.0 * in_p5_l
                + 220.0 * in_p3_l
                - 11.0 * input_sample_l)
                * -0.1024;
            let in_p13_l: f64 = in_p11_l * input_sample_l * input_sample_l;
            let out_p13_l: f64 = (4096.0 * in_p13_l - 13312.0 * in_p11_l + 16640.0 * in_p9_l
                - 9984.0 * in_p7_l
                + 2912.0 * in_p5_l
                - 364.0 * in_p3_l
                + 13.0 * input_sample_l)
                * 0.09;
            let in_p3_r: f64 = input_sample_r * input_sample_r * input_sample_r;
            let out_p3_r: f64 = (4.0 * in_p3_r - 3.0 * input_sample_r) * -0.36;
            let in_p5_r: f64 = in_p3_r * input_sample_r * input_sample_r;
            let out_p5_r: f64 = (16.0 * in_p5_r - 20.0 * in_p3_r + 5.0 * input_sample_r) * 0.2025;
            let in_p7_r: f64 = in_p5_r * input_sample_r * input_sample_r;
            let out_p7_r: f64 = (64.0 * in_p7_r - 112.0 * in_p5_r + 56.0 * in_p3_r
                - 7.0 * input_sample_r)
                * -0.1444;
            let in_p9_r: f64 = in_p7_r * input_sample_r * input_sample_r;
            let out_p9_r: f64 = (256.0 * in_p9_r - 576.0 * in_p7_r + 432.0 * in_p5_r
                - 120.0 * in_p3_r
                + 9.0 * input_sample_r)
                * 0.1225;
            let in_p11_r: f64 = in_p9_r * input_sample_r * input_sample_r;
            let out_p11_r: f64 = (1024.0 * in_p11_r - 2816.0 * in_p9_r + 2816.0 * in_p7_r
                - 1232.0 * in_p5_r
                + 220.0 * in_p3_r
                - 11.0 * input_sample_r)
                * -0.1024;
            let in_p13_r: f64 = in_p11_r * input_sample_r * input_sample_r;
            let out_p13_r: f64 = (4096.0 * in_p13_r - 13312.0 * in_p11_r + 16640.0 * in_p9_r
                - 9984.0 * in_p7_r
                + 2912.0 * in_p5_r
                - 364.0 * in_p3_r
                + 13.0 * input_sample_r)
                * 0.09;
            let slew3_l = f64::abs(out_p3_l - self.prev3_l);
            self.prev3_l = out_p3_l;
            let slew5_l = f64::abs(out_p5_l - self.prev5_l);
            self.prev5_l = out_p5_l;
            let slew7_l = f64::abs(out_p7_l - self.prev7_l);
            self.prev7_l = out_p7_l;
            let slew9_l = f64::abs(out_p9_l - self.prev9_l);
            self.prev9_l = out_p9_l;
            let slew11_l = f64::abs(out_p11_l - self.prev11_l);
            self.prev11_l = out_p11_l;
            let slew13_l = f64::abs(out_p13_l - self.prev13_l);
            self.prev13_l = out_p13_l;
            let slew3_r = f64::abs(out_p3_r - self.prev3_r);
            self.prev3_r = out_p3_r;
            let slew5_r = f64::abs(out_p5_r - self.prev5_r);
            self.prev5_r = out_p5_r;
            let slew7_r = f64::abs(out_p7_r - self.prev7_r);
            self.prev7_r = out_p7_r;
            let slew9_r = f64::abs(out_p9_r - self.prev9_r);
            self.prev9_r = out_p9_r;
            let slew11_r = f64::abs(out_p11_r - self.prev11_r);
            self.prev11_r = out_p11_r;
            let slew13_r = f64::abs(out_p13_r - self.prev13_r);
            self.prev13_r = out_p13_r;
            if slew3_l < threshold {
                self.limit3_l += release;
            } else {
                self.limit3_l -= attack;
            }
            if slew5_l < threshold {
                self.limit5_l += release;
            } else {
                self.limit5_l -= attack;
            }
            if slew7_l < threshold {
                self.limit7_l += release;
            } else {
                self.limit7_l -= attack;
            }
            if slew9_l < threshold {
                self.limit9_l += release;
            } else {
                self.limit9_l -= attack;
            }
            if slew11_l < threshold {
                self.limit11_l += release;
            } else {
                self.limit11_l -= attack;
            }
            if slew13_l < threshold {
                self.limit13_l += release;
            } else {
                self.limit13_l -= attack;
            }
            if slew3_r < threshold {
                self.limit3_r += release;
            } else {
                self.limit3_r -= attack;
            }
            if slew5_r < threshold {
                self.limit5_r += release;
            } else {
                self.limit5_r -= attack;
            }
            if slew7_r < threshold {
                self.limit7_r += release;
            } else {
                self.limit7_r -= attack;
            }
            if slew9_r < threshold {
                self.limit9_r += release;
            } else {
                self.limit9_r -= attack;
            }
            if slew11_r < threshold {
                self.limit11_r += release;
            } else {
                self.limit11_r -= attack;
            }
            if slew13_r < threshold {
                self.limit13_r += release;
            } else {
                self.limit13_r -= attack;
            }
            if self.limit3_l > 1.0 {
                self.limit3_l = 1.0;
            }
            if self.limit5_l > 1.0 {
                self.limit3_l = 1.0;
                self.limit5_l = 1.0;
            }
            if self.limit7_l > 1.0 {
                self.limit3_l = 1.0;
                self.limit5_l = 1.0;
                self.limit7_l = 1.0;
            }
            if self.limit9_l > 1.0 {
                self.limit3_l = 1.0;
                self.limit5_l = 1.0;
                self.limit7_l = 1.0;
                self.limit9_l = 1.0;
            }
            if self.limit11_l > 1.0 {
                self.limit3_l = 1.0;
                self.limit5_l = 1.0;
                self.limit7_l = 1.0;
                self.limit9_l = 1.0;
                self.limit11_l = 1.0;
            }
            if self.limit13_l > 1.0 {
                self.limit3_l = 1.0;
                self.limit5_l = 1.0;
                self.limit7_l = 1.0;
                self.limit9_l = 1.0;
                self.limit11_l = 1.0;
                self.limit13_l = 1.0;
            }
            if self.limit3_l < 0.0 {
                self.limit3_l = 0.0;
                self.limit5_l = 0.0;
                self.limit7_l = 0.0;
                self.limit9_l = 0.0;
                self.limit11_l = 0.0;
                self.limit13_l = 0.0;
            }
            if self.limit5_l < 0.0 {
                self.limit5_l = 0.0;
                self.limit7_l = 0.0;
                self.limit9_l = 0.0;
                self.limit11_l = 0.0;
                self.limit13_l = 0.0;
            }
            if self.limit7_l < 0.0 {
                self.limit7_l = 0.0;
                self.limit9_l = 0.0;
                self.limit11_l = 0.0;
                self.limit13_l = 0.0;
            }
            if self.limit9_l < 0.0 {
                self.limit9_l = 0.0;
                self.limit11_l = 0.0;
                self.limit13_l = 0.0;
            }
            if self.limit11_l < 0.0 {
                self.limit11_l = 0.0;
                self.limit13_l = 0.0;
            }
            if self.limit13_l < 0.0 {
                self.limit13_l = 0.0;
            }
            if self.limit3_r > 1.0 {
                self.limit3_r = 1.0;
            }
            if self.limit5_r > 1.0 {
                self.limit3_r = 1.0;
                self.limit5_r = 1.0;
            }
            if self.limit7_r > 1.0 {
                self.limit3_r = 1.0;
                self.limit5_r = 1.0;
                self.limit7_r = 1.0;
            }
            if self.limit9_r > 1.0 {
                self.limit3_r = 1.0;
                self.limit5_r = 1.0;
                self.limit7_r = 1.0;
                self.limit9_r = 1.0;
            }
            if self.limit11_r > 1.0 {
                self.limit3_r = 1.0;
                self.limit5_r = 1.0;
                self.limit7_r = 1.0;
                self.limit9_r = 1.0;
                self.limit11_r = 1.0;
            }
            if self.limit13_r > 1.0 {
                self.limit3_r = 1.0;
                self.limit5_r = 1.0;
                self.limit7_r = 1.0;
                self.limit9_r = 1.0;
                self.limit11_r = 1.0;
                self.limit13_r = 1.0;
            }
            if self.limit3_r < 0.0 {
                self.limit3_r = 0.0;
                self.limit5_r = 0.0;
                self.limit7_r = 0.0;
                self.limit9_r = 0.0;
                self.limit11_r = 0.0;
                self.limit13_r = 0.0;
            }
            if self.limit5_r < 0.0 {
                self.limit5_r = 0.0;
                self.limit7_r = 0.0;
                self.limit9_r = 0.0;
                self.limit11_r = 0.0;
                self.limit13_r = 0.0;
            }
            if self.limit7_r < 0.0 {
                self.limit7_r = 0.0;
                self.limit9_r = 0.0;
                self.limit11_r = 0.0;
                self.limit13_r = 0.0;
            }
            if self.limit9_r < 0.0 {
                self.limit9_r = 0.0;
                self.limit11_r = 0.0;
                self.limit13_r = 0.0;
            }
            if self.limit11_r < 0.0 {
                self.limit11_r = 0.0;
                self.limit13_r = 0.0;
            }
            if self.limit13_r < 0.0 {
                self.limit13_r = 0.0;
            }
            let mut chebyshev: f64 = out_p3_l * self.limit3_l;
            chebyshev += out_p5_l * self.limit5_l;
            chebyshev += out_p7_l * self.limit7_l;
            chebyshev += out_p9_l * self.limit9_l;
            chebyshev += out_p11_l * self.limit11_l;
            chebyshev += out_p13_l * self.limit13_l;
            input_sample_l = dry_l + (chebyshev + self.prev_out_l) * 0.5;
            self.prev_out_l = chebyshev;
            chebyshev = out_p3_r * self.limit3_r;
            chebyshev += out_p5_r * self.limit5_r;
            chebyshev += out_p7_r * self.limit7_r;
            chebyshev += out_p9_r * self.limit9_r;
            chebyshev += out_p11_r * self.limit11_r;
            chebyshev += out_p13_r * self.limit13_r;
            input_sample_r = dry_r + (chebyshev + self.prev_out_r) * 0.5;
            self.prev_out_r = chebyshev;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
