//! CStrip2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clip, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "CStrip2",
    "rscst2",
    &[
        Parameter::new("Treble", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Mid", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Bass", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("TrebFrq", 0.5)
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("kHz"),
        Parameter::new("BassFrq", 0.5)
            .curve(|x| x * x * 1570.0 + 30.0)
            .unit("Hz"),
        Parameter::new("LowCap", 1.0),
        Parameter::new("HiCap", 0.0),
        Parameter::new("Compres", 0.0),
        Parameter::new("CompSpd", 0.0),
        Parameter::new("Output", 0.33),
    ],
);

use airwindows_dsp::{
    capacitor::Bank,
    stages::Idle,
    strip::{Compression, Compressor, Equalizer, Tone},
};

#[derive(Default)]
struct State {
    filters: Bank,
    filters_idle: Idle,
    compressor_idle: Idle,
    eq_idle: Idle,
    compressor: [Compressor; 2],
    eq: [Equalizer; 2],
    bank: usize,
    noise: noise::Stereo,
}

fn drive_output(input: f64, gain: f64) -> f64 {
    if gain == 1.0 {
        return input;
    }
    let raw = input * gain;
    let limited = raw.clamp(-1.0, 1.0);
    let x = limited * 1.2533141373155;
    let saturated = (x * x.abs()).sin() / if x == 0.0 { 1.0 } else { x.abs() };
    if gain < 2.0 {
        let mix = (gain - 1.0).max(0.0);
        raw * (1.0 - mix) + saturated * mix
    } else if gain > 2.0 {
        let mix = gain - 2.0;
        saturated * (1.0 - mix) + (limited * clip::SINE_LIMIT).sin() * mix
    } else {
        saturated
    }
}

impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            treble,
            mid,
            bass,
            high,
            low,
            low_cap,
            high_cap,
            amount,
            speed,
            output,
        ] = params;
        let tone = Tone::new(rate, [treble, mid, bass], high, low);
        let compression = Compression::new(rate, amount, speed);
        let lp = f64::from(low_cap).powf(2.0);
        let hp = f64::from(high_cap).powf(2.0);
        let gain = f64::from(output) * 3.0;
        let filtering = lp < 1. || hp > 0.;
        if self.filters_idle.resumed(filtering, left.len()) {
            self.filters = Bank::default();
        }
        if self.eq_idle.resumed(tone.active(), left.len()) {
            self.eq = Default::default();
        }
        if self
            .compressor_idle
            .resumed(compression.active(), left.len())
        {
            self.compressor = Default::default();
            for channel in &mut self.eq {
                channel.resume_alternation(self.bank);
            }
        }
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.input(*l, *r);
            if filtering {
                frame = self.filters.process(frame, [lp; 2], [hp; 2]);
            }
            // In CStrip2 the compressor alone clocks the two-way bank.
            if compression.active() {
                self.bank ^= 1;
                frame = std::array::from_fn(|i| {
                    self.compressor[i].compress(frame[i], self.bank, &compression)
                });
            }
            if tone.active() {
                frame = std::array::from_fn(|i| {
                    let reference = self.eq[i].advance(frame[i]);
                    self.eq[i].process(frame[i], reference, self.bank, &tone)
                });
            }
            [*l, *r] = self
                .noise
                .output(frame.map(|x| drive_output(x, gain)), precision);
        }
    }
}
