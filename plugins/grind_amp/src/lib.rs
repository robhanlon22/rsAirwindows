//! GrindAmp · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{convolution::cabinets, filters::sections::AmpUltrasonic, guitar::amp};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<amp::Amplifier<State>, 4>,
    metadata::METADATA
);

#[test]
fn preamp_releases_a_single_overload() {
    airwindows_validation::checks::amps::assert_preamp_decay::<State, _>([0.5, 0.5, 0.8, 1.]);
}

struct Settings {
    drive: f64,
    tone_eq: f64,
    eq: f64,
    bass_eq: f64,
    bass_drive: f64,
    output: f64,
}

#[derive(Debug, Default)]
struct History([f64; 3]);

impl History {
    fn blend(&mut self, input: f64, weight: f64) -> f64 {
        let [first, second, third] = self.0;
        self.0 = [input, first, second];
        first + second * ((weight + 1.0) / 2.0) + third * weight + input
    }
}

#[derive(Debug, Default)]
struct Stage {
    low: f64,
    history: History,
}

impl Stage {
    fn preamp(&mut self, input: f64, cut: f64, settings: &Settings) -> f64 {
        let mut x = input * settings.drive;
        x -= amp::lowpass(&mut self.low, x, settings.eq) * cut;
        x = x.clamp(-1.0, 1.0);
        self.history.blend(x, x.abs())
    }

    fn drive(&mut self, input: f64, bass: &mut f64, settings: &Settings) -> f64 {
        let low = amp::lowpass(&mut self.low, *bass, settings.bass_eq);
        *bass = amp::saturate(low * settings.bass_drive, 1.0);
        self.history.blend(input.clamp(-1.0, 1.0), bass.abs())
    }
}

#[derive(Debug, Default)]
struct Channel {
    preamp: [Stage; 2],
    driven: [Stage; 7],
    finish: [History; 2],
    previous: f64,
}

impl Channel {
    fn power(&mut self, mut x: f64, bass: f64, random: f64, settings: &Settings) -> f64 {
        for history in &mut self.finish {
            x = history.blend(x, x.abs());
        }
        let bass = bass / 2.0;
        let clipped = amp::saturate(x * settings.tone_eq + bass, settings.output);
        let out = (clipped + bass) / (1.0 + settings.tone_eq);
        amp::randomize(&mut self.previous, out, random * 0.061, settings.output)
    }
}

impl amp::Model for Drive {
    type Settings = Settings;
    const RESPONSE: &'static [airwindows_dsp::convolution::Tap] = cabinets::HP_STACK;
    // GrindAmp uses a different smoothing depth on each side.
    const VARIATION: [f64; 2] = [0.044, 0.04];

    fn tune(&mut self, rate: f64, params: &[f32; 4]) -> Self::Settings {
        let [gain, tone, output, _] = params.map(f64::from);

        let tone_eq = (1.1 - tone) / 1.2;
        let trim = (1.1 - tone) / 50.0 + 0.165;
        let settings = Settings {
            drive: gain.powf(2.0),
            tone_eq,
            eq: (trim - tone_eq / 6.1) / rate * 22050.0,
            bass_eq: (trim + tone_eq / 2.1) / rate * 22050.0,
            bass_drive: amp::LIMIT * (2.5 - tone_eq),
            output,
        };

        self.ultrasonic
            .tune(((18000.0 + tone * 1000.0) / rate).clamp(0.001, 0.49));

        settings
    }

    fn amplify(&mut self, dry: [f64; 2], random: [f64; 2], settings: &mut Settings) -> [f64; 2] {
        let mut frame = self.ultrasonic.stage(0, amp::preamp_input(dry));
        for (x, channel) in frame.iter_mut().zip(&mut self.channels) {
            *x = channel.preamp[0].preamp(*x, 0.92, settings);
        }
        // The bass side chain starts before the second preamp stage.
        let mut bass = frame;
        frame = self.ultrasonic.stage(1, frame);
        for (x, channel) in frame.iter_mut().zip(&mut self.channels) {
            *x = channel.preamp[1].preamp(*x, 0.79, settings);
        }
        // Keep the seven drive stages in their original groups.
        // Each low-pass updates the same two-channel side chain.
        let mut drive = |frame: [f64; 2], stage: usize| {
            std::array::from_fn(|ch| {
                self.channels[ch].driven[stage].drive(frame[ch], &mut bass[ch], settings)
            })
        };
        frame = drive(frame, 0);
        frame = drive(self.ultrasonic.stage(2, frame), 1);
        frame = drive(self.ultrasonic.stage(3, frame), 2);
        frame = drive(frame, 3);
        frame = drive(self.ultrasonic.stage(4, frame), 4);
        frame = drive(frame, 5);
        frame = drive(self.ultrasonic.stage(5, frame), 6);
        std::array::from_fn(|ch| self.channels[ch].power(frame[ch], bass[ch], random[ch], settings))
    }
}

type State = amp::Chain<Drive, { cabinets::HP_STACK.len() }>;
#[derive(Debug, Default)]
struct Drive {
    channels: [Channel; 2],
    ultrasonic: AmpUltrasonic,
}
