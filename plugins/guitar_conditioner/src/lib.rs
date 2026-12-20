//! GuitarConditioner · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::channel, delay::FractionalTap, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::oversampling::Midpoints<State,0>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    treble: [Band; 2],
    bass: [Band; 2],
}

#[derive(Default)]
struct Band {
    history: channel::Bass,
    limit: airwindows_dsp::slew::Follower,
}

impl Band {
    fn process(
        &mut self,
        x: f64,
        tap: FractionalTap,
        offset: f64,
        amount: f64,
        threshold: f64,
    ) -> f64 {
        let high = self.history.process_at(tap, |state| {
            channel::highpass(x, state, offset.clamp(0., 1.) * amount)
        });
        self.limit.advance(high, threshold)
    }
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let tap = FractionalTap::new(2. * scale - 1.);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| {
                let high = input[i] + input[i];
                let treble_offset = 1.0 - 0.3333333333 + (1.0 - high.abs()) * -0.3333333333;
                let bass_offset = 1.0 - 0.6666666666 + input[i].abs() * 0.6666666666;
                let treble =
                    self.treble[i].process(high, tap, treble_offset, 0.287496 * 2., 0.0081 / scale);
                let bass =
                    self.bass[i].process(input[i], tap, bass_offset, 0.085184 * 2., 0.0256 / scale);
                treble + bass
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
