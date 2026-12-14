//! Doublelay · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Doublelay",
    "rsdbla",
    &[
        Parameter::new("Detune", 0.2).linear(-1.0, 1.0),
        Parameter::new("Delay L", 0.1).unit("sec"),
        Parameter::new("Delay R", 0.2).unit("sec"),
        Parameter::new("Feedbk", 0.0),
        Parameter::new("Dry/Wet", 0.6),
    ],
);

#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    dcount: i32,
    p_l: Box<[f64]>,
    p_r: Box<[f64]>,
    gcount_l: i32,
    lastcount_l: i32,
    gcount_r: i32,
    lastcount_r: i32,
    prevwidth: i32,
    tracking_l: [f64; 9],
    temp_l: [f64; 9],
    position_l: [f64; 9],
    lastposition_l: [f64; 9],
    tracking_r: [f64; 9],
    temp_r: [f64; 9],
    position_r: [f64; 9],
    lastposition_r: [f64; 9],
    active_l: i32,
    bestsplice_l: i32,
    active_r: i32,
    bestsplice_r: i32,
    feedback_l: f64,
    feedback_r: f64,
    bestyet_l: f64,
    bestyet_r: f64,
    air_prev_l: f64,
    air_even_l: f64,
    air_odd_l: f64,
    air_factor_l: f64,
    air_prev_r: f64,
    air_even_r: f64,
    air_odd_r: f64,
    air_factor_r: f64,
    flip: bool,
    last_ref_l: [f64; 7],
    last_ref_r: [f64; 7],
    cycle: i32,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 48010),
            d_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_r), 0.0, 48010),
            dcount: 0,
            p_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.p_l), 0.0, 5010),
            p_r: crate::buffer(old.map(|s| &mut s.p_r), 0.0, 5010),
            gcount_l: 0,
            lastcount_l: 0,
            gcount_r: 0,
            lastcount_r: 0,
            prevwidth: 0,
            tracking_l: [0.0; 9],
            temp_l: [0.0; 9],
            position_l: [0.0; 9],
            lastposition_l: [0.0; 9],
            tracking_r: [0.0; 9],
            temp_r: [0.0; 9],
            position_r: [0.0; 9],
            lastposition_r: [0.0; 9],
            active_l: 0,
            bestsplice_l: 4,
            active_r: 0,
            bestsplice_r: 4,
            feedback_l: 0.0,
            feedback_r: 0.0,
            bestyet_l: 1.0,
            bestyet_r: 1.0,
            air_prev_l: 0.0,
            air_even_l: 0.0,
            air_odd_l: 0.0,
            air_factor_l: 0.0,
            air_prev_r: 0.0,
            air_even_r: 0.0,
            air_odd_r: 0.0,
            air_factor_r: 0.0,
            flip: false,
            last_ref_l: [0.0; 7],
            last_ref_r: [0.0; 7],
            cycle: 0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_detune, control_delay_l, control_delay_r, control_feedbk, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let mut delay_trim: f64 = f64::from(sample_rate as f32 / cycle_end as f32) / 48001.0;
        delay_trim = delay_trim.clamp(0.0, 0.99999);
        let mut trim = f64::from(control_detune) * 2.0 - 1.0;
        trim *= f64::abs(trim);
        trim /= 40.0;
        let mut speed_l: f64 = trim + 1.0;
        let mut speed_r: f64 = -trim + 1.0;
        if speed_l < 0.0 {
            speed_l = 0.0;
        }
        if speed_r < 0.0 {
            speed_r = 0.0;
        }
        let delay_l: i32 = (control_delay_l * ((48000.0 * delay_trim) as i32) as f32) as i32;
        let delay_r: i32 = (control_delay_r * ((48000.0 * delay_trim) as i32) as f32) as i32;
        let adjust: f64 = 1100.0;
        let width: i32 = 2300;
        if self.prevwidth != width {
            self.position_l[0] = 0.0;
            self.position_l[1] = f64::from(width / 3);
            self.position_l[2] = f64::from(i32::wrapping_mul(width / 3, 2));
            self.position_l[3] = f64::from(width / 5);
            self.position_l[4] = f64::from(i32::wrapping_mul(width / 5, 2));
            self.position_l[5] = f64::from(i32::wrapping_mul(width / 5, 3));
            self.position_l[6] = f64::from(i32::wrapping_mul(width / 5, 4));
            self.position_l[7] = f64::from(width / 2);
            self.position_r[0] = 0.0;
            self.position_r[1] = f64::from(width / 3);
            self.position_r[2] = f64::from(i32::wrapping_mul(width / 3, 2));
            self.position_r[3] = f64::from(width / 5);
            self.position_r[4] = f64::from(i32::wrapping_mul(width / 5, 2));
            self.position_r[5] = f64::from(i32::wrapping_mul(width / 5, 3));
            self.position_r[6] = f64::from(i32::wrapping_mul(width / 5, 4));
            self.position_r[7] = f64::from(width / 2);
            self.prevwidth = width;
        }
        let feedback_direct = f64::from(control_feedbk) * 0.6180339887498949;
        let feedback_cross = f64::from(control_feedbk) * (1.0 - 0.6180339887498949);
        let wet = f64::from(control_dry_wet);
        let mut gplus_l: i32;
        let mut lastplus_l: i32;
        let mut gplus_r: i32;
        let mut lastplus_r: i32;
        let mut posplus_l: f64;
        let mut lastposplus_l: f64;
        let mut posplus_r: f64;
        let mut lastposplus_r: f64;
        let mut depth: f64;
        let mut crossfade: f64;
        let mut count: i32;
        let mut bcount_l: i32;
        let mut bcount_r: i32;
        let mut base: i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.cycle += 1;
            if self.cycle == cycle_end {
                let dry_sample_l: f64 = input_sample_l;
                let dry_sample_r: f64 = input_sample_r;
                self.air_factor_l = self.air_prev_l - input_sample_l;
                if self.flip {
                    self.air_even_l += self.air_factor_l;
                    self.air_odd_l -= self.air_factor_l;
                    self.air_factor_l = self.air_even_l;
                } else {
                    self.air_odd_l += self.air_factor_l;
                    self.air_even_l -= self.air_factor_l;
                    self.air_factor_l = self.air_odd_l;
                }
                self.air_odd_l =
                    (self.air_odd_l - (self.air_odd_l - self.air_even_l) / 256.0) / 1.0001;
                self.air_even_l =
                    (self.air_even_l - (self.air_even_l - self.air_odd_l) / 256.0) / 1.0001;
                self.air_prev_l = input_sample_l;
                input_sample_l += self.air_factor_l;
                self.air_factor_r = self.air_prev_r - input_sample_r;
                if self.flip {
                    self.air_even_r += self.air_factor_r;
                    self.air_odd_r -= self.air_factor_r;
                    self.air_factor_r = self.air_even_r;
                } else {
                    self.air_odd_r += self.air_factor_r;
                    self.air_even_r -= self.air_factor_r;
                    self.air_factor_r = self.air_odd_r;
                }
                self.air_odd_r =
                    (self.air_odd_r - (self.air_odd_r - self.air_even_r) / 256.0) / 1.0001;
                self.air_even_r =
                    (self.air_even_r - (self.air_even_r - self.air_odd_r) / 256.0) / 1.0001;
                self.air_prev_r = input_sample_r;
                input_sample_r += self.air_factor_r;
                self.flip = !self.flip;
                input_sample_l += self.feedback_l * feedback_direct;
                input_sample_r += self.feedback_r * feedback_direct;
                input_sample_l += self.feedback_r * feedback_cross;
                input_sample_r += self.feedback_l * feedback_cross;
                if self.dcount < 1 || self.dcount > 48005 {
                    self.dcount = 48005;
                }
                count = self.dcount;
                self.d_l[count as usize] = input_sample_l;
                self.d_r[count as usize] = input_sample_r;
                input_sample_l = self.d_l[(count + delay_l
                    - (if count + delay_l > 48005 { 48005 } else { 0 }))
                    as usize];
                input_sample_r = self.d_r[(count + delay_r
                    - (if count + delay_r > 48005 { 48005 } else { 0 }))
                    as usize];
                self.dcount -= 1;
                self.gcount_l += 1;
                self.gcount_r += 1;
                {
                    count = 0;
                    while count < 8 {
                        self.position_l[count as usize] += speed_l;
                        self.position_r[count as usize] += speed_r;
                        count += 1;
                    }
                }
                gplus_l = self.gcount_l + adjust as i32;
                lastplus_l = self.lastcount_l + adjust as i32;
                if gplus_l > width {
                    gplus_l = i32::wrapping_sub(gplus_l, width);
                }
                if lastplus_l > width {
                    lastplus_l = i32::wrapping_sub(lastplus_l, width);
                }
                gplus_r = self.gcount_r + adjust as i32;
                lastplus_r = self.lastcount_r + adjust as i32;
                if gplus_r > width {
                    gplus_r = i32::wrapping_sub(gplus_r, width);
                }
                if lastplus_r > width {
                    lastplus_r = i32::wrapping_sub(lastplus_r, width);
                }
                if self.tracking_l[self.active_l as usize] == 0.0 {
                    posplus_l = self.position_l[self.active_l as usize] + adjust;
                    lastposplus_l = self.lastposition_l[self.active_l as usize] + adjust;
                    if posplus_l > f64::from(width) {
                        posplus_l -= f64::from(width);
                    }
                    if lastposplus_l > f64::from(width) {
                        lastposplus_l -= f64::from(width);
                    }
                    if f64::from(gplus_l) > self.position_l[self.active_l as usize]
                        && f64::from(lastplus_l) < self.lastposition_l[self.active_l as usize]
                    {
                        self.tracking_l[self.active_l as usize] = 1.0;
                    }
                    if posplus_l > f64::from(self.gcount_l)
                        && lastposplus_l < f64::from(self.lastcount_l)
                    {
                        self.tracking_l[self.active_l as usize] = 1.0;
                    }
                }
                if self.tracking_r[self.active_r as usize] == 0.0 {
                    posplus_r = self.position_r[self.active_r as usize] + adjust;
                    lastposplus_r = self.lastposition_r[self.active_r as usize] + adjust;
                    if posplus_r > f64::from(width) {
                        posplus_r -= f64::from(width);
                    }
                    if lastposplus_r > f64::from(width) {
                        lastposplus_r -= f64::from(width);
                    }
                    if f64::from(gplus_r) > self.position_r[self.active_r as usize]
                        && f64::from(lastplus_r) < self.lastposition_r[self.active_r as usize]
                    {
                        self.tracking_r[self.active_r as usize] = 1.0;
                    }
                    if posplus_r > f64::from(self.gcount_r)
                        && lastposplus_r < f64::from(self.lastcount_r)
                    {
                        self.tracking_r[self.active_r as usize] = 1.0;
                    }
                }
                {
                    count = 0;
                    while count < 8 {
                        if self.position_l[count as usize] > f64::from(width) {
                            self.position_l[count as usize] -= f64::from(width);
                        }
                        if self.position_r[count as usize] > f64::from(width) {
                            self.position_r[count as usize] -= f64::from(width);
                        }
                        self.lastposition_l[count as usize] = self.position_l[count as usize];
                        self.lastposition_r[count as usize] = self.position_r[count as usize];
                        count += 1;
                    }
                }
                if self.gcount_l < 0 || self.gcount_l > width {
                    self.gcount_l = i32::wrapping_sub(self.gcount_l, width);
                }
                self.lastcount_l = {
                    bcount_l = self.gcount_l;
                    bcount_l
                };
                if self.gcount_r < 0 || self.gcount_r > width {
                    self.gcount_r = i32::wrapping_sub(self.gcount_r, width);
                }
                self.lastcount_r = {
                    bcount_r = self.gcount_r;
                    bcount_r
                };
                self.p_l[(bcount_l + width) as usize] = {
                    self.p_l[bcount_l as usize] = input_sample_l;
                    self.p_l[bcount_l as usize]
                };
                self.p_r[(bcount_r + width) as usize] = {
                    self.p_r[bcount_r as usize] = input_sample_r;
                    self.p_r[bcount_r as usize]
                };
                {
                    count = 0;
                    while count < 8 {
                        base = f64::floor(self.position_l[count as usize]) as i32;
                        self.temp_l[count as usize] = self.p_l[base as usize]
                            * (1.0 - (self.position_l[count as usize] - f64::from(base)));
                        self.temp_l[count as usize] += self.p_l[(base + 1) as usize];
                        self.temp_l[count as usize] += self.p_l[(base + 2) as usize]
                            * (self.position_l[count as usize] - f64::from(base));
                        self.temp_l[count as usize] -= (self.p_l[base as usize]
                            - self.p_l[(base + 1) as usize]
                            - (self.p_l[(base + 1) as usize] - self.p_l[(base + 2) as usize]))
                            / 50.0;
                        self.temp_l[count as usize] /= 2.0;
                        base = f64::floor(self.position_r[count as usize]) as i32;
                        self.temp_r[count as usize] = self.p_r[base as usize]
                            * (1.0 - (self.position_r[count as usize] - f64::from(base)));
                        self.temp_r[count as usize] += self.p_r[(base + 1) as usize];
                        self.temp_r[count as usize] += self.p_r[(base + 2) as usize]
                            * (self.position_r[count as usize] - f64::from(base));
                        self.temp_r[count as usize] -= (self.p_r[base as usize]
                            - self.p_r[(base + 1) as usize]
                            - (self.p_r[(base + 1) as usize] - self.p_r[(base + 2) as usize]))
                            / 50.0;
                        self.temp_r[count as usize] /= 2.0;
                        count += 1;
                    }
                }
                if self.tracking_l[self.active_l as usize] > 0.0 {
                    crossfade = f64::sin(self.tracking_l[self.bestsplice_l as usize] * 1.57);
                    input_sample_l = self.temp_l[self.active_l as usize] * crossfade
                        + self.temp_l[self.bestsplice_l as usize] * (1.0 - crossfade);
                    {
                        count = 0;
                        while count < 8 {
                            depth = 0.5
                                - f64::abs(
                                    self.temp_l[self.active_l as usize]
                                        - self.temp_l[count as usize],
                                );
                            if depth > 0.0 && count != self.active_l {
                                self.tracking_l[count as usize] -= depth / adjust;
                                self.bestsplice_l = count;
                            }
                            count += 1;
                        }
                    }
                    self.bestyet_l = 1.0;
                    {
                        count = 0;
                        while count < 8 {
                            if self.tracking_l[count as usize] < self.bestyet_l
                                && count != self.active_l
                            {
                                self.bestsplice_l = count;
                                self.bestyet_l = self.tracking_l[count as usize];
                            }
                            count += 1;
                        }
                    }
                    if self.tracking_l[self.bestsplice_l as usize] < 0.0 {
                        {
                            count = 0;
                            while count < 8 {
                                self.tracking_l[count as usize] = 1.0;
                                count += 1;
                            }
                        }
                        self.active_l = self.bestsplice_l;
                        self.tracking_l[self.active_l as usize] = 0.0;
                    }
                } else {
                    input_sample_l = self.temp_l[self.active_l as usize];
                }
                if self.tracking_r[self.active_r as usize] > 0.0 {
                    crossfade = f64::sin(self.tracking_r[self.bestsplice_r as usize] * 1.57);
                    input_sample_r = self.temp_r[self.active_r as usize] * crossfade
                        + self.temp_r[self.bestsplice_r as usize] * (1.0 - crossfade);
                    {
                        count = 0;
                        while count < 8 {
                            depth = 0.5
                                - f64::abs(
                                    self.temp_r[self.active_r as usize]
                                        - self.temp_r[count as usize],
                                );
                            if depth > 0.0 && count != self.active_r {
                                self.tracking_r[count as usize] -= depth / adjust;
                                self.bestsplice_r = count;
                            }
                            count += 1;
                        }
                    }
                    self.bestyet_r = 1.0;
                    {
                        count = 0;
                        while count < 8 {
                            if self.tracking_r[count as usize] < self.bestyet_r
                                && count != self.active_r
                            {
                                self.bestsplice_r = count;
                                self.bestyet_r = self.tracking_r[count as usize];
                            }
                            count += 1;
                        }
                    }
                    if self.tracking_r[self.bestsplice_r as usize] < 0.0 {
                        {
                            count = 0;
                            while count < 8 {
                                self.tracking_r[count as usize] = 1.0;
                                count += 1;
                            }
                        }
                        self.active_r = self.bestsplice_r;
                        self.tracking_r[self.active_r as usize] = 0.0;
                    }
                } else {
                    input_sample_r = self.temp_r[self.active_r as usize];
                }
                self.feedback_l = input_sample_l;
                self.feedback_r = input_sample_r;
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
                if cycle_end == 4 {
                    self.last_ref_l[0] = self.last_ref_l[4];
                    self.last_ref_l[2] = (self.last_ref_l[0] + input_sample_l) / 2.0;
                    self.last_ref_l[1] = (self.last_ref_l[0] + self.last_ref_l[2]) / 2.0;
                    self.last_ref_l[3] = (self.last_ref_l[2] + input_sample_l) / 2.0;
                    self.last_ref_l[4] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[4];
                    self.last_ref_r[2] = (self.last_ref_r[0] + input_sample_r) / 2.0;
                    self.last_ref_r[1] = (self.last_ref_r[0] + self.last_ref_r[2]) / 2.0;
                    self.last_ref_r[3] = (self.last_ref_r[2] + input_sample_r) / 2.0;
                    self.last_ref_r[4] = input_sample_r;
                }
                if cycle_end == 3 {
                    self.last_ref_l[0] = self.last_ref_l[3];
                    self.last_ref_l[2] =
                        (self.last_ref_l[0] + self.last_ref_l[0] + input_sample_l) / 3.0;
                    self.last_ref_l[1] =
                        (self.last_ref_l[0] + input_sample_l + input_sample_l) / 3.0;
                    self.last_ref_l[3] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[3];
                    self.last_ref_r[2] =
                        (self.last_ref_r[0] + self.last_ref_r[0] + input_sample_r) / 3.0;
                    self.last_ref_r[1] =
                        (self.last_ref_r[0] + input_sample_r + input_sample_r) / 3.0;
                    self.last_ref_r[3] = input_sample_r;
                }
                if cycle_end == 2 {
                    self.last_ref_l[0] = self.last_ref_l[2];
                    self.last_ref_l[1] = (self.last_ref_l[0] + input_sample_l) / 2.0;
                    self.last_ref_l[2] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[2];
                    self.last_ref_r[1] = (self.last_ref_r[0] + input_sample_r) / 2.0;
                    self.last_ref_r[2] = input_sample_r;
                }
                if cycle_end == 1 {
                    self.last_ref_l[0] = input_sample_l;
                    self.last_ref_r[0] = input_sample_r;
                }
                self.cycle = 0;
                input_sample_l = self.last_ref_l[self.cycle as usize];
                input_sample_r = self.last_ref_r[self.cycle as usize];
            } else {
                input_sample_l = self.last_ref_l[self.cycle as usize];
                input_sample_r = self.last_ref_r[self.cycle as usize];
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
