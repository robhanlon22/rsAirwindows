//! BigAmp · Airwindows (MIT)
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

#[derive(Debug, Default)]
struct Channel {
    silence: SilentFrames,
    bass: amp::Bass,
    previous: f64,
}

impl amp::Model for Drive {
    type Settings = amp::BassSettings;
    const RESPONSE: &'static [airwindows_dsp::convolution::Tap] = cabinets::BASS_AMP;
    const VARIATION: [f64; 2] = [0.05; 2];

    fn tune(&mut self, rate: f64, params: &[f32; 4]) -> Self::Settings {
        let [gain, tone, output, _] = params.map(f64::from);

        let bleed = output / 16.0;
        let settings = amp::BassSettings {
            drive: gain * 3.0,
            trim: tone,
            eq: tone / rate * 22050.0,
            bleed,
            speaker_eq: bleed / rate * 22050.0,
            fill: gain,
            taps: amp::geometry(rate),
            output,
        };

        self.ultrasonic.tune(amp::cutoff(tone, rate));

        settings
    }

    fn amplify(
        &mut self,
        dry: [f64; 2],
        random: [f64; 2],
        settings: &mut amp::BassSettings,
    ) -> [f64; 2] {
        let mut bias = [amp::Bias::default(); 2];
        for (channel, input) in self.channels.iter_mut().zip(dry) {
            if let Some(decay) = amp::Decay::after_quiet(
                &mut channel.silence,
                input,
                settings.eq.min(settings.speaker_eq),
            ) {
                channel.bass.release(decay, settings);
            }
        }
        let mut frame = self.ultrasonic.stage(0, amp::preamp_input(dry));
        for ch in 0..2 {
            frame[ch] = self.channels[ch]
                .bass
                .input(frame[ch], &mut bias[ch], settings.trim);
            // Skew is taken before drive. Its rectifier otherwise switches
            // polarity at silent drive with a finite offset.
            bias[ch].skew *= airwindows_dsp::ramp::engagement(settings.fill);
        }
        frame = self.ultrasonic.stage(1, frame);
        for ch in 0..2 {
            frame[ch] = self.channels[ch]
                .bass
                .preamp(frame[ch], &mut bias[ch], settings);
        }
        for (stage, cut) in [settings.trim / 2.0, settings.trim / 4.0]
            .into_iter()
            .enumerate()
        {
            frame = self.ultrasonic.stage(stage + 2, frame);
            for ch in 0..2 {
                // BigAmp retains full skew on the right through the first
                // middle stage in both upstream precision paths.
                if stage != 0 || ch == 0 {
                    bias[ch].skew /= 2.0;
                }
                frame[ch] =
                    self.channels[ch]
                        .bass
                        .middle(stage, frame[ch], &mut bias[ch], settings, cut);
            }
        }
        frame = self.ultrasonic.stage(4, frame);
        for ch in 0..2 {
            let channel = &mut self.channels[ch];
            let driven = channel.bass.power(frame[ch], &mut bias[ch], settings);
            frame[ch] = amp::randomize(
                &mut channel.previous,
                driven,
                random[ch] * 0.04,
                settings.output,
            );
        }
        self.ultrasonic.stage(5, frame)
    }
}

type State = amp::Chain<Drive, { cabinets::BASS_AMP.len() }>;
#[derive(Debug, Default)]
struct Drive {
    channels: [Channel; 2],
    ultrasonic: AmpUltrasonic,
}

#[cfg(test)]
mod tests {
    use super::*;
    use amp::Model;

    #[test]
    fn equal_inputs_keep_the_right_channels_stronger_skew() {
        let mut amp = Drive::default();
        // Remove random cabinet and output blending from the comparison.
        let mut settings = amp::BassSettings {
            drive: 2.1,
            trim: 0.8,
            eq: 0.4,
            bleed: 0.05,
            speaker_eq: 0.025,
            fill: 0.7,
            taps: amp::geometry(44100.0),
            output: 0.8,
        };
        amp.ultrasonic.tune(amp::cutoff(0.8, 44100.0));
        let [l, r] = amp.amplify([0.7; 2], [0.0; 2], &mut settings);
        assert_ne!(l, r);
    }
}
