//! LilAmp · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    convolution::cabinets, filters::sections::AmpUltrasonic, guitar::amp, stages::SilentFrames,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<amp::Amplifier<State>, 4>,
    metadata::METADATA
);

#[test]
fn preamp_releases_a_single_overload() {
    airwindows_validation::checks::amps::assert_preamp_decay::<State, _>([0.75, 0.25, 1., 1.]);
}

#[test]
fn opening_tone_does_not_recall_the_quiet_channel() {
    airwindows_validation::checks::amps::assert_filter_release::<State>(
        [0.75, 0.00035, 1., 1.],
        [0.75, 1., 1., 1.],
    );
}

struct Settings {
    combo: amp::ComboSettings,
    output: f64,
}

#[derive(Debug, Default)]
struct Channel {
    silence: SilentFrames,
    combo: amp::Combo,
    previous: f64,
}

impl amp::Model for Drive {
    type Settings = Settings;
    const RESPONSE: &'static [airwindows_dsp::convolution::Tap] = cabinets::SMALL_COMBO;
    const VARIATION: [f64; 2] = [0.085; 2];

    fn tune(&mut self, rate: f64, params: &[f32; 4]) -> Self::Settings {
        let [gain, tone, output, _] = params.map(f64::from);

        let settings = Settings {
            combo: amp::ComboSettings {
                drive: gain * 6.0,
                trim: tone,
                // This model computes the original tone coefficient in single precision.
                eq: f64::from(params[1] / rate as f32 * 22050.0f32),
                skew_level: tone.powf(2.0) * output * airwindows_dsp::ramp::engagement(gain),
            },
            output,
        };

        self.ultrasonic.tune(amp::cutoff(tone, rate));

        settings
    }

    fn amplify(&mut self, dry: [f64; 2], random: [f64; 2], settings: &mut Settings) -> [f64; 2] {
        let mut bias = [amp::Bias::default(); 2];
        for (channel, input) in self.channels.iter_mut().zip(dry) {
            if let Some(decay) =
                amp::Decay::after_quiet(&mut channel.silence, input, settings.combo.eq)
            {
                channel.combo.release(decay, settings.combo.eq);
            }
        }
        let mut frame = self.ultrasonic.stage(0, amp::preamp_input(dry));
        for ch in 0..2 {
            frame[ch] = self.channels[ch]
                .combo
                .input(frame[ch], &mut bias[ch], &settings.combo);
        }
        frame = self.ultrasonic.stage(1, frame);
        for ch in 0..2 {
            frame[ch] = self.channels[ch]
                .combo
                .preamp(frame[ch], &mut bias[ch], &settings.combo);
        }
        frame = self.ultrasonic.stage(2, frame);
        for ch in 0..2 {
            frame[ch] = self.channels[ch]
                .combo
                .power(frame[ch], bias[ch], &settings.combo);
        }
        frame = self
            .ultrasonic
            .stage(3, frame)
            .map(|x| (x * settings.output).sin());
        frame = self.ultrasonic.stage(4, frame);
        for ch in 0..2 {
            frame[ch] = amp::randomize(
                &mut self.channels[ch].previous,
                frame[ch],
                random[ch] * 0.034,
                settings.output,
            );
        }
        self.ultrasonic.stage(5, frame)
    }
}

type State = amp::Chain<Drive, { cabinets::SMALL_COMBO.len() }>;
#[derive(Debug, Default)]
struct Drive {
    channels: [Channel; 2],
    ultrasonic: AmpUltrasonic,
}
