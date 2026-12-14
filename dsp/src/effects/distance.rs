//! Distance · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Distance",
    "rsdist",
    &[
        Parameter::new("Distance", 0.0)
            .linear(0.0, 2.0)
            .unit("miles"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct Channel {
    last: f64,
    slope: f64,
    previous: f64,
    older: f64,
}

impl Channel {
    fn process(&mut self, input: f64, slew: f64) -> f64 {
        let slope = input * slew - self.last;
        let change = (slope - self.slope).abs();
        self.slope = slope;
        let damping = (1.0 - change.min(1.5707963267949).sin()).max(0.0);
        self.last += slope * damping;
        let slow = slew / 3.0;
        let fast = change + slew / 2.0;
        let filtered = (self.last / slew + self.older * slow) / (slow + 1.0);
        self.older = self.previous;
        self.previous = (filtered + self.previous * fast) / (fast + 1.0);
        self.previous * (1.0 + slew / 6.0)
    }
}

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [distance, wet] = params.map(f64::from);
        let slew = ((distance * 2.0).powf(3.0) * 12.0 + 0.6) * crate::math::scale(sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|ch| {
                let processed = self.channels[ch].process(dry[ch], slew);
                if wet < 1.0 {
                    dry[ch] * (1.0 - wet) + processed * wet
                } else {
                    processed
                }
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
