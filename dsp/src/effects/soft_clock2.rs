//! SoftClock2 · Airwindows (MIT)
use crate::{clock, Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SoftClock2",
    "rssfc2",
    &[
        Parameter::new("Tempo", 0.2).curve(clock::tempo).unit("bpm"),
        Parameter::new("Count", 0.2).menu(clock::COUNTS),
        Parameter::new("Tuple", 0.2)
            .curve(clock::subdivision)
            .unit("th note"),
        Parameter::new("Swing", 0.0),
        Parameter::new("Peak", 0.0),
        Parameter::new("Valley", 0.0),
        Parameter::new("Accents", 0.5),
        Parameter::new("Boost", 0.5),
        Parameter::new("Speed", 0.5),
    ],
);

#[derive(Debug)]
struct State {
    sine_pos: f64,
    bar_pos: f64,
    inc: f64,
    beat_pos: i32,
    beat_accent: [f64; 35],
    beat_swing: [f64; 35],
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
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<9> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_tempo, control_count, control_tuple, control_swing, control_peak, control_valley, control_accents, control_boost, control_speed] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let bpm = clock::tempo(f64::from(control_tempo)) as i32;
        let beat_code = clock::COUNTS.index(control_count);
        let notes = (clock::subdivision(f64::from(control_tuple)) / 4.0).max(0.125);
        let bpm_target: f64 = sample_rate * 60.0 / (f64::from(bpm) * notes);
        let swing = f64::from(control_swing) * bpm_target * 0.66666;
        let peak = f64::from(control_peak) * bpm_target * 0.33333;
        let valley = f64::from(control_valley) * bpm_target * 0.33333;
        let beat_max: i32 = clock::BEATS[beat_code];
        {
            let mut x: i32 = 0;
            while x < beat_max + 1 {
                self.beat_accent[x as usize] = f64::abs(f64::from(beat_max) - f64::from(x) * 2.0)
                    / (f64::from(beat_max.max(1)) * 1.618033988749894);
                if x % 2 > 0 {
                    self.beat_swing[x as usize] = 0.0;
                } else {
                    self.beat_swing[x as usize] = swing;
                }
                x += 1;
            }
        }
        if beat_code > 0 {
            self.beat_accent[1] = 0.9;
        }
        self.beat_swing[1] = peak;
        match beat_code {
            0 => {}
            1 => {}
            2 => {}
            3 => {}
            4 => {
                self.beat_accent[3] = 0.9;
                self.beat_swing[3] = valley;
            }
            5 => {
                self.beat_accent[4] = 0.9;
                self.beat_swing[4] = valley;
            }
            6 => {
                self.beat_accent[4] = 0.9;
                self.beat_swing[4] = valley;
            }
            7 => {
                self.beat_accent[5] = 0.9;
                self.beat_swing[5] = valley;
            }
            8 => {
                self.beat_accent[5] = 0.9;
                self.beat_swing[5] = valley;
            }
            9 => {
                self.beat_accent[4] = 0.9;
                self.beat_accent[7] = 0.8;
                self.beat_swing[4] = valley;
                self.beat_swing[7] = valley;
            }
            10 => {
                self.beat_accent[6] = 0.9;
                self.beat_swing[6] = valley;
            }
            11 => {
                self.beat_accent[4] = 0.9;
                self.beat_accent[7] = 0.8;
                self.beat_accent[10] = 0.7;
                self.beat_swing[4] = valley;
                self.beat_swing[7] = valley;
                self.beat_swing[10] = valley;
            }
            12 => {
                self.beat_accent[5] = 0.9;
                self.beat_accent[9] = 0.8;
                self.beat_swing[5] = valley;
                self.beat_swing[9] = valley;
            }
            13 => {
                self.beat_accent[6] = 0.9;
                self.beat_accent[11] = 0.8;
                self.beat_swing[6] = valley;
                self.beat_swing[11] = valley;
            }
            14 => {
                self.beat_accent[7] = 0.9;
                self.beat_swing[7] = valley;
            }
            15 => {
                self.beat_accent[4] = 0.9;
                self.beat_accent[7] = 0.8;
                self.beat_accent[10] = 0.7;
                self.beat_swing[4] = valley;
                self.beat_swing[7] = valley;
                self.beat_swing[10] = valley;
            }
            16 => {
                self.beat_accent[9] = 0.9;
                self.beat_swing[9] = valley;
            }
            17 => {
                self.beat_accent[5] = 0.9;
                self.beat_accent[9] = 0.8;
                self.beat_swing[5] = valley;
                self.beat_swing[9] = valley;
            }
            18 => {
                self.beat_accent[6] = 0.9;
                self.beat_accent[11] = 0.8;
                self.beat_swing[6] = valley;
                self.beat_swing[11] = valley;
            }
            19 => {
                self.beat_accent[5] = 0.9;
                self.beat_accent[9] = 0.85;
                self.beat_accent[13] = 0.8;
                self.beat_accent[17] = 0.75;
                self.beat_swing[5] = valley;
                self.beat_swing[9] = valley;
                self.beat_swing[13] = valley;
                self.beat_swing[17] = valley;
            }
            20 => {
                self.beat_accent[6] = 0.9;
                self.beat_accent[11] = 0.8;
                self.beat_accent[16] = 0.7;
                self.beat_swing[6] = valley;
                self.beat_swing[11] = valley;
                self.beat_swing[16] = valley;
            }
            21 => {
                self.beat_accent[8] = 0.9;
                self.beat_accent[15] = 0.8;
                self.beat_swing[8] = valley;
                self.beat_swing[15] = valley;
            }
            22 => {
                self.beat_accent[9] = 0.9;
                self.beat_accent[17] = 0.8;
                self.beat_swing[9] = valley;
                self.beat_swing[17] = valley;
            }
            23 => {
                self.beat_accent[5] = 0.9;
                self.beat_accent[9] = 0.85;
                self.beat_accent[13] = 0.8;
                self.beat_accent[17] = 0.75;
                self.beat_swing[5] = valley;
                self.beat_swing[9] = valley;
                self.beat_swing[13] = valley;
                self.beat_swing[17] = valley;
            }
            24 => {
                self.beat_accent[9] = 0.9;
                self.beat_accent[17] = 0.8;
                self.beat_swing[9] = valley;
                self.beat_swing[17] = valley;
            }
            25 => {
                self.beat_accent[6] = 0.9;
                self.beat_accent[11] = 0.8;
                self.beat_accent[16] = 0.7;
                self.beat_swing[6] = valley;
                self.beat_swing[11] = valley;
                self.beat_swing[16] = valley;
            }
            26 => {
                self.beat_accent[8] = 0.9;
                self.beat_accent[15] = 0.8;
                self.beat_swing[8] = valley;
                self.beat_swing[15] = valley;
            }
            27 => {
                self.beat_accent[9] = 0.9;
                self.beat_accent[17] = 0.8;
                self.beat_swing[9] = valley;
                self.beat_swing[17] = valley;
            }
            28 => {
                self.beat_accent[5] = 0.9;
                self.beat_accent[9] = 0.85;
                self.beat_accent[13] = 0.8;
                self.beat_accent[17] = 0.75;
                self.beat_accent[21] = 0.7;
                self.beat_swing[5] = valley;
                self.beat_swing[9] = valley;
                self.beat_swing[13] = valley;
                self.beat_swing[17] = valley;
                self.beat_swing[21] = valley;
            }
            29 => {
                self.beat_accent[6] = 0.9;
                self.beat_accent[11] = 0.8;
                self.beat_accent[16] = 0.7;
                self.beat_swing[6] = valley;
                self.beat_swing[11] = valley;
                self.beat_swing[16] = valley;
            }
            30 => {
                self.beat_accent[8] = 0.9;
                self.beat_accent[15] = 0.8;
                self.beat_accent[22] = 0.7;
                self.beat_swing[8] = valley;
                self.beat_swing[15] = valley;
                self.beat_swing[22] = valley;
            }
            31 => {
                self.beat_accent[9] = 0.9;
                self.beat_accent[17] = 0.8;
                self.beat_swing[9] = valley;
                self.beat_swing[17] = valley;
            }
            32 => {
                self.beat_accent[9] = 0.9;
                self.beat_accent[17] = 0.8;
                self.beat_accent[25] = 0.7;
                self.beat_swing[9] = valley;
                self.beat_swing[17] = valley;
                self.beat_swing[25] = valley;
            }
            _ => {}
        }
        let accent: f64 = 1.0 - f64::powf(1.0 - f64::from(control_accents), 2.0);
        let chase_speed = (f64::from(control_speed) * 0.00016 + 1.6e-05) / overallscale;
        let root_speed: f64 = 1.0 - chase_speed * (1.0 - f64::from(control_speed) + 0.5) * 4.0;
        let pulse_width: f64 = (f64::from(control_boost) * 0.2
            - (1.0 - f64::from(control_speed)) * 0.03)
            / chase_speed;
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
            let sample = f64::sin(f64::sin(self.sine_pos) * self.inc * 8.0);
            [*left_sample, *right_sample] = self.noise.output([sample; 2], precision);
        }
    }
}
