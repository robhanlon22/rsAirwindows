//! Coils2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    biquad::TransposedState,
    filters::{Bandpass, Coefficients, Lowpass},
    math, noise,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct Channel {
    core: TransposedState,
    lowpass: TransposedState,
    hysteresis: f64,
}

struct Settings {
    core: Coefficients,
    lowpass: Coefficients,
    amount: f64,
    scale: f64,
}

impl Channel {
    fn rescale(&mut self, band: f64, drive: f64) {
        self.core.z1 *= band;
        self.core.z2 *= band;
        self.lowpass.z1 *= drive;
        self.lowpass.z2 *= drive;
        self.hysteresis = (self.hysteresis * drive).clamp(-1.571, 1.571);
    }

    fn saturate(&mut self, mut difference: f64, amount: f64) -> f64 {
        self.hysteresis = self.hysteresis * (1.0 - amount) + difference * amount;
        if self.hysteresis.abs() < 1.18e-37 {
            self.hysteresis = 0.0;
        } else {
            difference -= self.hysteresis;
        }
        self.hysteresis = self.hysteresis.clamp(-1.571, 1.571);
        difference.clamp(-1.571, 1.571).sin() - self.hysteresis.sin()
    }

    fn process(&mut self, x: f64, settings: &Settings) -> f64 {
        let core = self.core.bandpass(x, settings.core);
        let difference = self
            .lowpass
            .filter((x - core) / settings.scale, settings.lowpass);
        core + self.saturate(difference, settings.amount) * settings.scale
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    previous: Option<(f64, f64)>,
    noise: noise::Stereo,
}

impl State {
    fn retune(&mut self, settings: &Settings) {
        let gain = settings.core.feedforward[0];
        let scale = settings.scale;
        let Some((old_gain, old_scale)) = self.previous.replace((gain, scale)) else {
            return;
        };
        if old_gain == gain && old_scale == scale {
            return;
        }

        // With a fixed center frequency both band-pass delays have
        // the same dependence on Q as the first tap. Carry the cut
        // into the tail without boosting it when the band widens.
        let band = (gain / old_gain).min(1.0);
        // The difference path stores samples divided by the scale.
        let drive = old_scale / scale;
        for channel in &mut self.channels {
            channel.rescale(band, drive);
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [saturation, cheapness, wet] = params.map(f64::from);
        let resonance = 0.01 + cheapness.powf(2.0) * 0.5;
        let core = 600.0 / rate;
        let lowpass = (21890.0 - resonance * 890.0) / rate;
        // Both filters stay below Nyquist at every supported host rate.
        let settings = Settings {
            core: Coefficients::tune::<Bandpass>(core, resonance),
            lowpass: Coefficients::tune::<Lowpass>(lowpass, 0.89),
            amount: resonance / math::scale(rate),
            scale: (1.0 - saturation).powf(2.0).max(0.0001),
        };
        self.retune(&settings);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = std::array::from_fn(|ch| self.channels[ch].process(dry[ch], &settings));
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
