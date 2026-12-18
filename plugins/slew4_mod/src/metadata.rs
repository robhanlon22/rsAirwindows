use airwindows_dsp::{Metadata, Parameter, oversampling::slew_latency};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Slew4Mod", &[Parameter::percent("Slew Reduction", 0.5)])
        .variant_of("Slew4")
        .with_rate_dependent_latency(latency, 91);

pub(super) const LOOKAHEAD: usize = 2;
// At 192 kHz the 10 kHz transition needs a 107-tap linear-phase filter.
pub(super) const MAX_RADIUS: usize = 53;

pub(super) struct Bandwidth {
    pub(super) stages: usize,
    pub(super) radius: usize,
}

impl Bandwidth {
    pub(super) fn design(rate: f64) -> (Self, f64) {
        let pass = 18_000.0_f64.min(rate * 0.397);
        let stop = 28_000.0_f64.min(rate * 0.494);
        let band = Self {
            stages: if rate < 88_200.0 { 2 } else { 1 },
            radius: (2.75 * rate / (stop - pass)).ceil().min(MAX_RADIUS as f64) as usize,
        };
        (band, (pass + stop) / (2.0 * rate))
    }

    pub(super) fn delay(&self) -> usize {
        LOOKAHEAD + slew_latency(self.stages) + self.radius
    }
}

fn latency(rate: f64) -> u32 {
    let (band, _) = Bandwidth::design(rate);
    band.delay() as u32
}
