//! Aura · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise,
    stages::StereoSilence,
    vinyl::{MovingAverage, window},
};

// Keep the recursive velocity and its fractional window on one grid.
type Clocked = airwindows_dsp::resample::Wet<State, 2, 1>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Clocked, 2, 3, airwindows_dsp::ramp::AfterQuiet<3>>, metadata::METADATA);

// Voicing spans ten samples. Dry/Wet adds at most one fractional tap.
const TAPS: usize = 11;
// Above this feedback, the alternating component can persist during silence.
const TAIL_LIMIT: f64 = 0.99;

#[derive(Debug, Default)]
struct Channel {
    last: f64,
    velocity: f64,
    corrections: MovingAverage<TAPS>,
}

impl Channel {
    fn process(&mut self, input: f64, weights: &[f64; TAPS], damping: f64) -> f64 {
        let correction = self.velocity - (self.last - input);
        let velocity = self.velocity + self.corrections.push(correction, weights);
        self.last += velocity;
        self.velocity = -velocity * damping;
        self.last
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    damping: f64,
    silence: StereoSilence,
    noise: noise::Stereo,
}

impl State {
    fn retune(&mut self, damping: f64) {
        if damping == self.damping {
            return;
        }
        // Reusing all the momentum of the old filter under the new
        // coefficients can pump the resonance on each switch. Preserve
        // position and shed momentum in proportion to the change.
        let mut retained = 1.0 - (damping - self.damping).abs();
        // As feedback approaches unity, reduce old motion in proportion
        // to the loss left in each cycle. At unity the alternating mode
        // never decays, so it must start empty even above the noise floor.
        if damping > TAIL_LIMIT && damping > self.damping {
            retained *= (1.0 - damping) / (1.0 - self.damping.max(TAIL_LIMIT));
        }
        for channel in &mut self.channels {
            channel.velocity *= retained;
            channel.corrections.attenuate(retained);
        }
        self.damping = damping;
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [voicing, wet] = params.map(f64::from);
        let length = voicing * 10.0;
        let extension = wet.powf(3.0) * 0.187859642462067;
        let weights = window((length + extension).max(1.0), length.max(1.0));
        let damping = (voicing * (1.0 - extension)).powf(2.0);
        self.retune(damping);
        self.silence.visit(left, right, |l, r, quiet| {
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|ch| {
                // At maximum Voicing and full dry the pole at Nyquist
                // never decays. Let it settle after the normal tail.
                let feedback = if quiet[ch] {
                    damping.min(TAIL_LIMIT)
                } else {
                    damping
                };
                self.channels[ch].process(dry[ch], &weights, feedback)
            });
            [*l, *r] = self.noise.output(math::mix(dry, frame, wet), precision);
        });
    }
}

#[test]
fn fast_automation_cannot_pump_the_velocity_history() {
    for (a, b, n, m) in [
        ([1., 1.], [0.5, 1.], 4, 3),
        ([1., 1.], [1., 0.], 5, 57),
        ([1., 0.], [0.8, 0.], 50, 5),
    ] {
        let mut aura = State::default();
        for cycle in 0..512 {
            for (controls, frames) in [(a, n), (b, m)] {
                let mut l = [0.; 64];
                if cycle == 0 && controls == a {
                    l[0] = 0.25;
                }
                let mut r = l.map(|x| -x);
                aura.render(
                    Precision::Double,
                    44_100.,
                    &controls,
                    &mut l[..frames],
                    &mut r[..frames],
                );
                let limit = if cycle < 128 { 1.0 } else { 1e-5 };
                // A fully dry mix can mask an unstable internal filter.
                for ch in &aura.channels {
                    assert!(
                        ch.last.abs() < limit && ch.velocity.abs() < limit,
                        "{controls:?} cycle {cycle}, {ch:?}"
                    );
                }
                assert!(l.iter().chain(&r).all(|x| x.abs() < limit));
            }
        }
    }
}

#[test]
fn the_dry_endpoint_cannot_sustain_a_nyquist_tone() {
    for wet in [0., 0.01] {
        let mut aura = State::default();
        let mut live = State::default();
        for p in [&mut aura, &mut live] {
            p.render(
                Precision::Double,
                44_100.,
                &[1., 1.],
                &mut [0.25],
                &mut [-0.25],
            );
        }
        for _ in 0..64 {
            let mut r = [0.125; 1024];
            let mut reference = r;
            aura.render(
                Precision::Double,
                44_100.,
                &[1., wet],
                &mut [0.; 1024],
                &mut r,
            );
            live.render(
                Precision::Double,
                44_100.,
                &[1., wet],
                &mut [0.125; 1024],
                &mut reference,
            );
            assert_eq!(r, reference);
        }
        let mut tail = [0.; 1024];
        aura.render(
            Precision::Double,
            44_100.,
            &[1., 1.],
            &mut tail,
            &mut [0.; 1024],
        );
        assert!(tail.iter().all(|x| x.abs() < 1e-5));
    }
}

#[test]
fn a_low_noise_floor_cannot_keep_the_old_velocity_alive() {
    let floor = 2.0_f64.powi(-30);
    for wet in [0., 0.01] {
        let mut state = State::default();
        state.render(
            Precision::Double,
            44_100.,
            &[1., 1.],
            &mut [0.25],
            &mut [-0.25],
        );
        for _ in 0..64 {
            state.render(
                Precision::Double,
                44_100.,
                &[1., wet],
                &mut [floor; 1024],
                &mut [-floor; 1024],
            );
        }
        for channel in &state.channels {
            assert!(channel.velocity.abs() < 1e-5, "{wet} {channel:?}");
        }
        let mut l = [floor; 1024];
        let mut r = [-floor; 1024];
        state.render(Precision::Double, 44_100., &[1., 1.], &mut l, &mut r);
        assert!(l.iter().chain(&r).all(|x| x.abs() < 1e-6));
    }
}
