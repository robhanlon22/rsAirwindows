//! GrindAmp · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, convolution::cabinets, filters::sections::AmpUltrasonic, guitar::amp, noise,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 4, 0b0011>, metadata::METADATA);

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

impl State {
    fn amplify(&mut self, dry: [f64; 2], random: [f64; 2], settings: &Settings) -> [f64; 2] {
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
        for (filter, stages) in [0..1, 1..2, 2..4, 4..6, 6..7].into_iter().enumerate() {
            if filter > 0 {
                frame = self.ultrasonic.stage(filter + 1, frame);
            }
            for stage in stages {
                for ch in 0..2 {
                    frame[ch] =
                        self.channels[ch].driven[stage].drive(frame[ch], &mut bass[ch], settings);
                }
            }
        }
        std::array::from_fn(|ch| self.channels[ch].power(frame[ch], bass[ch], random[ch], settings))
    }
}

#[derive(Debug, Default)]
struct State {
    clock: airwindows_dsp::resample::WetClock,
    channels: [Channel; 2],
    ultrasonic: AmpUltrasonic,
    cabinets: amp::Cabinets<{ cabinets::HP_STACK.len() }>,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        host_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let rate = airwindows_dsp::resample::WetClock::BASE;
        let [gain, tone, output, wet] = params.map(f64::from);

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
        // This cabinet uses a slightly different smoothing depth on each side.

        let mix = amp::Mix {
            response: cabinets::HP_STACK,
            variation: [0.044, 0.04],
            output,
            wet,
        };
        self.ultrasonic
            .tune(((18000.0 + tone * 1000.0) / rate).clamp(0.001, 0.49));
        self.cabinets.configure(host_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let random = amp::fractions(&self.noise);
            if let Some(sample) = self.clock.input(dry, host_rate) {
                let wet = self.amplify(sample, random, &settings);
                self.clock.push(wet);
            }
            let driven = self.clock.smooth();
            let frame = self.cabinets.process(dry, driven, random, &mix);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
