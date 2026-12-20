//! SlewOnly · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::{FractionalTap, Interval},
    listening::slew_only,
    noise,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    previous: [Interval; 2],
    noise: noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let tap = FractionalTap::new(airwindows_dsp::math::scale(sample_rate));
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            *l = slew_only(a, self.previous[0].delay(a, tap));
            *r = slew_only(b, self.previous[1].delay(b, tap));
        }
    }
}
