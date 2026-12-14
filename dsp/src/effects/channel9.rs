//! Channel9 · Airwindows (MIT)
use crate::console::channel;
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["Neve", "API", "SSL", "Teac", "Mackie"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Channel9",
    "rscha9",
    &[
        Parameter::new("Console Type", 0.0).menu(MODES),
        Parameter::new("Drive", 0.0)
            .curve(|x| (x * 200.0).trunc())
            .unit("%"),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    bank: usize,
    bass: [[f64; 2]; 2],
    slew: [channel::Slew; 2],
    pre: crate::console::Lowpass,
    post: crate::console::Lowpass,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[desk, drive, output] = params;
        let trim = f64::from(output);
        let scale = crate::math::scale(rate);
        let model = channel::Model::new(MODES.index(desk), scale);
        let drive = channel::Drive::new(drive);
        let cutoff = model.cutoff / rate;
        let filter = cutoff < 0.49999;
        if filter {
            self.pre.tune(cutoff, 1.618033988749895);
            self.post.tune(cutoff, 0.6180339887498949);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let input = if filter {
                self.pre.filter_flushed(input)
            } else {
                input
            };
            let bank = self.bank;
            self.bank ^= 1;
            let output = std::array::from_fn(|i| {
                let bass = &mut self.bass[bank][i];
                if bass.abs() < 1.18e-37 {
                    *bass = 0.0;
                }
                let low = drive.track_bass(input[i], bass, model.bass);
                let dry = input[i] - low;
                let driven = drive.saturate(dry);
                let limited = self.slew[i].limit(driven, model.slew);
                limited * trim
            });
            let output = if filter {
                self.post.filter_flushed(output)
            } else {
                output
            };
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
