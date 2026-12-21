//! Silken · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, sinc::Moving};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    filter: Moving<true>,
    wet: airwindows_dsp::ramp::Gains<1>,
    noise: noise::Stereo,
    previous: [f64; 2],
}

fn soften(previous: &mut f64, input: f64) -> f64 {
    let speed = 1.0 / input.abs().max(1.0);
    let next = input.sin() * 0.9549925859 * speed + *previous * (1.0 - speed);
    // The original descending copy carries the newest value all the way
    // to slot zero each sample. Only the preceding frame is audible.
    std::mem::replace(previous, next)
}

impl Kernel<3> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            filter: Moving::prepared(c),
            wet: Default::default(),
            noise: Default::default(),
            previous: [0.; 2],
        }
    }

    fn reset(&mut self) {
        self.filter.reset();
        self.wet = Default::default();
        self.noise = noise::Stereo::default();
        self.previous = [0.0; 2];
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[silken, control, window] = params;
        let target = [f64::from(silken)];
        let length = f64::from(window * window) * 256.0 + 2.0;
        self.filter.tune_silken(length, control, sample_rate);
        // Only the wet mix uses the continuous ramp. Keep its two stages and the
        // original f32 rounding, while tuning Frequency and Window once.
        let mut finish = |(sum, aligned): ([f64; 2], [f64; 2])| {
            let wet = f64::from(self.wet.follow(target, sample_rate)[0] as f32);
            let frame = std::array::from_fn(|i| {
                aligned[i] * (wet + 1.0) - soften(&mut self.previous[i], sum[i]) * wet
            });
            self.noise.output(frame, precision)
        };
        let (l, lt) = left.as_chunks_mut::<4>();
        let (r, rt) = right.as_chunks_mut::<4>();
        for (left, right) in l.iter_mut().zip(r) {
            let frames = std::array::from_fn(|i| [left[i], right[i]]);
            let aligned = self.filter.process_four(frames);
            for (i, pair) in aligned.into_iter().enumerate() {
                [left[i], right[i]] = finish(pair);
            }
        }
        for (l, r) in lt.iter_mut().zip(rt) {
            [*l, *r] = finish(self.filter.process([*l, *r]));
        }
    }
}
