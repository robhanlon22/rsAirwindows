//! NCSeventeen · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "NCSeventeen",
    "rsncse",
    &[
        Parameter::new("LOUDER", 0.0).linear(0.0, 24.0).unit("dB"),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    iir_sample_al: f64,
    iir_sample_bl: f64,
    basslev_l: f64,
    treblev_l: f64,
    cheblev_l: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    basslev_r: f64,
    treblev_r: f64,
    cheblev_r: f64,
    flip: bool,
    noise: crate::noise::Stereo,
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
        let &[control_louder, control_output] = params;
        let mut in_p2: f64;
        let mut chebyshev: f64;
        let overallscale = crate::math::scale(sample_rate);
        let mut ii_rscaleback: f64 = 0.0004716;
        let mut bass_scaleback: f64 = 0.0002364;
        let mut treble_scaleback: f64 = 0.0005484;
        let mut add_bass_buss: f64 = 0.000243;
        let mut add_treb_buss: f64 = 0.000407;
        let mut add_short_buss: f64 = 0.000326;
        ii_rscaleback /= overallscale;
        bass_scaleback /= overallscale;
        treble_scaleback /= overallscale;
        add_bass_buss /= overallscale;
        add_treb_buss /= overallscale;
        add_short_buss /= overallscale;
        let limiting_bass: f64 = 0.39;
        let limiting_treb: f64 = 0.6;
        let limiting: f64 = 0.36;
        let maxfeed_bass: f64 = 0.972;
        let maxfeed_treb: f64 = 0.972;
        let maxfeed: f64 = 0.975;
        let mut bridgerectifier: f64;
        let mut input_sample_l: f64;
        let mut low_sample_l: f64;
        let mut high_sample_l: f64;
        let mut dist_sample_l: f64;
        let mut minus_sample_l: f64;
        let mut plus_sample_l: f64;
        let mut input_sample_r: f64;
        let mut low_sample_r: f64;
        let mut high_sample_r: f64;
        let mut dist_sample_r: f64;
        let mut minus_sample_r: f64;
        let mut plus_sample_r: f64;
        let gain = f64::powf(10.0, f64::from(control_louder) * 24.0 / 20.0);
        let outlevel = f64::from(control_output);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            input_sample_l *= gain;
            input_sample_r *= gain;
            if self.flip {
                self.iir_sample_al = self.iir_sample_al * 0.9 + input_sample_l * 0.1;
                low_sample_l = self.iir_sample_al;
                self.iir_sample_ar = self.iir_sample_ar * 0.9 + input_sample_r * 0.1;
                low_sample_r = self.iir_sample_ar;
            } else {
                self.iir_sample_bl = self.iir_sample_bl * 0.9 + input_sample_l * 0.1;
                low_sample_l = self.iir_sample_bl;
                self.iir_sample_br = self.iir_sample_br * 0.9 + input_sample_r * 0.1;
                low_sample_r = self.iir_sample_br;
            }
            high_sample_l = input_sample_l - low_sample_l;
            high_sample_r = input_sample_r - low_sample_r;
            self.flip = !self.flip;
            in_p2 = low_sample_l * low_sample_l;
            in_p2 = in_p2.clamp(-1.0, 1.0);
            chebyshev = 2.0 * in_p2;
            chebyshev *= self.basslev_l;
            if self.basslev_l > 0.0 {
                self.basslev_l -= bass_scaleback;
            }
            if self.basslev_l < 0.0 {
                self.basslev_l += bass_scaleback;
            }
            bridgerectifier = f64::abs(low_sample_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if low_sample_l > 0.0 {
                dist_sample_l = bridgerectifier;
            } else {
                dist_sample_l = -bridgerectifier;
            }
            minus_sample_l = low_sample_l - dist_sample_l;
            plus_sample_l = low_sample_l + dist_sample_l;
            if minus_sample_l > maxfeed_bass {
                minus_sample_l = maxfeed_bass;
            }
            if plus_sample_l > maxfeed_bass {
                plus_sample_l = maxfeed_bass;
            }
            if plus_sample_l < -maxfeed_bass {
                plus_sample_l = -maxfeed_bass;
            }
            if minus_sample_l < -maxfeed_bass {
                minus_sample_l = -maxfeed_bass;
            }
            if low_sample_l > dist_sample_l {
                self.basslev_l += minus_sample_l * add_bass_buss;
            }
            if low_sample_l < -dist_sample_l {
                self.basslev_l -= plus_sample_l * add_bass_buss;
            }
            self.basslev_l = self.basslev_l.clamp(-1.0, 1.0);
            bridgerectifier = f64::abs(low_sample_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if low_sample_l > 0.0 {
                low_sample_l = bridgerectifier;
            } else {
                low_sample_l = -bridgerectifier;
            }
            low_sample_l /= 1.0 + f64::abs(self.basslev_l * limiting_bass);
            low_sample_l += chebyshev;
            in_p2 = low_sample_r * low_sample_r;
            in_p2 = in_p2.clamp(-1.0, 1.0);
            chebyshev = 2.0 * in_p2;
            chebyshev *= self.basslev_r;
            if self.basslev_r > 0.0 {
                self.basslev_r -= bass_scaleback;
            }
            if self.basslev_r < 0.0 {
                self.basslev_r += bass_scaleback;
            }
            bridgerectifier = f64::abs(low_sample_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if low_sample_r > 0.0 {
                dist_sample_r = bridgerectifier;
            } else {
                dist_sample_r = -bridgerectifier;
            }
            minus_sample_r = low_sample_r - dist_sample_r;
            plus_sample_r = low_sample_r + dist_sample_r;
            if minus_sample_r > maxfeed_bass {
                minus_sample_r = maxfeed_bass;
            }
            if plus_sample_r > maxfeed_bass {
                plus_sample_r = maxfeed_bass;
            }
            if plus_sample_r < -maxfeed_bass {
                plus_sample_r = -maxfeed_bass;
            }
            if minus_sample_r < -maxfeed_bass {
                minus_sample_r = -maxfeed_bass;
            }
            if low_sample_r > dist_sample_r {
                self.basslev_r += minus_sample_r * add_bass_buss;
            }
            if low_sample_r < -dist_sample_r {
                self.basslev_r -= plus_sample_r * add_bass_buss;
            }
            self.basslev_r = self.basslev_r.clamp(-1.0, 1.0);
            bridgerectifier = f64::abs(low_sample_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if low_sample_r > 0.0 {
                low_sample_r = bridgerectifier;
            } else {
                low_sample_r = -bridgerectifier;
            }
            low_sample_r /= 1.0 + f64::abs(self.basslev_r * limiting_bass);
            low_sample_r += chebyshev;
            in_p2 = high_sample_l * high_sample_l;
            in_p2 = in_p2.clamp(-1.0, 1.0);
            chebyshev = 2.0 * in_p2;
            chebyshev *= self.treblev_l;
            if self.treblev_l > 0.0 {
                self.treblev_l -= treble_scaleback;
            }
            if self.treblev_l < 0.0 {
                self.treblev_l += treble_scaleback;
            }
            bridgerectifier = f64::abs(high_sample_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if high_sample_l > 0.0 {
                dist_sample_l = bridgerectifier;
            } else {
                dist_sample_l = -bridgerectifier;
            }
            minus_sample_l = high_sample_l - dist_sample_l;
            plus_sample_l = high_sample_l + dist_sample_l;
            if minus_sample_l > maxfeed_treb {
                minus_sample_l = maxfeed_treb;
            }
            if plus_sample_l > maxfeed_treb {
                plus_sample_l = maxfeed_treb;
            }
            if plus_sample_l < -maxfeed_treb {
                plus_sample_l = -maxfeed_treb;
            }
            if minus_sample_l < -maxfeed_treb {
                minus_sample_l = -maxfeed_treb;
            }
            if high_sample_l > dist_sample_l {
                self.treblev_l += minus_sample_l * add_treb_buss;
            }
            if high_sample_l < -dist_sample_l {
                self.treblev_l -= plus_sample_l * add_treb_buss;
            }
            self.treblev_l = self.treblev_l.clamp(-1.0, 1.0);
            bridgerectifier = f64::abs(high_sample_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if high_sample_l > 0.0 {
                high_sample_l = bridgerectifier;
            } else {
                high_sample_l = -bridgerectifier;
            }
            high_sample_l /= 1.0 + f64::abs(self.treblev_l * limiting_treb);
            high_sample_l += chebyshev;
            in_p2 = high_sample_r * high_sample_r;
            in_p2 = in_p2.clamp(-1.0, 1.0);
            chebyshev = 2.0 * in_p2;
            chebyshev *= self.treblev_r;
            if self.treblev_r > 0.0 {
                self.treblev_r -= treble_scaleback;
            }
            if self.treblev_r < 0.0 {
                self.treblev_r += treble_scaleback;
            }
            bridgerectifier = f64::abs(high_sample_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if high_sample_r > 0.0 {
                dist_sample_r = bridgerectifier;
            } else {
                dist_sample_r = -bridgerectifier;
            }
            minus_sample_r = high_sample_r - dist_sample_r;
            plus_sample_r = high_sample_r + dist_sample_r;
            if minus_sample_r > maxfeed_treb {
                minus_sample_r = maxfeed_treb;
            }
            if plus_sample_r > maxfeed_treb {
                plus_sample_r = maxfeed_treb;
            }
            if plus_sample_r < -maxfeed_treb {
                plus_sample_r = -maxfeed_treb;
            }
            if minus_sample_r < -maxfeed_treb {
                minus_sample_r = -maxfeed_treb;
            }
            if high_sample_r > dist_sample_r {
                self.treblev_r += minus_sample_r * add_treb_buss;
            }
            if high_sample_r < -dist_sample_r {
                self.treblev_r -= plus_sample_r * add_treb_buss;
            }
            self.treblev_r = self.treblev_r.clamp(-1.0, 1.0);
            bridgerectifier = f64::abs(high_sample_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if high_sample_r > 0.0 {
                high_sample_r = bridgerectifier;
            } else {
                high_sample_r = -bridgerectifier;
            }
            high_sample_r /= 1.0 + f64::abs(self.treblev_r * limiting_treb);
            high_sample_r += chebyshev;
            input_sample_l = low_sample_l + high_sample_l;
            input_sample_r = low_sample_r + high_sample_r;
            in_p2 = input_sample_l * input_sample_l;
            in_p2 = in_p2.clamp(-1.0, 1.0);
            chebyshev = 2.0 * in_p2;
            chebyshev *= self.cheblev_l;
            if self.cheblev_l > 0.0 {
                self.cheblev_l -= ii_rscaleback;
            }
            if self.cheblev_l < 0.0 {
                self.cheblev_l += ii_rscaleback;
            }
            bridgerectifier = f64::abs(input_sample_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_l > 0.0 {
                dist_sample_l = bridgerectifier;
            } else {
                dist_sample_l = -bridgerectifier;
            }
            minus_sample_l = input_sample_l - dist_sample_l;
            plus_sample_l = input_sample_l + dist_sample_l;
            if minus_sample_l > maxfeed {
                minus_sample_l = maxfeed;
            }
            if plus_sample_l > maxfeed {
                plus_sample_l = maxfeed;
            }
            if plus_sample_l < -maxfeed {
                plus_sample_l = -maxfeed;
            }
            if minus_sample_l < -maxfeed {
                minus_sample_l = -maxfeed;
            }
            if input_sample_l > dist_sample_l {
                self.cheblev_l += minus_sample_l * add_short_buss;
            }
            if input_sample_l < -dist_sample_l {
                self.cheblev_l -= plus_sample_l * add_short_buss;
            }
            self.cheblev_l = self.cheblev_l.clamp(-1.0, 1.0);
            bridgerectifier = f64::abs(input_sample_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_l > 0.0 {
                input_sample_l = bridgerectifier;
            } else {
                input_sample_l = -bridgerectifier;
            }
            input_sample_l /= 1.0 + f64::abs(self.cheblev_l * limiting);
            input_sample_l += chebyshev;
            in_p2 = input_sample_r * input_sample_r;
            in_p2 = in_p2.clamp(-1.0, 1.0);
            chebyshev = 2.0 * in_p2;
            chebyshev *= self.cheblev_r;
            if self.cheblev_r > 0.0 {
                self.cheblev_r -= ii_rscaleback;
            }
            if self.cheblev_r < 0.0 {
                self.cheblev_r += ii_rscaleback;
            }
            bridgerectifier = f64::abs(input_sample_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_r > 0.0 {
                dist_sample_r = bridgerectifier;
            } else {
                dist_sample_r = -bridgerectifier;
            }
            minus_sample_r = input_sample_r - dist_sample_r;
            plus_sample_r = input_sample_r + dist_sample_r;
            if minus_sample_r > maxfeed {
                minus_sample_r = maxfeed;
            }
            if plus_sample_r > maxfeed {
                plus_sample_r = maxfeed;
            }
            if plus_sample_r < -maxfeed {
                plus_sample_r = -maxfeed;
            }
            if minus_sample_r < -maxfeed {
                minus_sample_r = -maxfeed;
            }
            if input_sample_r > dist_sample_r {
                self.cheblev_r += minus_sample_r * add_short_buss;
            }
            if input_sample_r < -dist_sample_r {
                self.cheblev_r -= plus_sample_r * add_short_buss;
            }
            self.cheblev_r = self.cheblev_r.clamp(-1.0, 1.0);
            bridgerectifier = f64::abs(input_sample_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_r > 0.0 {
                input_sample_r = bridgerectifier;
            } else {
                input_sample_r = -bridgerectifier;
            }
            input_sample_r /= 1.0 + f64::abs(self.cheblev_r * limiting);
            input_sample_r += chebyshev;
            if outlevel < 1.0 {
                input_sample_l *= outlevel;
                input_sample_r *= outlevel;
            }
            input_sample_l = input_sample_l.clamp(-0.95, 0.95);
            input_sample_r = input_sample_r.clamp(-0.95, 0.95);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
