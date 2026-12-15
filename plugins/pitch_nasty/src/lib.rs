//! PitchNasty · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PitchNasty",
    "rspitn",
    &[
        Parameter::new("Note", 0.0).curve(|x| (x * 24.0).trunc() - 12.0),
        Parameter::new("Bend", 0.0).linear(-12.0, 12.0),
        Parameter::new("Grind", 0.25).curve(|x| (x * 72.0).trunc() - 36.0),
        Parameter::new("Feedbck", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

type Frame = [f64; 2];

struct Grain {
    width: f64,
    speed: f64,
}

impl Grain {
    fn new(rate: f64, note: f32, bend: f32, grind: f32) -> Self {
        // The two stepped controls quantize at host precision.
        let note = f64::from((note * 24.0) as i32 - 12);
        let bend = f64::from(bend) * 24.0 - 12.0;
        let speed = 2.0f64.powf(note / 12.0) * 2.0f64.powf(bend / 12.0);
        let semitones = f64::from((grind * 72.0) as i32 - 36);
        let width = (1.0 / 261.6 * rate / 2.0f64.powf(semitones / 12.0)).min(9990.0);
        Self { width, speed }
    }
}

struct Heads {
    write: usize,
    read: f64,
    wrapped: bool,
    fade: Frame,
}

impl Default for Heads {
    fn default() -> Self {
        Self {
            write: 1,
            read: 1.0,
            wrapped: false,
            fade: [0.0; 2],
        }
    }
}

impl Heads {
    fn advance(&mut self, grain: &Grain) {
        self.write += 1;
        self.read += grain.speed;
        if self.wrapped && self.read > self.write as f64 {
            self.fade = [1.0; 2];
            self.wrapped = false;
        }
        // Subtract once even after a large width reduction. The heads
        // traverse pending history before settling into the shorter grain.
        if self.write as f64 > grain.width {
            self.write = (self.write as f64 - grain.width) as usize;
        }
        if self.read > grain.width {
            self.read -= grain.width;
            self.wrapped = true;
        }
    }

    fn splice(&mut self, line: &[Frame], width: f64) -> Frame {
        let end = width as usize;
        let slot = |i: usize| if i > end { i - (end + 1) } else { i };
        let count = self.read as usize;
        let fraction = self.read.fract();
        let a = line[slot(count)];
        let b = line[slot(count + 1)];
        let direct = line[self.write];
        std::array::from_fn(|ch| {
            let pitched = a[ch] * (1.0 - fraction) + b[ch] * fraction;
            let difference = (pitched - direct[ch]).abs();
            let fade = &mut self.fade[ch];
            if *fade > difference * 2.0 {
                *fade = *fade * 0.5 + difference;
            }
            direct[ch] * *fade + pitched * (1.0 - *fade)
        })
    }
}

struct State {
    line: Box<[Frame]>,
    heads: Heads,
    feedback: Frame,
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self {
            line: vec![[0.0; 2]; 10002].into_boxed_slice(),
            heads: Heads::default(),
            feedback: [0.0; 2],
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.line.fill([0.0; 2]);
        self.heads = Default::default();
        self.feedback = [0.0; 2];
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[note, bend, grind, feedback, trim, wet] = params;
        let grain = Grain::new(rate, note, bend, grind);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            self.line[self.heads.write] = std::array::from_fn(|ch| {
                let last = self.feedback[ch];
                (dry[ch] + last * f64::from(feedback)) / last.abs().max(1.0)
            });
            self.heads.advance(&grain);
            self.feedback = self.heads.splice(&self.line, grain.width);
            let pitched = self.feedback.map(|x| x * f64::from(trim));
            [*l, *r] = self
                .noise
                .output(math::mix(dry, pitched, f64::from(wet)), precision);
        }
    }
}
