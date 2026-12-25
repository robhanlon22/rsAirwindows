//! PurestDrive · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Precision, console::Drive, delay::FractionalTap, direct::CleanKernel, math, noise, ramp,
};

airwindows_dsp::plugin!(
    stereo,
    ramp::Continuous<ramp::Batched<State>, 1>,
    metadata::METADATA; clean = Clean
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
        let tap = FractionalTap::new(math::scale(rate));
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

struct Clean {
    drive: [Drive; 2],
    tap: FractionalTap,
}

impl CleanKernel<1> for Clean {
    const MIN_RATE: f64 = 8000.;
    const INDEPENDENT: bool = true;

    fn prepare(rate: f64, _: Option<u32>) -> Self {
        // Below 44.1 kHz the calibrated lag lies between the current
        // and preceding shaped samples, both available to FractionalTap.
        Self {
            drive: Default::default(),
            tap: FractionalTap::new(math::scale(rate)),
        }
    }

    fn reset(&mut self) {
        self.drive = Default::default();
    }

    fn frame(&mut self, input: [f64; 2], [intensity]: &[[f32; 2]; 1]) -> [f64; 2] {
        std::array::from_fn(|i| self.drive[i].blend_at(input[i], f64::from(intensity[i]), self.tap))
    }
}
