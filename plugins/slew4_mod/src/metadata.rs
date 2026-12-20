use airwindows_dsp::{Metadata, Parameter, oversampling::slew_latency};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Slew4Mod", &[Parameter::percent("Slew Reduction", 0.5)])
        .variant_of("Slew4")
        .with_rate_dependent_latency(latency, 91);

// At 192 kHz a 4.278 kHz transition needs a 249-tap linear-phase FIR.
pub(super) const MAX_RADIUS: usize = 124;

pub(super) struct Bandwidth {
    lookahead: usize,
    pub(super) stages: usize,
    pub(super) radius: usize,
}

impl Bandwidth {
    pub(super) fn design(rate: f64) -> (Self, f64) {
        let pass = 44100. * 0.397;
        let stop = 44100. * 0.494;
        let band = Self {
            lookahead: airwindows_dsp::slew::lookahead(rate) as usize,
            stages: if rate < 88_200.0 { 2 } else { 1 },
            radius: (2.75 * rate / (stop - pass)).ceil().min(MAX_RADIUS as f64) as usize,
        };
        (band, (pass + stop) / (2.0 * rate))
    }

    pub(super) fn delay(&self) -> usize {
        self.lookahead + slew_latency(self.stages) + self.radius
    }
}

fn latency(rate: f64) -> u32 {
    let (band, _) = Bandwidth::design(rate);
    band.delay() as u32
}
