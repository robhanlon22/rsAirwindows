//! Reverb · Airwindows (MIT)
use crate::reverb::modulated::{Settings, Tank};
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Reverb",
    "rsrevb",
    &[Parameter::new("Big", 0.5), Parameter::new("Wet", 0.5)],
);

#[derive(Default)]
struct State(Tank);

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.0.reset()
    }

    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [big, wet] = params.map(f64::from);
        let settings = Settings {
            cutoff: (10000.0 - big * wet * 3000.0) / sample_rate,
            size: big.powf(2.0) * 75.0 + 25.0,
            damping: (1.0 - big) * 0.7,
            speed: 0.1,
            vibrato: 7.0,
            cross: 0.0,
            wet,
        };
        self.0.render(precision, settings, left, right);
    }
}
