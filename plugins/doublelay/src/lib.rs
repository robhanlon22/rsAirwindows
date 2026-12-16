//! Doublelay · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, clip,
    delay::{History, modulation::Emphasis},
    math, noise,
    pitch::detune::{Voice, speeds},
    resample,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

const DELAY_FRAMES: usize = 48005;

type Delay = History<[f64; 2], DELAY_FRAMES>;

fn delayed_pair(history: &mut Delay, input: [f64; 2], taps: [usize; 2]) -> [f64; 2] {
    history.push(input);
    std::array::from_fn(|i| history.at(taps[i])[i])
}

#[derive(Debug, Default)]
struct Feedback {
    previous: [f64; 2],
    dc: [f64; 2],
}

impl Feedback {
    // Remove subsonic energy from the return. With both delays at zero,
    // full feedback otherwise integrates even a single unipolar impulse.
    fn returns(&mut self, amount: f64, direct: f64, cross: f64) -> [f64; 2] {
        let [l, r] = std::array::from_fn(|ch| {
            self.dc[ch] = math::one_pole(self.dc[ch], self.previous[ch], amount);
            self.previous[ch] - self.dc[ch]
        });
        // Apply the knee only to the signal recirculating in the loop.
        [l * direct + r * cross, r * direct + l * cross].map(|x| clip::soft_limit(x, 0.5))
    }
}

#[derive(Debug, Default)]
struct State {
    emphasis: Emphasis,
    voices: [Voice; 2],
    delay: Delay,
    feedback: Feedback,
    interpolation: resample::Interpolator,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.delay.reset();
        for voice in &mut self.voices {
            voice.reset();
        }
        self.feedback = Feedback::default();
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
        let dc_cut = std::f64::consts::TAU * 5.0 * f64::from(period) / rate;
        let direct = f64::from(feedback) * 0.6180339887498949;
        let cross = f64::from(feedback) * (1.0 - 0.6180339887498949);
        let wet = f64::from(wet);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                let [a, b] = self.emphasis.process(dry);
                let [fl, fr] = self.feedback.returns(dc_cut, direct, cross);
                let input = [a + fl, b + fr];
                let [a, b] = delayed_pair(&mut self.delay, input, taps);
                self.feedback.previous = [
                    self.voices[0].process(a, speed_l),
                    self.voices[1].process(b, speed_r),
                ];
                self.interpolation.push(self.feedback.previous);
            }
            let frame = math::mix(dry, self.interpolation.frame(), wet);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DELAY_FRAMES, Delay, delayed_pair};

    #[test]
    fn changing_taps_keeps_stereo_history_across_wrap() {
        let mut delay = Delay::default();
        for _ in 1..DELAY_FRAMES {
            delayed_pair(&mut delay, [0.0; 2], [1, 1]);
        }
        assert_eq!(delayed_pair(&mut delay, [1., 2.], [0, 1]), [1., 0.]);
        assert_eq!(delayed_pair(&mut delay, [3., 4.], [1, 0]), [1., 4.]);
        assert_eq!(delayed_pair(&mut delay, [0., 0.], [1, 2]), [3., 2.]);
        delay.reset();
        assert_eq!(delayed_pair(&mut delay, [0., 0.], [1, 2]), [0., 0.]);
    }
}
