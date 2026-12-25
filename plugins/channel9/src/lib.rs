//! Channel9 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{self, channel},
    noise, stages,
};
use metadata::MODES;

impl airwindows_dsp::resample::Direct<3> for State {
    fn direct(input: [f64; 2], p: &[f32; 3]) -> [f64; 2] {
        // TEAC and Mackie filter the whole signal below the design Nyquist.
        if MODES.index(p[0]) >= 3 {
            [0.; 2]
        } else {
            channel::Through::scaled(input, p[2])
        }
    }
}
type Clocked = airwindows_dsp::filters::menu::Split<State, 3>;
airwindows_dsp::plugin!(stereo,airwindows_dsp::ramp::Continuous<Clocked,3,0b110>,metadata::METADATA);

#[derive(Default, Clone)]
struct State {
    noise: noise::Stereo,
    bank: usize,
    bass: [[f64; 2]; 2],
    slew: [channel::Slew; 2],
    silence: stages::StereoSilence,
    filter_idle: stages::DampedIdle,
    pre: console::Lowpass,
    post: console::Lowpass,
}

impl airwindows_dsp::filters::menu::Select for State {
    const MODES: airwindows_dsp::Menu = metadata::MODES;
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[desk, drive, output] = params;
        let trim = f64::from(output);
        let model = channel::Model::new(MODES.index(desk));
        let drive = channel::Drive::new(drive);
        let cutoff = model.cutoff / rate;
        let filter = cutoff < 0.49999;
        // At lower rates some desks bypass both ultrasonic filters.
        let quiet = self.silence.count_block([left, right]);
        match self.filter_idle.advance(filter, left.len(), quiet) {
            stages::Resume::Release(missed) => {
                self.pre.release(missed);
                self.post.release(missed);
            }
            stages::Resume::Reset => {
                self.pre = console::Lowpass::default();
                self.post = console::Lowpass::default();
            }
            _ => {}
        }
        if filter {
            self.pre.tune(cutoff, std::f64::consts::GOLDEN_RATIO);
            self.post.tune(cutoff, 0.6180339887498949);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let input = if filter {
                self.pre.filter_flushed(input)
            } else {
                input
            };
            let bank = self.bank;
            self.bank ^= 1;
            let output = std::array::from_fn(|i| {
                let bass = &mut self.bass[bank][i];
                if bass.abs() < 1.18e-37 {
                    *bass = 0.0;
                }
                let low = drive.track_bass(input[i], bass, model.bass);
                let dry = input[i] - low;
                let driven = drive.saturate(dry);
                let limited = self.slew[i].limit(driven, model.slew);
                limited * trim
            });
            let output = if filter {
                self.post.filter_flushed(output)
            } else {
                output
            };
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
