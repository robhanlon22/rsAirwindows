//! Infinity2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise, ramp::Control, resample::WetClock, reverb::infinity::Network,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    network: Network,
    clock: WetClock,
    mix: Control,
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.network.reset();
        self.clock = Default::default();
        self.mix = Default::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [filter, size, damping, allpass, feedback, wet] = params.map(f64::from);
        let damping = damping.powf(2.0) * 0.5;
        let feedback = 1.0 - (1.0 - feedback).powf(4.0);
        let moving = self.network.tune(
            WetClock::BASE,
            filter,
            size.powf(2.0) * 99.0 + 1.0,
            [damping; 8],
            self.clock.ticks(sample_rate, left.len()),
        );
        if moving {
            self.process::<true>(
                precision,
                sample_rate,
                [left, right],
                wet,
                allpass,
                feedback,
            );
        } else {
            self.process::<false>(
                precision,
                sample_rate,
                [left, right],
                wet,
                allpass,
                feedback,
            );
        }
    }
}

impl State {
    fn process<const MOVING: bool>(
        &mut self,
        precision: Precision,
        rate: f64,
        [left, right]: [&mut [f64]; 2],
        target: f64,
        allpass: f64,
        feedback: f64,
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let wet = self.mix.at_rate(target, rate);
            if let Some(dry) = self.clock.input(dry, rate) {
                let input = self.network.filter(dry);
                // The raw mix takes the original input before the low-pass filter.
                let [a, b, c, d] = self
                    .network
                    .diffuse::<MOVING>(input)
                    .map(|tap| math::mix(dry, tap, allpass));
                let sends = [a, b, c, d, a, b, c, d];
                let output = self.network.output::<MOVING>(sends, dry, feedback);
                self.clock.push(output);
            }
            [*l, *r] = self
                .noise
                .output(math::mix(dry, self.clock.smooth(), wet), precision);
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
