//! LeadAmp · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, convolution::cabinets, filters::sections::AmpUltrasonic, guitar::amp, noise,
    stages::SilentFrames,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 4, 0b0011>, metadata::METADATA);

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

impl State {
    fn amplify(&mut self, dry: [f64; 2], random: [f64; 2], settings: &Settings) -> [f64; 2] {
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
        for (filter, stages) in [1..2, 2..4, 4..6, 6..8, 8..11].into_iter().enumerate() {
            frame = self.ultrasonic.stage(filter + 1, frame);
            for stage in stages {
                for (x, channel) in frame.iter_mut().zip(&mut self.channels) {
                    *x = channel.valves[stage].process(
                        *x,
                        settings.drives[stage],
                        settings.eq,
                        |v| v.clamp(-amp::LIMIT, amp::LIMIT).sin(),
                    );
                }
            }
        }

        std::array::from_fn(|ch| self.channels[ch].power(frame[ch], random[ch], settings))
    }
}

#[derive(Debug, Default)]
struct State {
    clock: airwindows_dsp::resample::WetClock,
    channels: [Channel; 2],
    ultrasonic: AmpUltrasonic,
    tone: amp::Tone,
    cabinets: amp::Cabinets<{ cabinets::BOUTIQUE.len() }>,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        for channel in &mut self.channels {
            channel.silence = SilentFrames::default();
            channel.valves = Default::default();
            channel.tone = 0.;
            channel.speaker = Default::default();
            channel.previous = 0.;
        }
        self.ultrasonic = Default::default();
        self.tone = Default::default();
        self.clock = Default::default();
        self.cabinets = Default::default();
        self.noise = Default::default();
    }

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

        let trim = gain / 10.0;
        let bleed = output / 16.0;
        let mut settings = Settings {
            drives: amp::drives(gain, 0.99, trim),
            eq: trim / rate * 22050.0,
            tone_eq: 0.0,
            speaker_eq: bleed / rate * 22050.0,
            bleed,
            taps: amp::geometry(rate),
            gain,
            output,
        };

        let mix = amp::Mix {
            response: cabinets::BOUTIQUE,
            variation: [0.079; 2],
            output,
            wet,
        };
        self.ultrasonic.tune(amp::cutoff(tone, rate));
        self.cabinets.configure(host_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let random = amp::fractions(&self.noise);
            if let Some(sample) = self.clock.input(dry, host_rate) {
                settings.tone_eq = self.tone.lowpass(tone, rate);
                let wet = self.amplify(sample, random, &settings);
                self.clock.push(wet);
            }
            let driven = self.clock.smooth();
            let frame = self.cabinets.process(dry, driven, random, &mix);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
