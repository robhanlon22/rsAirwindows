//! PurestEcho · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Precision,
    delay::{DelayGrid, PreparedHistory as Recording, TapBank},
    noise,
    ramp::{self, Continuous, Crossfade},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = Continuous<ramp::Batched<State>, 5, 0b11110>;

// 32668 design samples plus both neighboring taps at 192 kHz.
type Echoes = Recording<[f64; 2], 142_240>;

#[derive(Debug, Default)]
struct State {
    grid: DelayGrid,
    history: Echoes,
    span: Crossfade<f64>,
    taps: [TapBank<4, 3>; 2],
    noise: noise::Stereo,
}

fn echoes(
    history: &Echoes,
    span: f64,
    grid: &DelayGrid,
    bank: &mut TapBank<4, 3>,
    levels: [f64; 4],
) -> [f64; 2] {
    let mut sum = [0.; 2];
    let ages = [0.25, 0.5, 0.75, 1.].map(|part| span * part);
    let taps = bank.tune(grid, span, || {
        ages.map(|age| {
            let i = age as usize;
            [i, i.saturating_sub(1), i + 1]
        })
    });
    let frames = history.recorded();
    for ((age, level), [mid, early, late]) in ages.into_iter().zip(levels).zip(taps) {
        if level == 0. {
            continue;
        }
        let fraction = age.fract();
        let [a, b, c] = if let Some([i, j]) = grid.exact_pair(age as usize) {
            let previous = if i == 0 { 0 } else { i - (j - i) };
            [i, previous, j].map(|index| history.at(index))
        } else {
            [mid, early, late].map(|head| frames.stereo(head))
        };
        for (ch, total) in sum.iter_mut().enumerate() {
            let sides = b[ch] * (1. - fraction) + c[ch] * fraction;
            *total += (a[ch] + sides) * level;
        }
    }
    sum
}

impl ramp::Segments<5> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            grid: Default::default(),
            history: Echoes::prepared(c),
            span: Default::default(),
            taps: Default::default(),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.history.reset();
        self.span = Crossfade::default();
        self.noise = noise::Stereo::default();
    }

    fn process<'a>(
        &mut self,
        precision: Precision,
        rate: f64,
        segments: impl ExactSizeIterator<Item = ramp::Segment<'a, 5>>,
    ) {
        let grid = self.grid.retune(rate);
        for (params, left, right) in segments {
            let [time, a, b, c, d] = params.map(f64::from);
            let span = metadata::span(time);
            let gain = 1.0 / (1.0 + a + b + c + d);
            for (l, r) in left.iter_mut().zip(right) {
                let dry = self.noise.input(*l, *r);
                self.history.push(dry.map(|sample| sample * (gain * 0.5)));
                let wet = self
                    .span
                    .render_with(span, rate, &mut self.taps, |s, bank| {
                        echoes(&self.history, s, grid, bank, [a, b, c, d])
                    });
                let frame = std::array::from_fn(|i| dry[i] * gain + wet[i]);
                [*l, *r] = self.noise.output(frame, precision);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_impulse_is_lost_at_the_first_or_next_wrap() {
        // At maximum Time, Tap 4 is centered on frame 32668. Its two
        // neighbors carry the other half of the echo's gain.
        let delay = 32668;
        for single in [false, true] {
            let mut effect = (DESCRIPTOR.create)();
            let mut left = vec![0.; 65_536];
            let mut right = left.clone();
            for start in [0, 32_702, 32_768] {
                left[start] = 1.;
                right[start] = -0.5;
            }
            let params = &[1., 0., 0., 0., 1.];
            for (l, r) in left.chunks_mut(127).zip(right.chunks_mut(127)) {
                if single {
                    effect.process_f32(44100., params, l, r);
                } else {
                    effect.process(44100., params, l, r);
                }
            }
            for start in [0, 32_702, 32_768] {
                let at = start + delay;
                for (samples, level) in [(&left, 1.0), (&right, -0.5)] {
                    let total: f64 = samples[at - 1..=at + 1].iter().sum();
                    assert!(
                        (samples[at] - level * 0.25).abs() < 1e-6,
                        "frame {at} got {}",
                        samples[at]
                    );
                    assert!((total - level * 0.5).abs() < 1e-6, "frame {at} sum {total}");
                }
            }
        }
    }
}
