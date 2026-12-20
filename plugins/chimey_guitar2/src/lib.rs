//! ChimeyGuitar2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, guitar, math, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Retraced<guitar::Voiced<State>, 10, 0b0100000000>,
    metadata::METADATA
);

#[derive(Default)]
struct State {
    bands: airwindows_dsp::ramp::Levels<10>,
    trim: airwindows_dsp::ramp::Level,
    threshold: airwindows_dsp::ramp::Control,
    selection: airwindows_dsp::stages::Selection<20>,
    noise: noise::Stereo,
    eq: guitar::Stack<9>,
    speaker: [guitar::Speaker; 2],
    compressor: [Compressor; 2],
}

#[derive(Clone, Copy)]
struct Compressor {
    gain: f64,
    speed: f64,
}

impl Default for Compressor {
    fn default() -> Self {
        Self {
            gain: 1.0,
            speed: 100.0,
        }
    }
}

impl Compressor {
    fn process(&mut self, mut sample: f64, threshold: f64, target: f64) -> f64 {
        sample *= self.gain / threshold;
        if f64::abs(sample) > threshold {
            self.gain *= self.speed;
            if threshold / f64::abs(sample) < threshold {
                self.gain += threshold * f64::abs(sample);
            } else {
                self.gain -= threshold / f64::abs(sample);
            }
            self.gain /= self.speed;
        } else {
            self.gain *= self.speed * self.speed;
            self.gain += 1.1 + threshold - f64::abs(sample);
            self.gain /= self.speed * self.speed;
        }
        self.gain = f64::max(f64::min(self.gain, 1.0), threshold);
        sample *= self.gain * self.gain;
        self.speed = f64::max(
            f64::min(
                (self.speed * (self.speed - 1.0) + f64::abs(sample * target)) / self.speed,
                target * 2.0,
            ),
            target,
        );
        sample
    }
}

impl Kernel<10> for State {
    fn reset(&mut self) {
        self.bands = Default::default();
        self.trim = Default::default();
        self.threshold = Default::default();
        self.selection = Default::default();
        self.eq.clear();
        self.noise = Default::default();
        self.speaker = Default::default();
        self.compressor = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let gains = guitar::voicing(params);
        let high = f64::from(params[6]);
        let low = f64::from(params[7]).powf(4.);
        let trim = f64::from(params[9]);
        let amount = f64::from(params[0]);
        let depth = airwindows_dsp::stages::floor_depth(amount.powf(3.0) * 20.0);
        let poles = depth.ceil() as usize;
        let threshold = 1.0 - (amount * 0.9).powf(2.0);
        let speed = (f64::from(params[8]) * 180.0 + 20.0) * scale;
        let frequency = 0.9 / scale;
        let tuning = 0.618033988749894;
        let quiet = self.eq.prepare(poles, left, right, |stage| {
            if stage == 0 {
                self.compressor = Default::default();
                self.threshold = Default::default();
            }
        });
        for (speaker, silent) in self.speaker.iter_mut().zip(quiet) {
            speaker.prepare_at(low, high, left.len(), silent, rate);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let gains = self.bands.follow(gains, rate);
            let trim = self.trim.follow(trim, rate);
            // The shared detector is idle at zero depth. Render the
            // outgoing tap from a copy so the fade cannot erase the
            // stored gain or change the original retirement deadline.
            let mut outgoing;
            let (compressor, threshold) = if poles == 0 {
                outgoing = self.compressor;
                (&mut outgoing, self.threshold.current().unwrap_or(threshold))
            } else {
                (
                    &mut self.compressor,
                    self.threshold.at_rate(threshold, rate),
                )
            };
            let frame = self.noise.high_gain_input(*l, *r);
            let frame = self.selection.process_fractional_mapped(
                depth,
                rate,
                frame,
                |stage, frame, weight| {
                    let mut frame = self.eq.equalize(stage, frame, &gains, frequency, tuning);
                    for (ch, x) in frame.iter_mut().enumerate() {
                        let detector = &mut compressor[ch];
                        let previous = *detector;
                        *x = detector.process(*x, threshold, speed);
                        if weight < 1. {
                            detector.gain =
                                previous.gain + (detector.gain - previous.gain) * weight;
                            detector.speed =
                                previous.speed + (detector.speed - previous.speed) * weight;
                        }
                    }
                    frame
                },
                |_, frame| {
                    frame.map(|x| {
                        x.clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2)
                            .sin()
                    })
                },
            );
            let output = std::array::from_fn(|ch| self.speaker[ch].process(frame[ch]) * trim);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
