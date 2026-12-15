//! PowerSag · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise, sag};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PowerSag",
    "rspsag",
    &[Parameter::new("Depth", 0.0), Parameter::new("Speed", 0.3)],
);

const SPAN: usize = 4000;
#[derive(Default)]
struct State {
    supplies: [sag::Supply<SPAN>; 2],
    cursor: usize,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        for supply in &mut self.supplies {
            supply.reset();
        }
        self.noise = Default::default();
        self.cursor = 0;
    }

    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [depth, speed] = params.map(f64::from);
        let intensity = depth.powf(5.0) * 80.0;
        let delay = (speed.powf(2.0) * 3900.0) as usize + 1;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|ch| {
                self.supplies[ch].apply(dry[ch], self.cursor, delay, intensity)
            });
            self.cursor = self.cursor.checked_sub(1).unwrap_or(SPAN);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
