//! PurestDrive · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Precision, console::Drive, noise, ramp};

airwindows_dsp::plugin!(
    stereo,
    ramp::Continuous<ramp::Batched<State>, 1>,
    metadata::METADATA
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    drive: [Drive; 2],
}

impl ramp::Segments<1> for State {
    fn process<'a>(
        &mut self,
        precision: Precision,
        rate: f64,
        segments: impl ExactSizeIterator<Item = ramp::Segment<'a, 1>>,
    ) {
        let tap = airwindows_dsp::delay::FractionalTap::new(airwindows_dsp::math::scale(rate));
        for (params, left, right) in segments {
            let intensity = f64::from(params[0]);
            for (l, r) in left.iter_mut().zip(right) {
                let input = self.noise.input(*l, *r);
                let output =
                    std::array::from_fn(|i| self.drive[i].blend_at(input[i], intensity, tap));
                [*l, *r] = self.noise.output(output, precision);
            }
        }
    }
}
