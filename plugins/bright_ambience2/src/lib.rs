//! BrightAmbience2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise,
    reverb::ambience::{Cluster, Delay},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    delay: Delay<f32>,
    feedback: [f64; 2],
    return_scale: f64,
    noise: noise::Stereo,
}

struct Reflections {
    cluster: Cluster,
    normalizer: f64,
    return_scale: f64,
    amount: f64,
}

impl Reflections {
    fn new(start: f32, length: f32, feedback: f32) -> Self {
        let index = |x: f32| (f64::from(x).powf(2.0) * 480.0) as usize + 1;
        let cluster = Cluster::new(index(start), index(length));
        let count = cluster.count() as f64;
        Self {
            cluster,
            normalizer: count.sqrt(),
            return_scale: (count + 1.0).sqrt(),
            amount: 1.0 - (1.0 - f64::from(feedback)).powf(2.0),
        }
    }
}

impl State {
    fn reflect(&mut self, source: [f64; 2], settings: &Reflections) -> [f64; 2] {
        let input = std::array::from_fn(|ch| {
            // The delay stores floats even on the double path. A value
            // outside that format must not poison later feedback.
            let sample =
                (source[ch] + self.feedback[ch].sin() / self.return_scale * settings.amount) as f32;
            if sample.is_normal() { sample } else { 0.0 }
        });
        let sum = settings.cluster.reflect(&mut self.delay, input);
        let echoes = sum.map(|x| x / settings.normalizer);
        // Each feedback smoother receives the opposite channel.
        self.feedback = std::array::from_fn(|ch| {
            noise::flush_tiny(math::one_pole(
                self.feedback[ch],
                echoes[1 - ch],
                settings.amount,
            ))
        });
        // Let the excess normalisation leave with the old reflections.
        // Scaling the angle before sin can change the return's polarity.
        if self.return_scale > settings.return_scale {
            let next = settings.return_scale
                + math::one_pole(
                    self.return_scale - settings.return_scale,
                    0.,
                    settings.amount,
                );
            // The last change can be smaller than half a step at this scale.
            self.return_scale = if next < self.return_scale {
                next
            } else {
                settings.return_scale
            };
        }
        echoes
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.delay.reset();
        self.feedback = [0.; 2];
        self.return_scale = 0.;
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if left.is_empty() {
            return;
        }
        let &[start, length, feedback, mix] = params;
        let settings = Reflections::new(start, length, feedback);
        // A longer cluster needs its full divisor immediately. After a
        // shrink the echoes in the smoother still came from the old room.
        self.return_scale = self.return_scale.max(settings.return_scale);
        let wet = f64::from(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            // Keep the input noise guard out of the recirculating signal.
            let echoes = self.reflect([*l, *r], &settings);
            [*l, *r] = self.noise.output(math::mix(dry, echoes, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feedback_does_not_gain_energy_when_a_cluster_shrinks() {
        let mut effect = State::default();
        for impulse_amplitude in [0., 1e-6] {
            effect.reset();
            let mut peak = 0_f64;
            for i in 0..4096 {
                let mut left = [if i == 0 { impulse_amplitude } else { 0. }];
                let mut right = [0.];
                let length = if i == 0 || i % 2 == 1 { 0.185 } else { 0. };
                let feedback = if i == 0 { 0. } else { 1. };
                effect.render(
                    Precision::Double,
                    44_100.,
                    &[0., length, feedback, 1.],
                    &mut left,
                    &mut right,
                );
                peak = peak.max(left[0].abs()).max(right[0].abs());
                assert!(left[0].is_finite() && right[0].is_finite());
            }
            if impulse_amplitude == 0. {
                assert_eq!(peak, 0.);
            } else {
                assert!((1e-7..1e-6).contains(&peak), "peak {peak}");
            }
        }
    }

    #[test]
    fn shortening_the_room_keeps_the_old_feedback_angle() {
        for (length, channels) in [(0., 1.), (0.18, 16.)] {
            for feedback in [0.1, 1.] {
                let mut state = State::default();
                let dry = [0., 0.185, 0., 0.];
                state.render(
                    Precision::Double,
                    44100.,
                    &dry,
                    &mut [0.875; 300],
                    &mut [0.; 300],
                );
                state.render(
                    Precision::Double,
                    44100.,
                    &[0., 0.185, feedback, 0.],
                    &mut [0.],
                    &mut [0.],
                );
                let settings = Reflections::new(0., length, feedback);
                let angle = 0.875 * 17_f64.sqrt() * settings.amount;
                let mut r = [0.; 8];
                state.render(
                    Precision::Double,
                    44100.,
                    &[0., length, feedback, 1.],
                    &mut [0.; 8],
                    &mut r,
                );
                let expected = angle.sin() * settings.amount / (18_f64 * channels).sqrt();
                assert!((r[7] - expected).abs() < 1e-7, "{} vs {expected}", r[7]);
            }
        }
    }

    #[test]
    fn a_shorter_cluster_settles_at_its_exact_divisor() {
        let mut state = State::default();
        state.render(
            Precision::Double,
            44100.,
            &[0., 0.185, 0., 1.],
            &mut [0.],
            &mut [0.],
        );
        for _ in 0..8 {
            state.render(
                Precision::Double,
                44100.,
                &[0.; 4],
                &mut [0.; 1024],
                &mut [0.; 1024],
            );
        }
        assert_eq!(state.return_scale, 2_f64.sqrt());
    }

    #[test]
    fn an_out_of_range_double_cannot_poison_the_float_delay() {
        let mut effect = State::default();
        let mut l = [0.; 128];
        let mut r = l;
        l[0] = f64::MAX;
        l[1] = 4.;
        r[0] = -4.;
        effect.render(
            Precision::Double,
            44_100.,
            &[0., 0., 1., 1.],
            &mut l,
            &mut r,
        );
        assert!(l.iter().chain(&r).all(|x| x.is_finite()));
        assert_eq!(l[5], 0.);
        assert_eq!(l[6], 4.);
        assert_eq!(r[7], -4.);
    }
}
