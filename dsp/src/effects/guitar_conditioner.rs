//! GuitarConditioner · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("GuitarConditioner", "rsgcon", &[]);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    fp_flip: bool,
    last_sample_tl: f64,
    last_sample_bl: f64,
    iir_sample_tal: f64,
    iir_sample_tbl: f64,
    iir_sample_bal: f64,
    iir_sample_bbl: f64,
    last_sample_tr: f64,
    last_sample_br: f64,
    iir_sample_tar: f64,
    iir_sample_tbr: f64,
    iir_sample_bar: f64,
    iir_sample_bbr: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            fp_flip: true,
            last_sample_tl: 0.0,
            last_sample_bl: 0.0,
            iir_sample_tal: 0.0,
            iir_sample_tbl: 0.0,
            iir_sample_bal: 0.0,
            iir_sample_bbl: 0.0,
            last_sample_tr: 0.0,
            last_sample_br: 0.0,
            iir_sample_tar: 0.0,
            iir_sample_tbr: 0.0,
            iir_sample_bar: 0.0,
            iir_sample_bbr: 0.0,
        }
    }
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let overallscale = crate::math::scale(sample_rate);
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut treble_l: f64;
        let mut bass_l: f64;
        let mut treble_r: f64;
        let mut bass_r: f64;
        let mut iir_treble: f64 = 0.287496 / overallscale;
        let mut iir_bass: f64 = 0.085184 / overallscale;
        iir_treble += iir_treble;
        iir_bass += iir_bass;
        let tight_bass: f64 = 0.6666666666;
        let tight_treble: f64 = -0.3333333333;
        let mut offset: f64;
        let mut clamp: f64;
        let thresh_treble: f64 = 0.0081 / overallscale;
        let thresh_bass: f64 = 0.0256 / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            treble_l = {
                bass_l = input_sample_l;
                bass_l
            };
            treble_r = {
                bass_r = input_sample_r;
                bass_r
            };
            treble_l += treble_l;
            treble_r += treble_r;
            offset = 1.0 + tight_treble + (1.0 - f64::abs(treble_l)) * tight_treble;
            offset = offset.clamp(0.0, 1.0);
            if self.fp_flip {
                self.iir_sample_tal = self.iir_sample_tal * (1.0 - offset * iir_treble)
                    + treble_l * (offset * iir_treble);
                treble_l -= self.iir_sample_tal;
            } else {
                self.iir_sample_tbl = self.iir_sample_tbl * (1.0 - offset * iir_treble)
                    + treble_l * (offset * iir_treble);
                treble_l -= self.iir_sample_tbl;
            }
            offset = 1.0 + tight_treble + (1.0 - f64::abs(treble_r)) * tight_treble;
            offset = offset.clamp(0.0, 1.0);
            if self.fp_flip {
                self.iir_sample_tar = self.iir_sample_tar * (1.0 - offset * iir_treble)
                    + treble_r * (offset * iir_treble);
                treble_r -= self.iir_sample_tar;
            } else {
                self.iir_sample_tbr = self.iir_sample_tbr * (1.0 - offset * iir_treble)
                    + treble_r * (offset * iir_treble);
                treble_r -= self.iir_sample_tbr;
            }
            offset = 1.0 - tight_bass + f64::abs(bass_l) * tight_bass;
            offset = offset.clamp(0.0, 1.0);
            if self.fp_flip {
                self.iir_sample_bal =
                    self.iir_sample_bal * (1.0 - offset * iir_bass) + bass_l * (offset * iir_bass);
                bass_l -= self.iir_sample_bal;
            } else {
                self.iir_sample_bbl =
                    self.iir_sample_bbl * (1.0 - offset * iir_bass) + bass_l * (offset * iir_bass);
                bass_l -= self.iir_sample_bbl;
            }
            offset = 1.0 - tight_bass + f64::abs(bass_r) * tight_bass;
            offset = offset.clamp(0.0, 1.0);
            if self.fp_flip {
                self.iir_sample_bar =
                    self.iir_sample_bar * (1.0 - offset * iir_bass) + bass_r * (offset * iir_bass);
                bass_r -= self.iir_sample_bar;
            } else {
                self.iir_sample_bbr =
                    self.iir_sample_bbr * (1.0 - offset * iir_bass) + bass_r * (offset * iir_bass);
                bass_r -= self.iir_sample_bbr;
            }
            input_sample_l = treble_l;
            clamp = input_sample_l - self.last_sample_tl;
            if clamp > thresh_treble {
                treble_l = self.last_sample_tl + thresh_treble;
            }
            if -clamp > thresh_treble {
                treble_l = self.last_sample_tl - thresh_treble;
            }
            self.last_sample_tl = treble_l;
            input_sample_r = treble_r;
            clamp = input_sample_r - self.last_sample_tr;
            if clamp > thresh_treble {
                treble_r = self.last_sample_tr + thresh_treble;
            }
            if -clamp > thresh_treble {
                treble_r = self.last_sample_tr - thresh_treble;
            }
            self.last_sample_tr = treble_r;
            input_sample_l = bass_l;
            clamp = input_sample_l - self.last_sample_bl;
            if clamp > thresh_bass {
                bass_l = self.last_sample_bl + thresh_bass;
            }
            if -clamp > thresh_bass {
                bass_l = self.last_sample_bl - thresh_bass;
            }
            self.last_sample_bl = bass_l;
            input_sample_r = bass_r;
            clamp = input_sample_r - self.last_sample_br;
            if clamp > thresh_bass {
                bass_r = self.last_sample_br + thresh_bass;
            }
            if -clamp > thresh_bass {
                bass_r = self.last_sample_br - thresh_bass;
            }
            self.last_sample_br = bass_r;
            input_sample_l = treble_l + bass_l;
            input_sample_r = treble_r + bass_r;
            self.fp_flip = !self.fp_flip;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
