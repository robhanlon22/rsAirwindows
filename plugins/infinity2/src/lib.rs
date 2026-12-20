//! Infinity2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise, resample::WetClock, reverb::infinity::Network,
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 6, airwindows_dsp::resample::Linear<5>>;

#[derive(Debug, Default)]
struct State {
    network: Network,
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.network.reset();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [filter, size, damping, allpass, feedback, _] = params.map(f64::from);
        let damping = damping.powf(2.0) * 0.5;
        let feedback = 1.0 - (1.0 - feedback).powf(4.0);
        self.network.tune(
            WetClock::BASE,
            filter,
            size.powf(2.0) * 99.0 + 1.0,
            [damping; 8],
            left.len(),
        );
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let input = self.network.filter(dry);
            // The raw mix takes the original input before the low-pass filter.
            let [a, b, c, d] = self
                .network
                .diffuse(input)
                .map(|tap| math::mix(dry, tap, allpass));
            let sends = [a, b, c, d, a, b, c, d];
            let output = self.network.output(sends, dry, feedback);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn alternating_damping_cannot_start_a_drone() {
    let mut state = State::default();
    let mut peak = 0_f64;
    for block in 0..16384 {
        let mut l = [0.; 3];
        let mut r = l;
        if block == 0 {
            l[0] = 1e-6;
        }
        let damping = if block % 2 == 0 { 1. } else { 0. };
        state.render(
            Precision::Double,
            44100.,
            &[1., 0., damping, 0., 1., 1.],
            &mut l,
            &mut r,
        );
        for x in l.into_iter().chain(r) {
            assert!(x.is_finite());
            peak = peak.max(x.abs());
        }
    }
    assert!((1e-7..1e-6).contains(&peak));
}
