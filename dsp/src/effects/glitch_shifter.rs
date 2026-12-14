//! GlitchShifter · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "GlitchShifter",
    "rsglit",
    &[
        Parameter::new("Note", 0.5)
            .curve(|x| (x * 24.999).trunc() - 12.0)
            .unit("semi"),
        Parameter::new("Trim", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tighten", 0.5),
        Parameter::new("Feedbck", 0.0),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

#[derive(Debug)]
struct State {
    p_l: Box<[i32]>,
    offset_l: Box<[i32]>,
    pastzero_l: Box<[i32]>,
    previous_l: Box<[i32]>,
    third_l: Box<[i32]>,
    fourth_l: Box<[i32]>,
    temp_l: i32,
    lasttemp_l: i32,
    thirdtemp_l: i32,
    fourthtemp_l: i32,
    sincezerocross_l: i32,
    crosses_l: i32,
    realzeroes_l: i32,
    position_l: f64,
    splicing_l: bool,
    air_prev_l: f64,
    air_even_l: f64,
    air_odd_l: f64,
    air_factor_l: f64,
    p_r: Box<[i32]>,
    offset_r: Box<[i32]>,
    pastzero_r: Box<[i32]>,
    previous_r: Box<[i32]>,
    third_r: Box<[i32]>,
    fourth_r: Box<[i32]>,
    temp_r: i32,
    lasttemp_r: i32,
    thirdtemp_r: i32,
    fourthtemp_r: i32,
    sincezerocross_r: i32,
    crosses_r: i32,
    realzeroes_r: i32,
    position_r: f64,
    splicing_r: bool,
    air_prev_r: f64,
    air_even_r: f64,
    air_odd_r: f64,
    air_factor_r: f64,
    gcount: i32,
    lastwidth: i32,
    flip: bool,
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
            p_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.p_l), 0, 131076),
            offset_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.offset_l), 0, 258),
            pastzero_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.pastzero_l), 0, 258),
            previous_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.previous_l), 0, 258),
            third_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.third_l), 0, 258),
            fourth_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.fourth_l), 0, 258),
            temp_l: 0,
            lasttemp_l: 0,
            thirdtemp_l: 0,
            fourthtemp_l: 0,
            sincezerocross_l: 0,
            crosses_l: 0,
            realzeroes_l: 0,
            position_l: 0.0,
            splicing_l: false,
            air_prev_l: 0.0,
            air_even_l: 0.0,
            air_odd_l: 0.0,
            air_factor_l: 0.0,
            p_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.p_r), 0, 131076),
            offset_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.offset_r), 0, 258),
            pastzero_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.pastzero_r), 0, 258),
            previous_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.previous_r), 0, 258),
            third_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.third_r), 0, 258),
            fourth_r: crate::buffer(old.map(|s| &mut s.fourth_r), 0, 258),
            temp_r: 0,
            lasttemp_r: 0,
            thirdtemp_r: 0,
            fourthtemp_r: 0,
            sincezerocross_r: 0,
            crosses_r: 0,
            realzeroes_r: 0,
            position_r: 0.0,
            splicing_r: false,
            air_prev_r: 0.0,
            air_even_r: 0.0,
            air_odd_r: 0.0,
            air_factor_r: 0.0,
            gcount: 0,
            lastwidth: 16386,
            flip: false,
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
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_note, control_trim, control_tighten, control_feedbck, control_dry_wet] =
            params;
        let note = i32::wrapping_sub((f64::from(control_note) * 24.999) as i32, 12);
        let trim = f64::from(control_trim) * 2.0 - 1.0;
        let mut speed: f64 = 1.0 / 12.0 * f64::from(note) + trim;
        if speed < 0.0 {
            speed *= 0.5;
        }
        let width: i32 = (65536.0
            - (1.0 - f64::powf(f64::from(1.0f32 - control_tighten), 2.0)) * 65530.0)
            as i32;
        let bias = f64::powf(f64::from(control_tighten), 3.0);
        let feedback = f64::from(control_feedbck) / 1.5;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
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
            self.air_odd_l = (self.air_odd_l - (self.air_odd_l - self.air_even_l) / 256.0) / 1.0001;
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
            self.air_odd_r = (self.air_odd_r - (self.air_odd_r - self.air_even_r) / 256.0) / 1.0001;
            self.air_even_r =
                (self.air_even_r - (self.air_even_r - self.air_odd_r) / 256.0) / 1.0001;
            self.air_prev_r = input_sample_r;
            input_sample_r += self.air_factor_r;
            self.flip = !self.flip;
            if self.lastwidth != width {
                self.crosses_l = 0;
                self.realzeroes_l = 0;
                self.crosses_r = 0;
                self.realzeroes_r = 0;
                self.lastwidth = width;
            }
            self.gcount += 1;
            if self.gcount < 0 || self.gcount > width {
                self.gcount = 0;
            }
            let mut count: i32 = self.gcount;
            let mut countone = i32::wrapping_sub(count, 1);
            let mut counttwo = i32::wrapping_sub(count, 2);
            while count < 0 {
                count = i32::wrapping_add(count, width);
            }
            while countone < 0 {
                countone = i32::wrapping_add(countone, width);
            }
            while counttwo < 0 {
                counttwo = i32::wrapping_add(counttwo, width);
            }
            while count > width {
                count = i32::wrapping_sub(count, width);
            }
            while countone > width {
                countone = i32::wrapping_sub(countone, width);
            }
            while counttwo > width {
                counttwo = i32::wrapping_sub(counttwo, width);
            }
            self.p_l[i32::wrapping_add(count, width) as usize] = {
                self.p_l[count as usize] =
                    (input_sample_l * 8388352.0 + f64::from(self.lasttemp_l) * feedback) as i32;
                self.p_l[count as usize]
            };
            self.p_r[i32::wrapping_add(count, width) as usize] = {
                self.p_r[count as usize] =
                    (input_sample_r * 8388352.0 + f64::from(self.lasttemp_r) * feedback) as i32;
                self.p_r[count as usize]
            };
            if self.p_l[countone as usize] > 0 && self.p_l[count as usize] < 0
                || self.p_l[countone as usize] < 0 && self.p_l[count as usize] > 0
            {
                self.crosses_l += 1;
                self.realzeroes_l += 1;
                if self.crosses_l > 256 {
                    self.crosses_l = 0;
                }
                if self.realzeroes_l > 256 {
                    self.realzeroes_l = 256;
                }
                self.offset_l[self.crosses_l as usize] = count;
                self.pastzero_l[self.crosses_l as usize] = self.p_l[count as usize];
                self.previous_l[self.crosses_l as usize] = self.p_l[countone as usize];
                self.third_l[self.crosses_l as usize] = self.p_l[counttwo as usize];
            }
            if self.p_r[countone as usize] > 0 && self.p_r[count as usize] < 0
                || self.p_r[countone as usize] < 0 && self.p_r[count as usize] > 0
            {
                self.crosses_r += 1;
                self.realzeroes_r += 1;
                if self.crosses_r > 256 {
                    self.crosses_r = 0;
                }
                if self.realzeroes_r > 256 {
                    self.realzeroes_r = 256;
                }
                self.offset_r[self.crosses_r as usize] = count;
                self.pastzero_r[self.crosses_r as usize] = self.p_r[count as usize];
                self.previous_r[self.crosses_r as usize] = self.p_r[countone as usize];
                self.third_r[self.crosses_r as usize] = self.p_r[counttwo as usize];
            }
            self.position_l -= speed;
            if self.position_l > f64::from(width) {
                if self.realzeroes_l > 0 {
                    self.position_l = 0.0;
                    let mut diff: f64 = 99999999.0;
                    let mut best: i32 = 0;
                    let mut scan: i32;
                    {
                        scan = i32::wrapping_sub(self.realzeroes_l, 1);
                        while scan >= 0 {
                            let mut scanone = i32::wrapping_add(scan, self.crosses_l);
                            if scanone > 256 {
                                scanone = i32::wrapping_sub(scanone, 256);
                            }
                            let mut howdiff: f64 = f64::from(i32::wrapping_add(
                                i32::wrapping_add(
                                    i32::wrapping_add(
                                        i32::wrapping_sub(
                                            self.temp_l,
                                            self.pastzero_l[scanone as usize],
                                        ),
                                        i32::wrapping_sub(
                                            self.lasttemp_l,
                                            self.previous_l[scanone as usize],
                                        ),
                                    ),
                                    i32::wrapping_sub(
                                        self.thirdtemp_l,
                                        self.third_l[scanone as usize],
                                    ),
                                ),
                                i32::wrapping_sub(
                                    self.fourthtemp_l,
                                    self.fourth_l[scanone as usize],
                                ),
                            ));
                            howdiff -= f64::from(scan) * bias;
                            if howdiff < diff {
                                diff = howdiff;
                                best = scanone;
                            }
                            scan -= 1;
                        }
                    }
                    self.position_l = f64::from(i32::wrapping_sub(
                        self.offset_l[best as usize],
                        self.sincezerocross_l,
                    ));
                    self.crosses_l = 0;
                    self.realzeroes_l = 0;
                    self.splicing_l = true;
                } else {
                    self.position_l -= f64::from(width);
                    self.crosses_l = 0;
                    self.realzeroes_l = 0;
                    self.splicing_l = true;
                }
            }
            if self.position_l < 0.0 {
                if self.realzeroes_l > 0 {
                    self.position_l = 0.0;
                    let mut diff: f64 = 99999999.0;
                    let mut best: i32 = 0;
                    let mut scan: i32;
                    {
                        scan = i32::wrapping_sub(self.realzeroes_l, 1);
                        while scan >= 0 {
                            let mut scanone = i32::wrapping_add(scan, self.crosses_l);
                            if scanone > 256 {
                                scanone = i32::wrapping_sub(scanone, 256);
                            }
                            let mut howdiff: f64 = f64::from(i32::wrapping_add(
                                i32::wrapping_add(
                                    i32::wrapping_add(
                                        i32::wrapping_sub(
                                            self.temp_l,
                                            self.pastzero_l[scanone as usize],
                                        ),
                                        i32::wrapping_sub(
                                            self.lasttemp_l,
                                            self.previous_l[scanone as usize],
                                        ),
                                    ),
                                    i32::wrapping_sub(
                                        self.thirdtemp_l,
                                        self.third_l[scanone as usize],
                                    ),
                                ),
                                i32::wrapping_sub(
                                    self.fourthtemp_l,
                                    self.fourth_l[scanone as usize],
                                ),
                            ));
                            howdiff -= f64::from(scan) * bias;
                            if howdiff < diff {
                                diff = howdiff;
                                best = scanone;
                            }
                            scan -= 1;
                        }
                    }
                    self.position_l = f64::from(i32::wrapping_sub(
                        self.offset_l[best as usize],
                        self.sincezerocross_l,
                    ));
                    self.crosses_l = 0;
                    self.realzeroes_l = 0;
                    self.splicing_l = true;
                } else {
                    self.position_l += f64::from(width);
                    self.crosses_l = 0;
                    self.realzeroes_l = 0;
                    self.splicing_l = true;
                }
            }
            self.position_r -= speed;
            if self.position_r > f64::from(width) {
                if self.realzeroes_r > 0 {
                    self.position_r = 0.0;
                    let mut diff: f64 = 99999999.0;
                    let mut best: i32 = 0;
                    let mut scan: i32;
                    {
                        scan = i32::wrapping_sub(self.realzeroes_r, 1);
                        while scan >= 0 {
                            let mut scanone = i32::wrapping_add(scan, self.crosses_r);
                            if scanone > 256 {
                                scanone = i32::wrapping_sub(scanone, 256);
                            }
                            let mut howdiff: f64 = f64::from(i32::wrapping_add(
                                i32::wrapping_add(
                                    i32::wrapping_add(
                                        i32::wrapping_sub(
                                            self.temp_r,
                                            self.pastzero_r[scanone as usize],
                                        ),
                                        i32::wrapping_sub(
                                            self.lasttemp_r,
                                            self.previous_r[scanone as usize],
                                        ),
                                    ),
                                    i32::wrapping_sub(
                                        self.thirdtemp_r,
                                        self.third_r[scanone as usize],
                                    ),
                                ),
                                i32::wrapping_sub(
                                    self.fourthtemp_r,
                                    self.fourth_r[scanone as usize],
                                ),
                            ));
                            howdiff -= f64::from(scan) * bias;
                            if howdiff < diff {
                                diff = howdiff;
                                best = scanone;
                            }
                            scan -= 1;
                        }
                    }
                    self.position_r = f64::from(i32::wrapping_sub(
                        self.offset_r[best as usize],
                        self.sincezerocross_r,
                    ));
                    self.crosses_r = 0;
                    self.realzeroes_r = 0;
                    self.splicing_r = true;
                } else {
                    self.position_r -= f64::from(width);
                    self.crosses_r = 0;
                    self.realzeroes_r = 0;
                    self.splicing_r = true;
                }
            }
            if self.position_r < 0.0 {
                if self.realzeroes_r > 0 {
                    self.position_r = 0.0;
                    let mut diff: f64 = 99999999.0;
                    let mut best: i32 = 0;
                    let mut scan: i32;
                    {
                        scan = i32::wrapping_sub(self.realzeroes_r, 1);
                        while scan >= 0 {
                            let mut scanone = i32::wrapping_add(scan, self.crosses_r);
                            if scanone > 256 {
                                scanone = i32::wrapping_sub(scanone, 256);
                            }
                            let mut howdiff: f64 = f64::from(i32::wrapping_add(
                                i32::wrapping_add(
                                    i32::wrapping_add(
                                        i32::wrapping_sub(
                                            self.temp_r,
                                            self.pastzero_r[scanone as usize],
                                        ),
                                        i32::wrapping_sub(
                                            self.lasttemp_r,
                                            self.previous_r[scanone as usize],
                                        ),
                                    ),
                                    i32::wrapping_sub(
                                        self.thirdtemp_r,
                                        self.third_r[scanone as usize],
                                    ),
                                ),
                                i32::wrapping_sub(
                                    self.fourthtemp_r,
                                    self.fourth_r[scanone as usize],
                                ),
                            ));
                            howdiff -= f64::from(scan) * bias;
                            if howdiff < diff {
                                diff = howdiff;
                                best = scanone;
                            }
                            scan -= 1;
                        }
                    }
                    self.position_r = f64::from(i32::wrapping_sub(
                        self.offset_r[best as usize],
                        self.sincezerocross_r,
                    ));
                    self.crosses_r = 0;
                    self.realzeroes_r = 0;
                    self.splicing_r = true;
                } else {
                    self.position_r += f64::from(width);
                    self.crosses_r = 0;
                    self.realzeroes_r = 0;
                    self.splicing_r = true;
                }
            }
            count = i32::wrapping_sub(self.gcount, f64::floor(self.position_l) as i32);
            countone = i32::wrapping_add(count, 1);
            counttwo = i32::wrapping_add(count, 2);
            while count < 0 {
                count = i32::wrapping_add(count, width);
            }
            while countone < 0 {
                countone = i32::wrapping_add(countone, width);
            }
            while counttwo < 0 {
                counttwo = i32::wrapping_add(counttwo, width);
            }
            while count > width {
                count = i32::wrapping_sub(count, width);
            }
            while countone > width {
                countone = i32::wrapping_sub(countone, width);
            }
            while counttwo > width {
                counttwo = i32::wrapping_sub(counttwo, width);
            }
            self.temp_l = 0;
            self.temp_l = i32::wrapping_add(
                self.temp_l,
                (f64::from(self.p_l[count as usize])
                    * (1.0 - (self.position_l - f64::floor(self.position_l))))
                    as i32,
            );
            self.temp_l =
                i32::wrapping_add(self.temp_l, self.p_l[i32::wrapping_add(count, 1) as usize]);
            self.temp_l = i32::wrapping_add(
                self.temp_l,
                (f64::from(self.p_l[i32::wrapping_add(count, 2) as usize])
                    * (self.position_l - f64::floor(self.position_l))) as i32,
            );
            self.temp_l = i32::wrapping_sub(
                self.temp_l,
                i32::wrapping_sub(
                    i32::wrapping_sub(
                        self.p_l[count as usize],
                        self.p_l[i32::wrapping_add(count, 1) as usize],
                    ),
                    i32::wrapping_sub(
                        self.p_l[i32::wrapping_add(count, 1) as usize],
                        self.p_l[i32::wrapping_add(count, 2) as usize],
                    ),
                ) / 50,
            );
            self.temp_l /= 2;
            if f64::from(i32::wrapping_abs(self.temp_l)) > 8388352.0 {
                self.temp_l = i32::wrapping_add(
                    self.lasttemp_l,
                    i32::wrapping_sub(self.lasttemp_l, self.thirdtemp_l),
                );
            }
            self.sincezerocross_l += 1;
            if self.sincezerocross_l < 0 || self.sincezerocross_l > width {
                self.sincezerocross_l = 0;
            }
            if self.splicing_l {
                self.temp_l = i32::wrapping_add(
                    self.temp_l,
                    i32::wrapping_add(
                        self.lasttemp_l,
                        i32::wrapping_sub(self.lasttemp_l, self.thirdtemp_l),
                    ),
                ) / 2;
                self.splicing_l = false;
            }
            if self.lasttemp_l > 0 && self.temp_l < 0 || self.lasttemp_l < 0 && self.temp_l > 0 {
                self.sincezerocross_l = 0;
            }
            count = i32::wrapping_sub(self.gcount, f64::floor(self.position_r) as i32);
            countone = i32::wrapping_add(count, 1);
            counttwo = i32::wrapping_add(count, 2);
            while count < 0 {
                count = i32::wrapping_add(count, width);
            }
            while countone < 0 {
                countone = i32::wrapping_add(countone, width);
            }
            while counttwo < 0 {
                counttwo = i32::wrapping_add(counttwo, width);
            }
            while count > width {
                count = i32::wrapping_sub(count, width);
            }
            while countone > width {
                countone = i32::wrapping_sub(countone, width);
            }
            while counttwo > width {
                counttwo = i32::wrapping_sub(counttwo, width);
            }
            self.temp_r = 0;
            self.temp_r = i32::wrapping_add(
                self.temp_r,
                (f64::from(self.p_r[count as usize])
                    * (1.0 - (self.position_r - f64::floor(self.position_r))))
                    as i32,
            );
            self.temp_r =
                i32::wrapping_add(self.temp_r, self.p_r[i32::wrapping_add(count, 1) as usize]);
            self.temp_r = i32::wrapping_add(
                self.temp_r,
                (f64::from(self.p_r[i32::wrapping_add(count, 2) as usize])
                    * (self.position_r - f64::floor(self.position_r))) as i32,
            );
            self.temp_r = i32::wrapping_sub(
                self.temp_r,
                i32::wrapping_sub(
                    i32::wrapping_sub(
                        self.p_r[count as usize],
                        self.p_r[i32::wrapping_add(count, 1) as usize],
                    ),
                    i32::wrapping_sub(
                        self.p_r[i32::wrapping_add(count, 1) as usize],
                        self.p_r[i32::wrapping_add(count, 2) as usize],
                    ),
                ) / 50,
            );
            self.temp_r /= 2;
            if f64::from(i32::wrapping_abs(self.temp_r)) > 8388352.0 {
                self.temp_r = i32::wrapping_add(
                    self.lasttemp_r,
                    i32::wrapping_sub(self.lasttemp_r, self.thirdtemp_r),
                );
            }
            self.sincezerocross_r += 1;
            if self.sincezerocross_r < 0 || self.sincezerocross_r > width {
                self.sincezerocross_r = 0;
            }
            if self.splicing_r {
                self.temp_r = i32::wrapping_add(
                    self.temp_r,
                    i32::wrapping_add(
                        self.lasttemp_r,
                        i32::wrapping_sub(self.lasttemp_r, self.thirdtemp_r),
                    ),
                ) / 2;
                self.splicing_r = false;
            }
            if self.lasttemp_r > 0 && self.temp_r < 0 || self.lasttemp_r < 0 && self.temp_r > 0 {
                self.sincezerocross_r = 0;
            }
            self.fourthtemp_l = self.thirdtemp_l;
            self.thirdtemp_l = self.lasttemp_l;
            self.lasttemp_l = self.temp_l;
            self.fourthtemp_r = self.thirdtemp_r;
            self.thirdtemp_r = self.lasttemp_r;
            self.lasttemp_r = self.temp_r;
            input_sample_l = dry_sample_l * (1.0 - wet) + f64::from(self.temp_l) / 8388352.0 * wet;
            input_sample_l = input_sample_l.clamp(-4.0, 4.0);
            input_sample_r = dry_sample_r * (1.0 - wet) + f64::from(self.temp_r) / 8388352.0 * wet;
            input_sample_r = input_sample_r.clamp(-4.0, 4.0);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
