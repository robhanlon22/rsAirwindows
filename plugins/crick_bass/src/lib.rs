//! CrickBass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, clip, convolution::cabinets, filters::sections::AmpUltrasonic,
    guitar::amp, math, noise, resample::Smoothed,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Debug, Default)]
struct State {
    bass: amp::Bass,
    combo: amp::Combo,
    ultrasonic: AmpUltrasonic,
    bass_cab: amp::Cabinet<{ cabinets::BASS_AMP.len() }>,
    combo_cab: amp::Cabinet<{ cabinets::SMALL_COMBO.len() }>,
    interpolation: Smoothed,
    clip: clip::ClipOnly2,
    noise: noise::Stereo,
}

impl State {
    // A bass amp on the left and a small combo on the right feed a mono limiter.
    fn amplify(
        &mut self,
        input: [f64; 2],
        bass: &amp::BassSettings,
        combo: &amp::ComboSettings,
    ) -> [f64; 2] {
        let mut low = amp::Bias::default();
        let mut high = amp::Bias::default();
        let [l, r] = self.ultrasonic.stage(0, input);
        let l = self.bass.input(l, &mut low, bass.trim);
        let r = self.combo.input(r, &mut high, combo);
        let [l, r] = self.ultrasonic.stage(1, [l, r]);
        let l = self.bass.preamp(l, &mut low, bass);
        let r = self.combo.preamp(r, &mut high, combo);
        let [l, r] = self.ultrasonic.stage(2, [l, r]);
        // Both stages keep the full bass cut here.
        low.skew /= 2.0;
        let l = self.bass.middle(0, l, &mut low, bass, bass.trim);
        let r = self.combo.power(r, high, combo);
        let [l, r] = self.ultrasonic.stage(3, [l, r]);
        low.skew /= 2.0;
        let l = self.bass.middle(1, l, &mut low, bass, bass.trim);
        let [l, r] = self.ultrasonic.stage(4, [l, r.sin()]);
        let l = self.bass.power(l, &mut low, bass);
        self.ultrasonic.stage(5, [l, r])
    }

    fn cabinets(&mut self, [bass, combo]: [f64; 2]) -> f64 {
        if self.interpolation.advance() {
            self.interpolation.push([
                self.bass_cab.color(bass, cabinets::BASS_AMP),
                self.combo_cab.color(combo, cabinets::SMALL_COMBO),
            ]);
        }
        // Only the bass cabinet goes through the extra averaging stages.
        let combo = self.interpolation.unfiltered()[1];
        let bass = self.interpolation.frame()[0];
        self.clip.process(bass * 0.5 + combo * 0.5)
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, tone] = params.map(f64::from);
        let drive = (drive + 0.5).powf(2.0);
        let high = tone * 0.6 + 0.2;
        let low = high * 0.618;
        let bass = amp::BassSettings {
            drive,
            trim: low,
            eq: low / rate * 22050.0,
            bleed: 0.0625,
            speaker_eq: 0.0625 / rate * 22050.0,
            fill: 1.0,
            taps: amp::geometry(rate),
            output: 1.0,
        };
        let combo = amp::ComboSettings {
            drive: drive * 4.0,
            trim: high,
            eq: high / rate * 22050.0,
            skew_level: high.powf(2.0),
        };
        self.ultrasonic.tune(amp::cutoff(high, rate));
        self.interpolation.configure(math::scale(rate));
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let driven = self.amplify(dry, &bass, &combo);
            let mono = self.cabinets(driven);
            [*l, *r] = self.noise.output([mono; 2], precision);
        }
    }
}
