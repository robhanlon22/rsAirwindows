//! SoftClock3 · Airwindows (MIT)
use crate::{clock, Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SoftClock3",
    "rssfc3",
    &[
        Parameter::new("Tempo", 0.2).curve(clock::tempo).unit("bpm"),
        Parameter::new("Count", 0.2).menu(clock::COUNTS),
        Parameter::new("Tuple", 0.2)
            .curve(clock::subdivision)
            .unit("th note"),
        Parameter::new("Triplet", 0.0).curve(triplet),
        Parameter::new("Flavor", 0.5),
    ],
);

// The original processor switches at half a scaled unit. Apply the
// threshold at control precision for both playback and the host readout.
fn triplet(x: f64) -> f64 {
    if f64::from(x as f32) * 1.99 > 0.5 {
        1.0
    } else {
        0.0
    }
}

#[derive(Debug)]
struct State {
    sine_pos: f64,
    bar_pos: f64,
    inc: f64,
    beat_pos: i32,
    beat_accent: [f64; 35],
    beat_swing: [f64; 35],
    current_bpm: i32,
    step: f64,
    swagger: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            sine_pos: 0.0,
            bar_pos: 0.0,
            inc: 0.0,
            beat_pos: 0,
            beat_accent: [0.0; 35],
            beat_swing: [0.0; 35],
            current_bpm: 0,
            step: 0.0,
            swagger: 0.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_tempo, control_count, control_tuple, control_triplet, control_flavor] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let bpm = clock::tempo(f64::from(control_tempo)) as i32;
        let beat_code = clock::COUNTS.index(control_count);
        let notes = (clock::subdivision(f64::from(control_tuple)) / 4.0).max(0.125);
        let bpm_target: f64 = sample_rate * 60.0 / (f64::from(bpm) * notes);
        let triplet = triplet(f64::from(control_triplet));
        let accent = f64::from(control_flavor);
        if bpm != self.current_bpm {
            self.current_bpm = bpm;
            self.step = 20.0;
            let mut trial: f64 = 250.0;
            while trial > f64::from(bpm) {
                self.step -= 1.0;
                trial = 0.016666666666 * f64::powf(self.step, std::f64::consts::PI)
                    + self.step * std::f64::consts::PI
                    + 20.0;
            }
            while trial < f64::from(bpm) {
                self.step += 0.01;
                trial = 0.016666666666 * f64::powf(self.step, std::f64::consts::PI)
                    + self.step * std::f64::consts::PI
                    + 20.0;
            }
            while trial > f64::from(bpm) {
                self.step -= 0.001;
                trial = 0.016666666666 * f64::powf(self.step, std::f64::consts::PI)
                    + self.step * std::f64::consts::PI
                    + 20.0;
            }
            self.step = self.step - f64::from(self.step as i32);
            self.step = (0.5 - f64::abs(self.step - 0.5)) * 2.0 * 0.75;
            self.swagger = f64::powf((0.5 - f64::abs(self.step - 0.5)) * 2.0, 1.618033988749894)
                * 0.5
                * accent;
        }
        let swing: f64 = (triplet + self.swagger) * bpm_target * 0.33333;
        let beat_max: i32 = clock::BEATS[beat_code];
        {
            let mut x: i32 = 0;
            while x < beat_max + 1 {
                self.beat_accent[x as usize] = f64::abs(f64::from(beat_max) - f64::from(x) * 2.0)
                    / (f64::from(beat_max.max(1)) * 1.618033988749894);
                if x % 2 > 0 {
                    self.beat_swing[x as usize] =
                        self.swagger * (1.0 - self.beat_accent[x as usize]);
                } else {
                    self.beat_swing[x as usize] = swing;
                }
                x += 1;
            }
        }
        if beat_code > 0 {
            self.beat_accent[1] = 0.9;
        }
        self.beat_swing[1] = 0.0;
        match beat_code {
            0 => {}
            1 => {}
            2 => {}
            3 => {}
            4 => {
                self.beat_accent[3] = 0.9;
                self.beat_swing[3] = 0.0;
            }
            5 => {
                self.beat_accent[4] = 0.9;
                self.beat_swing[4] = 0.0;
            }
            6 => {
                self.beat_accent[4] = 0.9;
                self.beat_swing[4] = 0.0;
            }
            7 => {
                self.beat_accent[5] = 0.9;
                self.beat_swing[5] = 0.0;
            }
            8 => {
                self.beat_accent[5] = 0.9;
                self.beat_swing[5] = 0.0;
            }
            9 => {
                self.beat_accent[4] = 0.9;
                self.beat_accent[7] = 0.8;
                self.beat_swing[4] = 0.0;
                self.beat_swing[7] = 0.0;
            }
            10 => {
                self.beat_accent[6] = 0.9;
                self.beat_swing[6] = 0.0;
            }
            11 => {
                self.beat_accent[4] = 0.9;
                self.beat_accent[7] = 0.8;
                self.beat_accent[10] = 0.7;
                self.beat_swing[4] = 0.0;
                self.beat_swing[7] = 0.0;
                self.beat_swing[10] = 0.0;
            }
            12 => {
                self.beat_accent[5] = 0.9;
                self.beat_accent[9] = 0.8;
                self.beat_swing[5] = 0.0;
                self.beat_swing[9] = 0.0;
            }
            13 => {
                self.beat_accent[6] = 0.9;
                self.beat_accent[11] = 0.8;
                self.beat_swing[6] = 0.0;
                self.beat_swing[11] = 0.0;
            }
            14 => {
                self.beat_accent[7] = 0.9;
                self.beat_swing[7] = 0.0;
            }
            15 => {
                self.beat_accent[4] = 0.9;
                self.beat_accent[7] = 0.8;
                self.beat_accent[10] = 0.7;
                self.beat_swing[4] = 0.0;
                self.beat_swing[7] = 0.0;
                self.beat_swing[10] = 0.0;
            }
            16 => {
                self.beat_accent[9] = 0.9;
                self.beat_swing[9] = 0.0;
            }
            17 => {
                self.beat_accent[5] = 0.9;
                self.beat_accent[9] = 0.8;
                self.beat_swing[5] = 0.0;
                self.beat_swing[9] = 0.0;
            }
            18 => {
                self.beat_accent[6] = 0.9;
                self.beat_accent[11] = 0.8;
                self.beat_swing[6] = 0.0;
                self.beat_swing[11] = 0.0;
            }
            19 => {
                self.beat_accent[5] = 0.9;
                self.beat_accent[9] = 0.85;
                self.beat_accent[13] = 0.8;
                self.beat_accent[17] = 0.75;
                self.beat_swing[5] = 0.0;
                self.beat_swing[9] = 0.0;
                self.beat_swing[13] = 0.0;
                self.beat_swing[17] = 0.0;
            }
            20 => {
                self.beat_accent[6] = 0.9;
                self.beat_accent[11] = 0.8;
                self.beat_accent[16] = 0.7;
                self.beat_swing[6] = 0.0;
                self.beat_swing[11] = 0.0;
                self.beat_swing[16] = 0.0;
            }
            21 => {
                self.beat_accent[8] = 0.9;
                self.beat_accent[15] = 0.8;
                self.beat_swing[8] = 0.0;
                self.beat_swing[15] = 0.0;
            }
            22 => {
                self.beat_accent[9] = 0.9;
                self.beat_accent[17] = 0.8;
                self.beat_swing[9] = 0.0;
                self.beat_swing[17] = 0.0;
            }
            23 => {
                self.beat_accent[5] = 0.9;
                self.beat_accent[9] = 0.85;
                self.beat_accent[13] = 0.8;
                self.beat_accent[17] = 0.75;
                self.beat_swing[5] = 0.0;
                self.beat_swing[9] = 0.0;
                self.beat_swing[13] = 0.0;
                self.beat_swing[17] = 0.0;
            }
            24 => {
                self.beat_accent[9] = 0.9;
                self.beat_accent[17] = 0.8;
                self.beat_swing[9] = 0.0;
                self.beat_swing[17] = 0.0;
            }
            25 => {
                self.beat_accent[6] = 0.9;
                self.beat_accent[11] = 0.8;
                self.beat_accent[16] = 0.7;
                self.beat_swing[6] = 0.0;
                self.beat_swing[11] = 0.0;
                self.beat_swing[16] = 0.0;
            }
            26 => {
                self.beat_accent[8] = 0.9;
                self.beat_accent[15] = 0.8;
                self.beat_swing[8] = 0.0;
                self.beat_swing[15] = 0.0;
            }
            27 => {
                self.beat_accent[9] = 0.9;
                self.beat_accent[17] = 0.8;
                self.beat_swing[9] = 0.0;
                self.beat_swing[17] = 0.0;
            }
            28 => {
                self.beat_accent[5] = 0.9;
                self.beat_accent[9] = 0.85;
                self.beat_accent[13] = 0.8;
                self.beat_accent[17] = 0.75;
                self.beat_accent[21] = 0.7;
                self.beat_swing[5] = 0.0;
                self.beat_swing[9] = 0.0;
                self.beat_swing[13] = 0.0;
                self.beat_swing[17] = 0.0;
                self.beat_swing[21] = 0.0;
            }
            29 => {
                self.beat_accent[6] = 0.9;
                self.beat_accent[11] = 0.8;
                self.beat_accent[16] = 0.7;
                self.beat_swing[6] = 0.0;
                self.beat_swing[11] = 0.0;
                self.beat_swing[16] = 0.0;
            }
            30 => {
                self.beat_accent[8] = 0.9;
                self.beat_accent[15] = 0.8;
                self.beat_accent[22] = 0.7;
                self.beat_swing[8] = 0.0;
                self.beat_swing[15] = 0.0;
                self.beat_swing[22] = 0.0;
            }
            31 => {
                self.beat_accent[9] = 0.9;
                self.beat_accent[17] = 0.8;
                self.beat_swing[9] = 0.0;
                self.beat_swing[17] = 0.0;
            }
            32 => {
                self.beat_accent[9] = 0.9;
                self.beat_accent[17] = 0.8;
                self.beat_accent[25] = 0.7;
                self.beat_swing[9] = 0.0;
                self.beat_swing[17] = 0.0;
                self.beat_swing[25] = 0.0;
            }
            _ => {}
        }
        let chase_speed: f64 = (self.step * 0.000125 + 1.25e-05) / overallscale;
        let root_speed: f64 = 0.9999 - chase_speed * (2.0 * self.step + 2.0);
        let pulse_width: f64 = (0.085 + accent * 0.04 - (1.0 - self.step) * 0.06) / chase_speed;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            self.bar_pos += 1.0;
            if self.bar_pos > bpm_target {
                self.bar_pos = 0.0;
                self.beat_pos += 1;
                if self.beat_pos > beat_max {
                    self.beat_pos = 1;
                }
            }
            if self.bar_pos < pulse_width + self.beat_swing[self.beat_pos as usize]
                && self.bar_pos > self.beat_swing[self.beat_pos as usize]
            {
                self.inc = (self.beat_accent[self.beat_pos as usize] * accent + (1.0 - accent))
                    * chase_speed
                    + self.inc * (1.0 - chase_speed);
            } else {
                self.inc *= root_speed;
            }
            self.sine_pos += self.inc;
            if self.sine_pos > 6.283185307179586 {
                self.sine_pos -= 6.283185307179586;
            }
            let sample = f64::sin(f64::sin(self.sine_pos) * self.inc * 5.0);
            [*left_sample, *right_sample] = self.noise.output_decorrelated([sample; 2], precision);
        }
    }
}
