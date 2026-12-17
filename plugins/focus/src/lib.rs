//! Focus · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    biquad::TransposedState,
    distortion::Shaper,
    filters::{Bandpass, Coefficients, Feedback},
    math, noise,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    band: [TransposedState; 2],
    rate: f64,
    feedback: [f64; 2],
    noise: noise::Stereo,
}

struct Settings {
    boost: f64,
    output: f64,
    coefficients: Coefficients,
    shaper: Shaper,
}

impl Settings {
    fn process(&self, history: &mut TransposedState, dry: f64) -> f64 {
        let filtered = history.bandpass(dry.sin(), self.coefficients);
        let band = filtered.clamp(-1.0, 1.0).asin();
        let remainder = dry - band;
        self.shaper.apply(band * self.boost) * self.output + remainder
    }

    // Isolating the loop from coefficient setup reduces register
    // spills around the trig calls on Apple silicon.
    #[inline(never)]
    fn render(
        &self,
        band: &mut [TransposedState; 2],
        noise: &mut noise::Stereo,
        precision: Precision,
        wet: f64,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let dry = noise.input(*l, *r);
            let output = std::array::from_fn(|ch| self.process(&mut band[ch], dry[ch]));
            [*l, *r] = noise.output(math::mix(dry, output, wet), precision);
        }
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[boost, focus, mode, output, wet] = params;
        let resonance = (f64::from(focus).powf(3.0) * 2.0).powf(2.0) + 0.0001;
        let settings = Settings {
            boost: 10.0_f64.powf(f64::from(boost) * 12.0 / 20.0),
            output: f64::from(output),
            coefficients: Coefficients::tune::<Bandpass>(3515.775 / rate, resonance),
            shaper: Shaper::new(mode, 1.6),
        };
        if self.rate != rate {
            Feedback::transfer(
                self.feedback,
                settings.coefficients.feedback,
                &mut self.band,
            );
            self.rate = rate;
        }
        self.feedback = settings.coefficients.feedback;
        settings.render(
            &mut self.band,
            &mut self.noise,
            precision,
            f64::from(wet),
            left,
            right,
        );
    }
}

#[test]
fn impulse_response_decays_across_alternating_sample_rates() {
    airwindows_validation::checks::assert_rate_decay::<State, _>(
        &[0., 1., 0., 0., 1.],
        [(44_100, 3), (192_000, 9)],
        1e-06,
    );
}
