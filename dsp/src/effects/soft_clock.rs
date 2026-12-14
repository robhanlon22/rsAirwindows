//! SoftClock · Airwindows (MIT)
use crate::{clock, Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SoftClock",
    "rssftc",
    &[
        Parameter::new("Tempo", 0.2).curve(clock::tempo),
        Parameter::new("Count", 0.2).curve(clock::count),
        Parameter::new("Tuple", 0.2).curve(clock::subdivision),
        Parameter::new("Swing", 0.0),
        Parameter::new("BigBeat", 0.0),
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

impl Kernel<8> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_tempo, control_count, control_tuple, control_swing, control_big_beat, control_accents, control_boost, control_speed] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let bpm = clock::tempo(f64::from(control_tempo)) as i32;
        let beat_code = clock::COUNTS.index(control_count);
        let notes = (clock::subdivision(f64::from(control_tuple)) / 4.0).max(0.125);
        let bpm_target: f64 = sample_rate * 60.0 / (f64::from(bpm) * notes);
        let swing = f64::from(control_swing) * bpm_target * 0.66666;
        let bigbeat = f64::from(control_big_beat) * bpm_target * 0.33333;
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
            self.beat_accent[1] = 1.0;
        }
        self.beat_swing[1] = 0.0;
        match beat_code {
            0 => {}
            1 => {}
            2 => {}
            3 => {}
            4 => {
                self.beat_accent[3] = 0.9;
                self.beat_swing[3] = bigbeat;
            }
            5 => {
                self.beat_accent[4] = 0.9;
                self.beat_swing[4] = bigbeat;
            }
            6 => {
                self.beat_accent[4] = 0.9;
                self.beat_swing[4] = bigbeat;
            }
            7 => {
                self.beat_accent[5] = 0.9;
                self.beat_swing[5] = bigbeat;
            }
            8 => {
                self.beat_accent[5] = 0.9;
                self.beat_swing[5] = bigbeat;
            }
            9 => {
                self.beat_accent[4] = 0.9;
                self.beat_accent[7] = 0.8;
                self.beat_swing[4] = bigbeat;
                self.beat_swing[7] = bigbeat;
            }
            10 => {
                self.beat_accent[6] = 0.9;
                self.beat_swing[6] = bigbeat;
            }
            11 => {
                self.beat_accent[4] = 0.9;
                self.beat_accent[7] = 0.8;
                self.beat_accent[10] = 0.7;
                self.beat_swing[4] = bigbeat;
                self.beat_swing[7] = bigbeat;
                self.beat_swing[10] = bigbeat;
            }
            12 => {
                self.beat_accent[5] = 0.9;
                self.beat_accent[9] = 0.8;
                self.beat_swing[5] = bigbeat;
                self.beat_swing[9] = bigbeat;
            }
            13 => {
                self.beat_accent[6] = 0.9;
                self.beat_accent[11] = 0.8;
                self.beat_swing[6] = bigbeat;
                self.beat_swing[11] = bigbeat;
            }
            14 => {
                self.beat_accent[7] = 0.9;
                self.beat_swing[7] = bigbeat;
            }
            15 => {
                self.beat_accent[4] = 0.9;
                self.beat_accent[7] = 0.8;
                self.beat_accent[10] = 0.7;
                self.beat_swing[4] = bigbeat;
                self.beat_swing[7] = bigbeat;
                self.beat_swing[10] = bigbeat;
            }
            16 => {
                self.beat_accent[9] = 0.9;
                self.beat_swing[9] = bigbeat;
            }
            17 => {
                self.beat_accent[5] = 0.9;
                self.beat_accent[9] = 0.8;
                self.beat_swing[5] = bigbeat;
                self.beat_swing[9] = bigbeat;
            }
            18 => {
                self.beat_accent[6] = 0.9;
                self.beat_accent[11] = 0.8;
                self.beat_swing[6] = bigbeat;
                self.beat_swing[11] = bigbeat;
            }
            19 => {
                self.beat_accent[5] = 0.9;
                self.beat_accent[9] = 0.85;
                self.beat_accent[13] = 0.8;
                self.beat_accent[17] = 0.75;
                self.beat_swing[5] = bigbeat;
                self.beat_swing[9] = bigbeat;
                self.beat_swing[13] = bigbeat;
                self.beat_swing[17] = bigbeat;
            }
            20 => {
                self.beat_accent[6] = 0.9;
                self.beat_accent[11] = 0.8;
                self.beat_accent[16] = 0.7;
                self.beat_swing[6] = bigbeat;
                self.beat_swing[11] = bigbeat;
                self.beat_swing[16] = bigbeat;
            }
            21 => {
                self.beat_accent[8] = 0.9;
                self.beat_accent[15] = 0.8;
                self.beat_swing[8] = bigbeat;
                self.beat_swing[15] = bigbeat;
            }
            22 => {
                self.beat_accent[9] = 0.9;
                self.beat_accent[17] = 0.8;
                self.beat_swing[9] = bigbeat;
                self.beat_swing[17] = bigbeat;
            }
            23 => {
                self.beat_accent[5] = 0.9;
                self.beat_accent[9] = 0.85;
                self.beat_accent[13] = 0.8;
                self.beat_accent[17] = 0.75;
                self.beat_swing[5] = bigbeat;
                self.beat_swing[9] = bigbeat;
                self.beat_swing[13] = bigbeat;
                self.beat_swing[17] = bigbeat;
            }
            24 => {
                self.beat_accent[9] = 0.9;
                self.beat_accent[17] = 0.8;
                self.beat_swing[9] = bigbeat;
                self.beat_swing[17] = bigbeat;
            }
            25 => {
                self.beat_accent[6] = 0.9;
                self.beat_accent[11] = 0.8;
                self.beat_accent[16] = 0.7;
                self.beat_swing[6] = bigbeat;
                self.beat_swing[11] = bigbeat;
                self.beat_swing[16] = bigbeat;
            }
            26 => {
                self.beat_accent[8] = 0.9;
                self.beat_accent[15] = 0.8;
                self.beat_swing[8] = bigbeat;
                self.beat_swing[15] = bigbeat;
            }
            27 => {
                self.beat_accent[9] = 0.9;
                self.beat_accent[17] = 0.8;
                self.beat_swing[9] = bigbeat;
                self.beat_swing[17] = bigbeat;
            }
            28 => {
                self.beat_accent[5] = 0.9;
                self.beat_accent[9] = 0.85;
                self.beat_accent[13] = 0.8;
                self.beat_accent[17] = 0.75;
                self.beat_accent[21] = 0.7;
                self.beat_swing[5] = bigbeat;
                self.beat_swing[9] = bigbeat;
                self.beat_swing[13] = bigbeat;
                self.beat_swing[17] = bigbeat;
                self.beat_swing[21] = bigbeat;
            }
            29 => {
                self.beat_accent[6] = 0.9;
                self.beat_accent[11] = 0.8;
                self.beat_accent[16] = 0.7;
                self.beat_swing[6] = bigbeat;
                self.beat_swing[11] = bigbeat;
                self.beat_swing[16] = bigbeat;
            }
            30 => {
                self.beat_accent[8] = 0.9;
                self.beat_accent[15] = 0.8;
                self.beat_accent[22] = 0.7;
                self.beat_swing[8] = bigbeat;
                self.beat_swing[15] = bigbeat;
                self.beat_swing[22] = bigbeat;
            }
            31 => {
                self.beat_accent[9] = 0.9;
                self.beat_accent[17] = 0.8;
                self.beat_swing[9] = bigbeat;
                self.beat_swing[17] = bigbeat;
            }
            32 => {
                self.beat_accent[9] = 0.9;
                self.beat_accent[17] = 0.8;
                self.beat_accent[25] = 0.7;
                self.beat_swing[9] = bigbeat;
                self.beat_swing[17] = bigbeat;
                self.beat_swing[25] = bigbeat;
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
