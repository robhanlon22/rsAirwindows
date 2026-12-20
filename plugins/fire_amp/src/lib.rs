//! FireAmp · Airwindows (MIT)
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
fn opening_gain_does_not_recall_the_quiet_channel() {
    airwindows_validation::checks::amps::assert_filter_release::<State>(
        [0.003, 0.75, 1., 1.],
        [1., 0.75, 1., 1.],
    );
}

struct Settings {
    drives: [(f64, f64); 12],
    eq: f64,
    tone_eq: f64,
    tone: f64,
    rate: f64,
    speaker_eq: f64,
    bleed: f64,
    taps: [amp::Reflection; 3],
    gain: f64,
    output: f64,
}

#[derive(Debug, Default)]
struct Channel {
    silence: SilentFrames,
    valves: [amp::Valve; 12],
    tone: f64,
    speaker: amp::Speaker,
    previous: f64,
}

impl Channel {
    fn power(&mut self, x: f64, random: f64, settings: &Settings) -> f64 {
        let filtered = amp::lowpass(&mut self.tone, x, settings.tone_eq);
        let mut out = self.speaker.bleed(
            filtered,
            settings.speaker_eq,
            settings.bleed,
            &settings.taps,
        );

        out = amp::saturate(out, settings.output);
        out += self.speaker.bass(out, settings.speaker_eq) * settings.gain * settings.output;
        amp::randomize(&mut self.previous, out, random * 0.053, settings.output)
    }
}

impl amp::Model for Drive {
    type Settings = Settings;
    const RESPONSE: &'static [airwindows_dsp::convolution::Tap] = cabinets::VINTAGE;
    const VARIATION: [f64; 2] = [0.057; 2];

    fn tune(&mut self, rate: f64, params: &[f32; 4]) -> Self::Settings {
        let [gain, tone, output, _] = params.map(f64::from);

        let trim = gain / 16.0;
        let bleed = output / 16.0;
        let settings = Settings {
            drives: amp::drives(gain, 0.98, trim),
            eq: trim / rate * 22050.0,
            tone_eq: 0.0,
            tone,
            rate,
            speaker_eq: bleed / rate * 22050.0,
            bleed,
            taps: amp::geometry(rate),
            gain,
            output,
        };

        self.ultrasonic.tune(amp::cutoff(tone, rate));

        settings
    }

    fn amplify(&mut self, dry: [f64; 2], random: [f64; 2], settings: &mut Settings) -> [f64; 2] {
        settings.tone_eq = self.tone.lowpass(settings.tone, settings.rate);
        for (channel, input) in self.channels.iter_mut().zip(dry) {
            if let Some(decay) = amp::Decay::after_quiet(
                &mut channel.silence,
                input,
                settings.eq.min(settings.speaker_eq).min(settings.tone_eq),
            ) {
                decay.valves(&mut channel.valves, settings.eq);
                channel.tone *= decay.feedback(settings.tone_eq);
                channel.speaker.release(decay, settings.speaker_eq);
            }
        }
        let mut frame = self.ultrasonic.stage(0, dry).map(|x| x.clamp(-1.0, 1.0));
        for pair in 0..6 {
            if pair > 0 {
                frame = self.ultrasonic.stage(pair, frame);
            }
            for (x, channel) in frame.iter_mut().zip(&mut self.channels) {
                for stage in [pair * 2, pair * 2 + 1] {
                    *x = channel.valves[stage].process(
                        *x,
                        settings.drives[stage],
                        settings.eq,
                        triode,
                    );
                }
            }
        }

        std::array::from_fn(|ch| self.channels[ch].power(frame[ch], random[ch], settings))
    }
}
// Keep the cubic stage inside its zero crossings even at full drive.
fn triode(input: f64) -> f64 {
    let x = input.clamp(-1.0 / 0.654, 1.0 / 0.654);
    x - x * (x.abs() * 0.654) * (x.abs() * 0.654)
}

type State = amp::Chain<Drive, { cabinets::VINTAGE.len() }>;
#[derive(Debug, Default)]
struct Drive {
    channels: [Channel; 2],
    ultrasonic: AmpUltrasonic,
    tone: amp::Tone,
}
