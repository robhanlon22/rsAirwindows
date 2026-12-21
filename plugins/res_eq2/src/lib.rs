//! ResEQ2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, delay::MidPeak, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::MinimumRate<State,2,96000>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    peak: MidPeak,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    const GROUP_TICKS: bool = true;

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [sweep, boost] = params.map(f64::from);
        let frequency = (sweep + 0.15).powf(3.0);
        let amount = boost.powf(2.0);
        self.peak.peak(sample_rate, frequency, amount);
        let (a, tail_l) = left.as_chunks_mut::<2>();
        let (b, tail_r) = right.as_chunks_mut::<2>();
        for (l, r) in a.iter_mut().zip(b) {
            let mut next = self.noise.clone();
            next.advance();
            let pair = self
                .peak
                .process_pair([self.noise.input(l[0], r[0]), next.input(l[1], r[1])]);
            for (i, frame) in pair.into_iter().enumerate() {
                [l[i], r[i]] = self.noise.output(frame, precision);
            }
        }
        for (l, r) in tail_l.iter_mut().zip(tail_r) {
            let input = self.noise.input(*l, *r);
            let frame = self.peak.process(input);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_integer_spacing_reaches_the_last_tap_across_wrap() {
        for stride in 1usize..=2 {
            let mut state = MidPeak::default();
            state.peak(stride as f64 * 96000., 0.5, 1.);
            for _ in 0..511 {
                state.process([0.; 2]);
            }
            let input = [1., -0.25];
            assert_eq!(state.process(input), input.map(|x| x * 0.5));
            for age in 1..=126 * stride {
                let tap = if age % stride == 0 {
                    let i = (age / stride).div_ceil(2);
                    let wave = if i == 1 {
                        2_f64.sin()
                    } else {
                        (i as f64 * 0.5).cos()
                    };
                    wave * 0.25 * ((64 - i) as f64 / 64. * std::f64::consts::FRAC_PI_2).sin()
                } else {
                    0.
                };
                assert_eq!(state.process([0.; 2]), input.map(|x| x * tap));
            }
            assert_eq!(state.process([0.; 2]), [0.; 2]);
        }
    }
}
