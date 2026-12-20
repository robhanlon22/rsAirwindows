//! BigAmp · Airwindows (MIT)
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

#[derive(Debug, Default)]
struct Channel {
    silence: SilentFrames,
    bass: amp::Bass,
    previous: f64,
}

impl State {
    fn amplify(
        &mut self,
        dry: [f64; 2],
        random: [f64; 2],
        settings: &amp::BassSettings,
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

#[derive(Debug, Default)]
struct State {
    clock: airwindows_dsp::resample::WetClock,
    channels: [Channel; 2],
    ultrasonic: AmpUltrasonic,
    cabinets: amp::Cabinets<{ cabinets::BASS_AMP.len() }>,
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

        let mix = amp::Mix {
            response: cabinets::BASS_AMP,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_inputs_keep_the_right_channels_stronger_skew() {
        let mut amp = State::default();
        // Remove random cabinet and output blending from the comparison.
        let settings = amp::BassSettings {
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
        let [l, r] = amp.amplify([0.7; 2], [0.0; 2], &settings);
        assert_ne!(l, r);
    }
}
