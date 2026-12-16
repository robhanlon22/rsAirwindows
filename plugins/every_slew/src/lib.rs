//! EverySlew · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise, slew, stages::Depth};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "EverySlew",
    "rsevsl",
    &[
        Parameter::new("Slew", 0.0),
        Parameter::new("Depth", 1.0),
        Parameter::new("Halo", 0.16),
        Parameter::new("Inv/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    depth: Depth<10>,
    stages: [slew::Stage; 10],
    noise: noise::Stereo,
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
        let &[amount, depth, halo, mix] = params;
        let limits = slew::thresholds(amount, rate);
        let skip = ((1.0 - f64::from(depth)) * 9.99) as usize;
        // The first stages to switch off are at the front of this array.
        let len = self.stages.len();
        self.depth.advance(len - skip, left.len(), |i| {
            self.stages[len - 1 - i] = Default::default();
        });
        let curve = slew::Curve::Halo(f64::from(halo));
        let wet = f64::from(mix) * 2.0 - 1.0;
        let dry = (2.0 - f64::from(mix) * 2.0).min(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let mut frame = input;
            for (stage, threshold) in self.stages.iter_mut().zip(limits).skip(skip) {
                frame = stage.predict(frame, threshold, &curve);
            }
            frame = std::array::from_fn(|i| frame[i] * wet + input[i] * dry);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
