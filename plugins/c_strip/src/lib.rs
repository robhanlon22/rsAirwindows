//! CStrip · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, delay::History, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "CStrip",
    "rscstr",
    &[
        Parameter::new("Treble", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Mid", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Bass", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Lowpass", 1.0)
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("kHz"),
        Parameter::new("TrebFrq", 0.4)
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("kHz"),
        Parameter::new("BassFrq", 0.4)
            .curve(|x| x * x * 1570.0 + 30.0)
            .unit("Hz"),
        Parameter::new("Hipass", 0.0)
            .curve(|x| x * x * 1570.0 + 30.0)
            .unit("Hz"),
        Parameter::new("Gate", 0.0),
        Parameter::new("Compres", 0.0),
        Parameter::new("CompSpd", 0.0),
        Parameter::new("TimeLag", 0.0),
        Parameter::new("OutGain", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
    ],
);

use airwindows_dsp::{
    stages::Idle,
    strip::{Compression, Compressor, Cuts, Filters, Tone},
};

#[derive(Default)]
struct Gate {
    negative: bool,
    crossing: u16,
    hold: f64,
}

impl Gate {
    fn process(&mut self, input: f64, threshold: f64) -> f64 {
        if input > 0.0 {
            // Before any negative half-cycle, a zero hold time would
            // mute every initial positive sample, even above threshold.
            if self.negative || self.crossing == 0 {
                self.crossing = 66;
            }
            self.negative = false;
        } else {
            self.crossing = (self.crossing + 1).min(220);
            self.negative = true;
        }
        let duration = f64::from(self.crossing);
        let reopen = if self.hold == 0.0 {
            input.abs() > threshold
        } else {
            input.abs() > threshold * 1.1 && self.hold < duration
        };
        self.hold = if reopen {
            duration
        } else {
            (self.hold - 0.028331119964586).max(0.0)
        };
        if self.hold >= 1.0 {
            return input;
        }
        if self.hold == 0.0 {
            return 0.0;
        }
        let bleed = (1.0 - input.abs().cos()) * (1.0 - self.hold);
        if input > 0.0 {
            input * self.hold + bleed
        } else {
            input * self.hold - bleed
        }
    }
}

#[derive(Default)]
struct State {
    gate: [Gate; 2],
    gate_idle: Idle,
    compressor_idle: Idle,
    filters: [Filters; 2],
    compressor: [Compressor; 2],
    lag: History<[f64; 2], 1024>,
    bank: usize,
    noise: noise::Stereo,
}

impl Kernel<12> for State {
    fn reset(&mut self) {
        self.gate = Default::default();
        self.gate_idle = Idle::default();
        self.compressor_idle = Idle::default();
        self.filters = Default::default();
        self.compressor = Default::default();
        self.lag.reset();
        self.bank = 0;
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 12],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            treble,
            mid,
            bass,
            lowpass,
            high,
            low,
            highpass,
            gate,
            amount,
            speed,
            lag,
            output,
        ] = params;
        let tone = Tone::new(rate, [treble, mid, bass], high, low);
        let cuts = Cuts::new(rate, lowpass, highpass, output);
        let compression = Compression::new(rate, amount, speed);
        let threshold = f64::from(gate).powf(4.0) / 3.0 + 0.00018;
        let offset = f64::from(lag).powf(5.0) * 700.0;
        let gate_active = threshold > 0.00018;
        if self.gate_idle.resumed(gate_active, left.len()) {
            self.gate = Default::default();
        }
        if self
            .compressor_idle
            .resumed(compression.active(), left.len())
        {
            self.compressor = Default::default();
        }
        for channel in &mut self.filters {
            channel.prepare(&cuts, &tone, left.len());
        }
        for (l, r) in left.iter_mut().zip(right) {
            self.bank ^= 1;
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let filters = &mut self.filters[i];
                let reference = filters.eq.advance(input[i]);
                let mut sample = input[i];
                if gate_active {
                    sample = self.gate[i].process(sample, threshold);
                }
                sample = filters.highpass(sample, self.bank, &cuts);
                if compression.active() {
                    sample = self.compressor[i].compress(sample, self.bank, &compression);
                }
                if tone.active() {
                    sample = filters.eq.process(sample, reference, self.bank, &tone);
                }
                sample
            });
            // Zero lag still records audio for future delay changes.
            let frame = self.lag.push_delayed(frame, offset);
            let output =
                std::array::from_fn(|i| self.filters[i].lowpass(frame[i], self.bank, &cuts));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
