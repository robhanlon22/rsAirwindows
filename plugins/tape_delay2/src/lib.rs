//! TapeDelay2 · Airwindows (MIT)
#![forbid(unsafe_code)]
use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    delay::transport::{Track, Tuning},
    math, noise,
    resample::Smoothed,
};
use std::f64::consts::TAU;

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TapeDelay2",
    "rstpdm",
    &[
        Parameter::new("Time", 1.0),
        Parameter::new("Regen", 0.0),
        Parameter::new("Freq", 0.5),
        Parameter::new("Reso", 0.0),
        Parameter::new("Flutter", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    tracks: [Track; 2],
    phase: [f64; 2],
    playback: Smoothed,
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        for track in &mut self.tracks {
            track.reset();
        }
        self.playback = Default::default();
        self.noise = Default::default();
        self.phase = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [time, regen, freq, reso, modulation, mix] = *params;
        self.playback.configure(math::scale(rate));
        let tuning = Tuning::new(freq, reso);
        let mix = math::WetDry::new(mix);
        let base = f64::from(time).powf(4.0) * 25.0 + 1.0;
        let feedback = f64::from(regen).powf(2.0);
        let flutter = f64::from(modulation).powf(5.0) * base * (tuning.frequency * 0.09 + 0.025);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.playback.advance() {
                let wet = std::array::from_fn(|i| {
                    let track = &mut self.tracks[i];
                    let phase = &mut self.phase[i];
                    let speed = base + flutter * (phase.sin() + 1.0);
                    *phase += 0.05 * dry[i] * dry[i];
                    if *phase > TAU {
                        *phase -= TAU;
                    }
                    let sample = dry[i] + track.read(0.0) * feedback;
                    track.write(sample, speed, &tuning);
                    track.play(track.read(0.0), &tuning)
                });
                self.playback.push(wet);
            }
            [*l, *r] = self
                .noise
                .output(mix.mix(self.playback.frame(), dry), precision);
        }
    }
}
