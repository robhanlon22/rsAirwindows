//! Coils2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    biquad::TransposedState,
    filters::{Bandpass, Coefficients, Feedback, Lowpass},
    math, noise,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Wet<State, 3, 2, 44100>, 3>,
    metadata::METADATA
);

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
    previous: Option<(f64, Coefficients, f64)>,
    noise: noise::Stereo,
}

impl State {
    fn retune(&mut self, rate: f64, settings: &Settings) {
        let gain = settings.core.feedforward[0];
        let Some((old_rate, core, scale)) =
            self.previous.replace((rate, settings.core, settings.scale))
        else {
            return;
        };
        let old_gain = core.feedforward[0];
        if rate == old_rate && gain == old_gain && settings.scale == scale {
            return;
        }
        // The difference path stores samples divided by the scale.
        let drive = scale / settings.scale;
        if old_rate != rate {
            // Cheapness moves the difference filter at a fixed sample
            // rate too. Transferring it on rate edits alone mixes two
            // incompatible histories. Restart only this near-Nyquist
            // stage and keep the 600 Hz band and magnetic memory.
            for channel in &mut self.channels {
                Feedback::transfer(
                    core.feedback,
                    settings.core.feedback,
                    std::slice::from_mut(&mut channel.core),
                );
                channel.lowpass = TransposedState::default();
                channel.rescale(1., drive);
            }
            return;
        }
        // With a fixed center frequency both band-pass delays have
        // the same dependence on Q as the first tap. Carry the cut
        // into the tail without boosting it when the band widens.
        let band = (gain / old_gain).min(1.0);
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
        self.retune(rate, &settings);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = std::array::from_fn(|ch| self.channels[ch].process(dry[ch], &settings));
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}

#[test]
fn the_difference_filter_decays_behind_the_saturator() {
    // The saturator hid the growing residual for hundreds of frames.
    // Changing Cheapness between rate edits is a distinct failure.
    for precision in [Precision::Single, Precision::Double] {
        for steps in [
            [(44_100., 0.), (192_000., 0.), (44_100., 0.), (192_000., 0.)],
            [(44_100., 1.), (44_100., 0.), (48_000., 1.), (48_000., 0.)],
        ] {
            let mut state = State::default();
            for i in 0..8192 {
                let (rate, cheapness) = steps[i % 4];
                let mut l = [if i == 0 { 0.125 } else { 1e-20 }];
                let mut r = [-l[0]];
                state.render(precision, rate, &[0., cheapness, 1.], &mut l, &mut r);
                for ch in &state.channels {
                    assert!(ch.lowpass.z1.abs() < 0.1 && ch.lowpass.z2.abs() < 0.1);
                }
                if i == 0 {
                    let expected = if cheapness == 0. {
                        0.12421006
                    } else {
                        0.007463727
                    };
                    assert!((l[0] - expected).abs() < 1e-6 && (r[0] + expected).abs() < 1e-6);
                }
                if i >= 4096 {
                    assert!(l[0].abs() < 1e-6 && r[0].abs() < 1e-6);
                }
            }
        }
    }
}
