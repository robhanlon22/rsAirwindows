//! PeaksOnly · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PeaksOnly", "rspeko", &[]);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    a_l: Box<[f64]>,
    b_l: Box<[f64]>,
    c_l: Box<[f64]>,
    d_l: Box<[f64]>,
    a_r: Box<[f64]>,
    b_r: Box<[f64]>,
    c_r: Box<[f64]>,
    d_r: Box<[f64]>,
    ax: i32,
    bx: i32,
    cx: i32,
    dx: i32,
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
            a_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_l), 0.0, 1503),
            b_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.b_l), 0.0, 1503),
            c_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.c_l), 0.0, 1503),
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 1503),
            a_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_r), 0.0, 1503),
            b_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.b_r), 0.0, 1503),
            c_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.c_r), 0.0, 1503),
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 1503),
            ax: 1,
            bx: 1,
            cx: 1,
            dx: 1,
        }
    }
}

impl Kernel<0> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let overallscale = crate::math::scale(sample_rate);
        let am: i32 = (149.0 * overallscale) as i32;
        let bm: i32 = (179.0 * overallscale) as i32;
        let cm: i32 = (191.0 * overallscale) as i32;
        let dm: i32 = (223.0 * overallscale) as i32;
        let mut allpasstemp: i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = f64::asin(input_sample_r);
            allpasstemp = self.ax - 1;
            if allpasstemp < 0 || allpasstemp > am {
                allpasstemp = am;
            }
            input_sample_l -= self.a_l[allpasstemp as usize] * 0.5;
            input_sample_r -= self.a_r[allpasstemp as usize] * 0.5;
            self.a_l[self.ax as usize] = input_sample_l;
            self.a_r[self.ax as usize] = input_sample_r;
            input_sample_l *= 0.5;
            input_sample_r *= 0.5;
            self.ax -= 1;
            if self.ax < 0 || self.ax > am {
                self.ax = am;
            }
            input_sample_l += self.a_l[self.ax as usize];
            input_sample_r += self.a_r[self.ax as usize];
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = f64::asin(input_sample_r);
            allpasstemp = self.bx - 1;
            if allpasstemp < 0 || allpasstemp > bm {
                allpasstemp = bm;
            }
            input_sample_l -= self.b_l[allpasstemp as usize] * 0.5;
            input_sample_r -= self.b_r[allpasstemp as usize] * 0.5;
            self.b_l[self.bx as usize] = input_sample_l;
            self.b_r[self.bx as usize] = input_sample_r;
            input_sample_l *= 0.5;
            input_sample_r *= 0.5;
            self.bx -= 1;
            if self.bx < 0 || self.bx > bm {
                self.bx = bm;
            }
            input_sample_l += self.b_l[self.bx as usize];
            input_sample_r += self.b_r[self.bx as usize];
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = f64::asin(input_sample_r);
            allpasstemp = self.cx - 1;
            if allpasstemp < 0 || allpasstemp > cm {
                allpasstemp = cm;
            }
            input_sample_l -= self.c_l[allpasstemp as usize] * 0.5;
            input_sample_r -= self.c_r[allpasstemp as usize] * 0.5;
            self.c_l[self.cx as usize] = input_sample_l;
            self.c_r[self.cx as usize] = input_sample_r;
            input_sample_l *= 0.5;
            input_sample_r *= 0.5;
            self.cx -= 1;
            if self.cx < 0 || self.cx > cm {
                self.cx = cm;
            }
            input_sample_l += self.c_l[self.cx as usize];
            input_sample_r += self.c_r[self.cx as usize];
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = f64::asin(input_sample_r);
            allpasstemp = self.dx - 1;
            if allpasstemp < 0 || allpasstemp > dm {
                allpasstemp = dm;
            }
            input_sample_l -= self.d_l[allpasstemp as usize] * 0.5;
            input_sample_r -= self.d_r[allpasstemp as usize] * 0.5;
            self.d_l[self.dx as usize] = input_sample_l;
            self.d_r[self.dx as usize] = input_sample_r;
            input_sample_l *= 0.5;
            input_sample_r *= 0.5;
            self.dx -= 1;
            if self.dx < 0 || self.dx > dm {
                self.dx = dm;
            }
            input_sample_l += self.d_l[self.dx as usize];
            input_sample_r += self.d_r[self.dx as usize];
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = f64::asin(input_sample_r);
            input_sample_l *= 0.63679;
            input_sample_r *= 0.63679;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
