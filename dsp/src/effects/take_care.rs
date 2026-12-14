//! TakeCare · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TakeCare",
    "rstcar",
    &[
        Parameter::new("Speed", 0.15),
        Parameter::new("Rando", 0.5),
        Parameter::new("Depth", 0.5),
        Parameter::new("Regen", 0.5),
        Parameter::new("Derez", 0.5),
        Parameter::new("Buffer", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const BEZ_AL: usize = 0;
const BEZ_AR: usize = 1;
const BEZ_BL: usize = 2;
const BEZ_BR: usize = 3;
const BEZ_CL: usize = 4;
const BEZ_CR: usize = 5;
const BEZ_IN_L: usize = 6;
const BEZ_IN_R: usize = 7;
const BEZ_SAMP_L: usize = 10;
const BEZ_SAMP_R: usize = 11;
const BEZ_AVG_IN_SAMP_L: usize = 12;
const BEZ_AVG_IN_SAMP_R: usize = 13;
const BEZ_AVG_OUT_SAMP_L: usize = 14;
const BEZ_AVG_OUT_SAMP_R: usize = 15;
const BEZ_CYCLE: usize = 16;

// The two paths cross the same 3x3 grid in different directions. Every
// delay advances once per tick, so they share a single write position.
type Frame = [[f64; 2]; 9];

#[derive(Debug)]
struct Diffuser {
    history: Box<[Frame]>,
    cursor: u32,
    feedback: [[f64; 3]; 2],
}

fn reflect([a, b, c]: [f64; 3]) -> [f64; 3] {
    [(b + c) * -2.0 + a, (a + c) * -2.0 + b, (a + b) * -2.0 + c]
}

impl Diffuser {
    fn tick(&mut self, input: [f64; 2], regen: f64, last: u32, depth: f64, angle: f64) -> [f64; 2] {
        use std::f64::consts::PI;
        let write = self.cursor as usize;
        self.cursor = if self.cursor >= last {
            0
        } else {
            self.cursor + 1
        };

        // Compare the fractional position to the last index before truncating.
        // A position just beyond it intentionally reads from the start.
        let index = |position: f64| {
            if position > f64::from(last) {
                (position - f64::from(last + 1)) as usize
            } else {
                position as usize
            }
        };
        let taps = std::array::from_fn::<_, 9, _>(|i| {
            let offset = ((angle + PI / 9.0 * i as f64).sin() + 1.0) * depth * f64::from(last);
            let pos = f64::from(self.cursor) + offset;
            (index(pos), index(pos + 1.0), offset.fract())
        });
        let mut stage = |channel: usize, cells: [usize; 3], samples: [f64; 3]| {
            std::array::from_fn(|i| {
                let cell = cells[i];
                self.history[write][cell][channel] = samples[i];
                let (first, second, fraction) = taps[cell];
                self.history[first][cell][channel] * (1.0 - fraction)
                    + self.history[second][cell][channel] * fraction
            })
        };
        let [l, r] = input.map(|x| (x * 0.5).clamp(-PI * 0.5, PI * 0.5).sin());
        let feed = |x: f64, f: [f64; 3]| f.map(|y| x + (y * regen).clamp(-PI, PI));
        let row1 = stage(0, [0, 1, 2], feed(l, self.feedback[0]));
        let row2 = stage(0, [3, 4, 5], reflect(row1));
        let row3 = stage(0, [6, 7, 8], reflect(row2));
        let col3 = stage(1, [2, 5, 8], feed(r, self.feedback[1]));
        let col2 = stage(1, [1, 4, 7], reflect(col3));
        let col1 = stage(1, [0, 3, 6], reflect(col2));

        self.feedback[0].fill((col1[2] + col2[2]) * -2.0 + col3[2]);
        self.feedback[1].fill((row1[0] + row2[0]) * -2.0 + row3[0]);
        [row3, col1].map(|[a, b, c]| (a + b + c) * 0.03125)
    }
}

#[derive(Debug)]
struct State {
    diffuser: Diffuser,
    avg3_l: f64,
    avg3_r: f64,
    bez: [f64; 17],
    rotate: f64,
    oldfpd: f64,
    buf: u32,
    vib_depth: f64,
    derez_a: f64,
    derez_b: f64,
    out_a: f64,
    out_b: f64,
    wet_a: f64,
    wet_b: f64,
    last_sample_l: f64,
    was_pos_clip_l: bool,
    was_neg_clip_l: bool,
    last_sample_r: f64,
    was_pos_clip_r: bool,
    was_neg_clip_r: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(old: Option<&mut Self>) -> Self {
        let mut state = Self {
            diffuser: Diffuser {
                history: crate::buffer(old.map(|s| &mut s.diffuser.history), [[0.0; 2]; 9], 32772),
                cursor: 1,
                feedback: [[0.0; 3]; 2],
            },
            avg3_l: 0.0,
            avg3_r: 0.0,
            bez: [0.0; 17],
            rotate: 0.0,
            oldfpd: 0.4294967295,
            buf: 8192,
            vib_depth: 0.0,
            derez_a: 0.5,
            derez_b: 0.5,
            out_a: 1.0,
            out_b: 1.0,
            wet_a: 1.0,
            wet_b: 1.0,
            last_sample_l: 0.0,
            was_pos_clip_l: false,
            was_neg_clip_l: false,
            last_sample_r: 0.0,
            was_pos_clip_r: false,
            was_neg_clip_r: false,
            noise: crate::noise::Stereo::default(),
        };
        state.bez[BEZ_CYCLE] = 1.0;
        state
    }
}

impl Kernel<8> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_speed, control_rando, control_depth, control_regen, control_derez, control_buffer, control_output, control_dry_wet] =
            params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);

        let vib_speed = f64::powf(f64::from(control_speed), 5.0) * 0.1;
        let vib_random = f64::powf(f64::from(control_rando), 3.0) * 0.99;
        let target_depth = f64::powf(f64::from(control_depth), 2.0) * 0.5;
        let regen = f64::from(control_regen) * 0.0625;
        self.derez_a = self.derez_b;
        self.derez_b = f64::from(control_derez) * 2.0;
        let mut stepped: bool = true;
        if self.derez_b > 1.0 {
            stepped = false;
            self.derez_b = 1.0 - (self.derez_b - 1.0);
        }
        self.derez_b = (self.derez_b / overallscale).clamp(0.0005, 1.0);
        let bez_fraction: i32 = (1.0 / self.derez_b) as i32;
        let mut bez_trim: f64 = f64::from(bez_fraction) / (f64::from(bez_fraction) + 1.0);
        if stepped {
            self.derez_b = 1.0 / f64::from(bez_fraction);
            bez_trim = 1.0 - self.derez_b * bez_trim;
        } else {
            self.derez_b /= 2.0 / f64::powf(overallscale, 0.5 - (overallscale - 1.0) * 0.0375);
            bez_trim = 1.0 - f64::powf(self.derez_b * 0.5, 1.0 / (self.derez_b * 0.5));
        }
        let target_buf: u32 = (f64::powf(f64::from(control_buffer), 3.0) * 32510.0 + 256.0) as u32;
        self.out_a = self.out_b;
        self.out_b = f64::from(control_output);
        self.wet_a = self.wet_b;
        self.wet_b = 1.0 - f64::powf(1.0 - f64::from(control_dry_wet), 2.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let derez: f64 = self.derez_a * temp + self.derez_b * (1.0 - temp);
            let out: f64 = self.out_a * temp + self.out_b * (1.0 - temp);
            let wet: f64 = self.wet_a * temp + self.wet_b * (1.0 - temp);
            self.bez[BEZ_CYCLE] += derez;
            self.bez[BEZ_SAMP_L] += (input_sample_l + self.bez[BEZ_IN_L]) * derez;
            self.bez[BEZ_SAMP_R] += (input_sample_r + self.bez[BEZ_IN_R]) * derez;
            self.bez[BEZ_IN_L] = input_sample_l;
            self.bez[BEZ_IN_R] = input_sample_r;
            if self.bez[BEZ_CYCLE] > 1.0 {
                if stepped {
                    self.bez[BEZ_CYCLE] = 0.0;
                } else {
                    self.bez[BEZ_CYCLE] -= 1.0;
                }
                input_sample_l = (self.bez[BEZ_SAMP_L] + self.bez[BEZ_AVG_IN_SAMP_L]) * 0.5;
                self.bez[BEZ_AVG_IN_SAMP_L] = self.bez[BEZ_SAMP_L];
                input_sample_r = (self.bez[BEZ_SAMP_R] + self.bez[BEZ_AVG_IN_SAMP_R]) * 0.5;
                self.bez[BEZ_AVG_IN_SAMP_R] = self.bez[BEZ_SAMP_R];
                self.rotate += self.oldfpd * vib_speed;
                if self.rotate > std::f64::consts::PI * 2.0 {
                    self.rotate -= std::f64::consts::PI * 2.0;
                    self.oldfpd =
                        1.0 - vib_random + f64::from(self.noise.left) * 6.18e-10 * vib_random;
                }
                self.vib_depth = self.vib_depth * 0.99 + target_depth * 0.01;
                if self.buf < target_buf {
                    self.buf += 1;
                }
                if self.buf > target_buf {
                    self.buf -= 1;
                }
                let [mut input_sample_l, mut input_sample_r] = self.diffuser.tick(
                    [input_sample_l, input_sample_r],
                    regen,
                    self.buf,
                    self.vib_depth,
                    self.rotate,
                );
                for (feedback, avg) in self
                    .diffuser
                    .feedback
                    .iter_mut()
                    .zip([&mut self.avg3_l, &mut self.avg3_r])
                {
                    let first = feedback[0];
                    feedback[0] = (first + first + first + avg.abs()) * 0.25;
                    *avg = feedback[0];
                }
                input_sample_l = input_sample_l.clamp(-4.0, 4.0);
                if self.was_pos_clip_l {
                    if input_sample_l < self.last_sample_l {
                        self.last_sample_l = 0.79 + input_sample_l * 0.2;
                    } else {
                        self.last_sample_l = 0.2 + self.last_sample_l * 0.79;
                    }
                }
                self.was_pos_clip_l = false;
                if input_sample_l > 0.99 {
                    self.was_pos_clip_l = true;
                    input_sample_l = 0.79 + self.last_sample_l * 0.2;
                }
                if self.was_neg_clip_l {
                    if input_sample_l > self.last_sample_l {
                        self.last_sample_l = -0.79 + input_sample_l * 0.2;
                    } else {
                        self.last_sample_l = -0.2 + self.last_sample_l * 0.79;
                    }
                }
                self.was_neg_clip_l = false;
                if input_sample_l < -0.99 {
                    self.was_neg_clip_l = true;
                    input_sample_l = -0.79 + self.last_sample_l * 0.2;
                }
                self.last_sample_l = input_sample_l;
                input_sample_r = input_sample_r.clamp(-4.0, 4.0);
                if self.was_pos_clip_r {
                    if input_sample_r < self.last_sample_r {
                        self.last_sample_r = 0.79 + input_sample_r * 0.2;
                    } else {
                        self.last_sample_r = 0.2 + self.last_sample_r * 0.79;
                    }
                }
                self.was_pos_clip_r = false;
                if input_sample_r > 0.99 {
                    self.was_pos_clip_r = true;
                    input_sample_r = 0.79 + self.last_sample_r * 0.2;
                }
                if self.was_neg_clip_r {
                    if input_sample_r > self.last_sample_r {
                        self.last_sample_r = -0.79 + input_sample_r * 0.2;
                    } else {
                        self.last_sample_r = -0.2 + self.last_sample_r * 0.79;
                    }
                }
                self.was_neg_clip_r = false;
                if input_sample_r < -0.99 {
                    self.was_neg_clip_r = true;
                    input_sample_r = -0.79 + self.last_sample_r * 0.2;
                }
                self.last_sample_r = input_sample_r;
                input_sample_l = f64::asin(input_sample_l * 0.7);
                input_sample_r = f64::asin(input_sample_r * 0.7);
                self.bez[BEZ_CL] = self.bez[BEZ_BL];
                self.bez[BEZ_BL] = self.bez[BEZ_AL];
                self.bez[BEZ_AL] = input_sample_l;
                self.bez[BEZ_SAMP_L] = 0.0;
                self.bez[BEZ_CR] = self.bez[BEZ_BR];
                self.bez[BEZ_BR] = self.bez[BEZ_AR];
                self.bez[BEZ_AR] = input_sample_r;
                self.bez[BEZ_SAMP_R] = 0.0;
            }
            let x_: f64 = self.bez[BEZ_CYCLE] * bez_trim;
            let cbl: f64 = self.bez[BEZ_CL] * (1.0 - x_) + self.bez[BEZ_BL] * x_;
            let cbr: f64 = self.bez[BEZ_CR] * (1.0 - x_) + self.bez[BEZ_BR] * x_;
            let bal: f64 = self.bez[BEZ_BL] * (1.0 - x_) + self.bez[BEZ_AL] * x_;
            let bar: f64 = self.bez[BEZ_BR] * (1.0 - x_) + self.bez[BEZ_AR] * x_;
            let cbal: f64 = (self.bez[BEZ_BL] + cbl * (1.0 - x_) + bal * x_) * -0.25;
            let cbar: f64 = (self.bez[BEZ_BR] + cbr * (1.0 - x_) + bar * x_) * -0.25;
            input_sample_l = cbal + self.bez[BEZ_AVG_OUT_SAMP_L];
            self.bez[BEZ_AVG_OUT_SAMP_L] = cbal;
            input_sample_r = cbar + self.bez[BEZ_AVG_OUT_SAMP_R];
            self.bez[BEZ_AVG_OUT_SAMP_R] = cbar;
            if out != 1.0 {
                input_sample_l *= out;
                input_sample_r *= out;
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
