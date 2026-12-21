//! LeadAmp · Airwindows (MIT)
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
    airwindows_validation::checks::amps::assert_preamp_decay::<State, _>([1.; 4]);
}

#[test]
fn opening_gain_does_not_recall_the_quiet_channel() {
    airwindows_validation::checks::amps::assert_filter_release::<State>(
        [0.002, 0.75, 1., 1.],
        [1., 0.75, 1., 1.],
    );
}

struct Settings {
    drives: [(f64, f64); 11],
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
    valves: [amp::Valve; 11],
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

        out += self.speaker.bass(out, settings.speaker_eq) * settings.gain;
        out = amp::saturate(out, settings.output);
        amp::randomize(&mut self.previous, out, random * 0.084, settings.output)
    }
}

impl amp::Model for Drive {
    type Settings = Settings;
    const RESPONSE: &'static [airwindows_dsp::convolution::Tap] = cabinets::BOUTIQUE;
    const VARIATION: [f64; 2] = [0.079; 2];

    fn tune(&mut self, rate: f64, params: &[f32; 4]) -> Self::Settings {
        let [gain, tone, output, _] = params.map(f64::from);

        let trim = gain / 10.0;
        let bleed = output / 16.0;
        let settings = Settings {
            drives: amp::drives(gain, 0.99, trim),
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
        let mut frame = self.ultrasonic.stage(0, amp::preamp_input(dry));
        for (x, channel) in frame.iter_mut().zip(&mut self.channels) {
            *x = channel.valves[0].process(*x, settings.drives[0], settings.eq, |v| {
                amp::saturate(v, 1.0)
            });
        }
        // A single stage follows the second filter. The final filter feeds three.
        let mut valve = |frame: [f64; 2], stage: usize| {
            std::array::from_fn(|ch| {
                self.channels[ch].valves[stage].process(
                    frame[ch],
                    settings.drives[stage],
                    settings.eq,
                    |v| v.clamp(-amp::LIMIT, amp::LIMIT).sin(),
                )
            })
        };
        frame = valve(self.ultrasonic.stage(1, frame), 1);
        for section in 2..=5 {
            frame = valve(self.ultrasonic.stage(section, frame), 2 * section - 2);
            frame = valve(frame, 2 * section - 1);
        }
        frame = valve(frame, 10);

        std::array::from_fn(|ch| self.channels[ch].power(frame[ch], random[ch], settings))
    }
}

type State = amp::Chain<Drive, { cabinets::BOUTIQUE.len() }>;
#[derive(Debug, Default)]
struct Drive {
    channels: [Channel; 2],
    ultrasonic: AmpUltrasonic,
    tone: amp::Tone,
}
