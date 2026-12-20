//! Pear2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, noise,
    pear::{Cascade, Pole},
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::RampedSplit<State,4>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    filter: Cascade<16>,
    poles: [[Pole; 2]; 16],
    noise: noise::Stereo,
}

impl airwindows_dsp::resample::Balance<4> for State {
    fn gains(params: &[f32; 4]) -> [f64; 2] {
        // The full gain is direct for a zero-stage bypass. At full
        // bandwidth keep the nonlinear difference on the design clock.
        let [freq, _, stages, mix] = params.map(f64::from);
        let n = (stages.powf(3.) * 16.).ceil() as i32;
        let through = freq.powf(2.).max(0.0001).powi(n);
        [(2. * mix - 1.) * through, (2. - 2. * mix).min(1.)]
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, nonlinear, poles, mix] = params.map(f64::from);
        let controls = [frequency.powf(2.0).max(0.0001), nonlinear.powf(2.), mix];
        let count = (poles.powf(3.) * 16.).ceil() as usize;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame =
                self.filter
                    .process(&mut self.poles, [*l, *r], input, controls, count, rate);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn brief_returns_release_the_quiet_channel() {
    airwindows_validation::checks::assert_depth_release::<State, _>([0.08, 0.5, 1., 1.], 2);
}
