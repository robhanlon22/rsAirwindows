//! MidAmp · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, convolution::cabinets, filters::sections::AmpUltrasonic, guitar::amp, noise,
    stages::SilentFrames,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 4, 0b0011>, metadata::METADATA);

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
    drive: f64,
    eq: f64,
    bleed: f64,
    speaker_eq: f64,
    taps: [amp::Reflection; 2],
    output: f64,
}

#[derive(Debug, Default)]
struct Channel {
    silence: SilentFrames,
    input: f64,
    input_low: f64,
    driven_low: f64,
    middle_low: f64,
    middle_tone: f64,
    power_tone: f64,
    speaker: amp::Speaker,
    previous: f64,
}

impl Channel {
    fn preamp(&mut self, mut x: f64, bias: &mut amp::Bias, eq: f64) -> f64 {
        bias.offset = amp::offset(x, eq);
        let amount = bias.offset * eq;
        x -= amp::lowpass(&mut self.input_low, x, amount) * 0.8;
        x = amp::single(x, bias.skew);
        x -= amp::lowpass(&mut self.driven_low, x, amount) * 0.6;
        bias.skew /= amp::LIMIT;
        x
    }

    fn middle(&mut self, x: f64, bias: &mut amp::Bias, eq: f64) -> f64 {
        bias.offset = (1.0 + bias.offset) / 2.0;
        let mut driven = amp::double(x, bias.skew);
        driven -= amp::lowpass(&mut self.middle_low, driven, eq) * 0.4;
        bias.skew /= amp::LIMIT;
        amp::lowpass(&mut self.middle_tone, driven, bias.offset * eq)
    }

    fn speaker(&mut self, x: f64, offset: f64, random: f64, settings: &Settings) -> f64 {
        let eq = offset * settings.speaker_eq;
        let mut out = self.speaker.bleed(x, eq, settings.bleed, &settings.taps);
        out += self.speaker.bass(out, eq);
        amp::randomize(
            &mut self.previous,
            (out * settings.output).sin(),
            random * 0.047,
            settings.output,
        )
    }
}

impl State {
    fn amplify(&mut self, dry: [f64; 2], random: [f64; 2], settings: &Settings) -> [f64; 2] {
        let mut bias = [amp::Bias::default(); 2];
        for (channel, input) in self.channels.iter_mut().zip(dry) {
            if let Some(decay) = amp::Decay::after_quiet(
                &mut channel.silence,
                input,
                settings.eq.min(settings.speaker_eq),
            ) {
                let keep = decay.feedback(settings.eq);
                channel.input_low *= keep;
                channel.driven_low *= keep;
                channel.middle_low *= keep;
                channel.middle_tone *= keep;
                channel.power_tone *= keep;
                channel.speaker.release(decay, settings.speaker_eq);
            }
        }
        let mut frame = self.ultrasonic.stage(0, amp::preamp_input(dry));
        for ch in 0..2 {
            bias[ch].skew = amp::skew(&mut self.channels[ch].input, frame[ch]);
        }
        frame = self.ultrasonic.stage(1, frame);
        for ch in 0..2 {
            frame[ch] =
                self.channels[ch].preamp(frame[ch] * settings.drive, &mut bias[ch], settings.eq);
        }
        frame = self.ultrasonic.stage(2, frame);
        for ch in 0..2 {
            frame[ch] =
                self.channels[ch].middle(frame[ch] * settings.drive, &mut bias[ch], settings.eq);
        }
        frame = self.ultrasonic.stage(3, frame);
        for ch in 0..2 {
            let out = amp::power(frame[ch] * settings.drive, bias[ch].skew);
            frame[ch] = amp::lowpass(&mut self.channels[ch].power_tone, out, settings.eq);
        }
        frame = self.ultrasonic.stage(4, frame);
        for ch in 0..2 {
            frame[ch] = self.channels[ch].speaker(frame[ch], bias[ch].offset, random[ch], settings);
        }
        self.ultrasonic.stage(5, frame)
    }
}

#[derive(Debug, Default)]
struct State {
    clock: airwindows_dsp::resample::WetClock,
    channels: [Channel; 2],
    ultrasonic: AmpUltrasonic,
    cabinets: amp::Cabinets<{ cabinets::LARGE_COMBO.len() }>,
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

        let level = gain * 3.0;
        let bleed = output / 6.0;
        let side = ((0.0006092985 * rate) as usize).min(126);
        let settings = Settings {
            drive: (level + level * tone) / 2.0,
            eq: tone / rate * 22050.0,
            bleed,
            speaker_eq: bleed / rate * 44100.0,
            taps: [side + 1, side].map(amp::Reflection::new),
            output,
        };

        let mix = amp::Mix {
            response: cabinets::LARGE_COMBO,
            variation: [0.05; 2],
            output,
            wet,
        };
        self.ultrasonic.tune(amp::cutoff(tone, rate));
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
