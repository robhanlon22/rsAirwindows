//! Doublelay · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    delay::modulation::Emphasis,
    math, noise,
    pitch::detune::{Voice, speeds},
    resample,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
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

const DELAY_FRAMES: usize = 48005;

/// Write backwards. A zero-length tap reads the current input. Changing a tap
/// leaves the other channel's timing and all earlier writes intact.
#[derive(Debug)]
struct Delay {
    frames: Box<[[f64; 2]]>,
    cursor: usize,
}

impl Default for Delay {
    fn default() -> Self {
        Self {
            frames: vec![[0.0; 2]; DELAY_FRAMES].into_boxed_slice(),
            cursor: 0,
        }
    }
}

impl Delay {
    fn reset(&mut self) {
        self.frames.fill([0.0; 2]);
        self.cursor = 0;
    }

    fn process(&mut self, input: [f64; 2], taps: [usize; 2]) -> [f64; 2] {
        if self.cursor == 0 {
            self.cursor = DELAY_FRAMES;
        }
        self.cursor -= 1;
        self.frames[self.cursor] = input;
        std::array::from_fn(|i| self.frames[(self.cursor + taps[i]) % DELAY_FRAMES][i])
    }
}

#[derive(Debug, Default)]
struct State {
    emphasis: Emphasis,
    voices: [Voice; 2],
    delay: Delay,
    feedback: [f64; 2],
    interpolation: resample::Interpolator,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.delay.reset();
        for voice in &mut self.voices {
            voice.reset();
        }
        self.feedback = [0.0; 2];
        self.emphasis = Emphasis::default();
        self.interpolation = resample::Interpolator::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[detune, left_time, right_time, feedback, wet] = params;
        let period = self.interpolation.configure(math::scale(rate));
        // The original tap lengths use the internal rate rounded to f32.
        let scale = (f64::from(rate as f32 / period as f32) / 48001.0).clamp(0.0, 0.99999);
        let range = (48000.0 * scale) as usize as f32;
        let taps = [left_time, right_time].map(|t| (t * range) as usize);
        let [speed_l, speed_r] = speeds(detune);
        let direct = f64::from(feedback) * 0.6180339887498949;
        let cross = f64::from(feedback) * (1.0 - 0.6180339887498949);
        let wet = f64::from(wet);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                let [a, b] = self.emphasis.process(dry);
                let [fl, fr] = self.feedback;
                let input = [a + fl * direct + fr * cross, b + fr * direct + fl * cross];
                let [a, b] = self.delay.process(input, taps);
                self.feedback = [
                    self.voices[0].process(a, speed_l),
                    self.voices[1].process(b, speed_r),
                ];
                self.interpolation.push([
                    self.feedback[0] * wet + dry[0] * (1.0 - wet),
                    self.feedback[1] * wet + dry[1] * (1.0 - wet),
                ]);
            }
            [*l, *r] = self.noise.output(self.interpolation.frame(), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DELAY_FRAMES, Delay};

    #[test]
    fn changing_taps_keeps_stereo_history_across_wrap() {
        let mut delay = Delay::default();
        for _ in 1..DELAY_FRAMES {
            delay.process([0.0; 2], [1, 1]);
        }
        assert_eq!(delay.process([1., 2.], [0, 1]), [1., 0.]);
        assert_eq!(delay.process([3., 4.], [1, 0]), [1., 4.]);
        assert_eq!(delay.process([0., 0.], [1, 2]), [3., 2.]);
        delay.reset();
        assert_eq!(delay.process([0., 0.], [1, 2]), [0., 0.]);
    }
}
