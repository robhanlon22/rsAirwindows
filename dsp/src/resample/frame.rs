//! Sample-at-a-time wet returns for clean graph processors.
use super::{
    parallel::{Bridge, capacity},
    wet::{Blend, Routing},
};

/// Clock one wet kernel at 44.1 kHz, including graphs below that rate.
/// A full return window at 8 kHz needs ceil(48 * 44100 / 8000) + 2
/// taps. Preparation shrinks the ring at higher rates.
#[derive(Debug)]
pub struct FrameReturn<const N: usize, const MIX: usize> {
    clock: Bridge<[f32; N], 44100, 512>,
    mix: Blend<MIX>,
}

impl<const N: usize, const MIX: usize> FrameReturn<N, MIX> {
    /// Prepare at the graph rate checked by the direct processor.
    ///
    /// # Panics
    /// Panics outside 8–192 kHz.
    pub fn new(rate: f64) -> Self {
        assert!(
            (8000.0..=192000.0).contains(&rate),
            "invalid graph rate {rate}"
        );
        let mut clock = Bridge::prepared(crate::Preparation(rate));
        clock.start_at_zero(rate);
        Self {
            clock,
            mix: <Blend<MIX> as Routing<N>>::prepared(capacity::<44100>(false, rate)),
        }
    }

    pub fn reset(&mut self) {
        let rate = self.clock.rate();
        self.clock.reset();
        self.clock.start_at_zero(rate);
        <Blend<MIX> as Routing<N>>::clear(&mut self.mix);
    }

    /// The wet state advances even when the aligned mix is fully dry.
    #[inline]
    pub fn process(
        &mut self,
        input: [f64; 2],
        params: [f32; N],
        mut wet: impl FnMut([f64; 2], &[f32; N]) -> [f64; 2],
    ) -> [f64; 2] {
        let mut tick = self.clock.capture(input, input, params);
        while let Some((frame, controls)) = tick {
            self.clock.push(wet(frame, &controls));
            tick = self.clock.next();
        }
        let mix = self.mix.level(&params, self.clock.indices());
        if mix == 0. {
            return self.clock.direct();
        }
        let (output, dry) = self.clock.frame();
        std::array::from_fn(|ch| dry[ch] * (1. - mix) + output[ch] * mix)
    }
}

#[cfg(test)]
mod tests {
    use super::FrameReturn;
    use crate::resample::parallel_latency;

    #[test]
    fn the_first_tick_is_at_zero_and_all_source_intervals_are_covered() {
        for rate in [
            8000.1, 8000.01, 8000., 11025., 16001., 32000., 44100., 47952.048, 192000.,
        ] {
            let mut converter = FrameReturn::<2, 1>::new(rate);
            let start = parallel_latency(rate) as usize / 2;
            let mut ticks = 0;
            for frame in 0..512 {
                converter.process([0.; 2], [frame as f32 / 512., 1.], |x, p| {
                    let center = f64::from(ticks) * rate / 44100.;
                    assert_eq!(
                        p[0],
                        center.floor() as f32 / 512.,
                        "{rate} Hz, tick {ticks}"
                    );
                    ticks += 1;
                    x
                });
                let expected = if frame < start {
                    0
                } else {
                    1 + ((frame - start) as f64 * 44100. / rate).floor() as i32
                };
                assert_eq!(ticks, expected, "{rate} Hz, frame {frame}");
            }
        }
    }

    #[test]
    fn the_complete_return_window_tracks_a_delayed_constant_and_impulse() {
        for rate in [
            8000., 8001., 11025., 22050., 32000., 44100., 48000., 96000., 192000.,
        ] {
            let mut converter = FrameReturn::<1, 0>::new(rate);
            let latency = parallel_latency(rate) as usize;
            let mut peak = (0, 0.);
            let mut sum = 0.;
            for i in 0..1200 {
                let input = [1., if i == 512 { 1. } else { 0. }];
                let [dc, impulse] = converter.process(input, [1.], |x, _| x);
                if i > latency * 2 + 1 {
                    assert!((dc - 1.).abs() < 1e-13, "{rate} Hz, frame {i}");
                }
                if impulse.abs() > peak.1 {
                    peak = (i, impulse.abs());
                }
                sum += impulse;
            }
            assert_eq!(peak.0, 512 + latency, "{rate} Hz");
            assert!((sum - 1.).abs() < 0.0001, "{rate} Hz, area {sum}");
        }
    }
}
