//! Righteous4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel,
    quantize::{self, Benford},
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct Channel {
    harmonic: f64,
    bass: [f64; 26],
    previous: f64,
    slope: f64,
    before_clip: f64,
    quantizer: Benford,
}
#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: airwindows_dsp::noise::Stereo,
}
struct Settings {
    target: f64,
    decay: f64,
    mid: f64,
    smoothing: f64,
    ceiling: f64,
}
impl Settings {
    fn new(target: f32, rate: f64) -> Self {
        let scale = airwindows_dsp::math::scale(rate);
        Self {
            target: 10.0_f64.powf((f64::from(target) * 24.0 - 28.0 + 17.0) / 20.0),
            decay: 1.0 - 0.0002597 / scale,
            mid: (20.0 / 149940.0) / scale,
            smoothing: 0.718 - scale * 0.05,
            ceiling: 10.0_f64.powf(-0.0058888),
        }
    }
}
impl Channel {
    fn harmonics(&mut self, x: f64, s: &Settings) -> (f64, f64) {
        self.harmonic *= s.decay;
        let second = (2.0 * x * x * self.harmonic).sin();
        let limited = x.clamp(-1.2533141373155, 1.2533141373155);
        let bridge =
            (limited * limited.abs()).sin() / if limited == 0.0 { 1.0 } else { limited.abs() };
        if x > bridge {
            self.harmonic += (x - bridge) * 0.0009;
        }
        if x < -bridge {
            self.harmonic += (x + bridge) * 0.0009;
        }
        (bridge, second)
    }
    fn correct_bass(&mut self, x: f64, second: f64, s: &Settings) -> f64 {
        const GOLDEN: f64 = 0.6180339887498949;
        let mut remainder = x;
        let mut correction = 0.0;
        for tap in &mut self.bass {
            *tap = *tap * (1.0 - s.mid) + remainder * s.mid;
            remainder -= *tap;
            correction += *tap;
        }
        let adjusted = x - (correction * second.abs() - second * GOLDEN);
        let shaped = if adjusted < 0.0 {
            adjusted * (1.0 - GOLDEN) - (-adjusted).sin() * GOLDEN
        } else {
            adjusted
        };
        shaped * s.target
    }
    fn smooth_slope(&mut self, x: f64, s: &Settings) -> f64 {
        let slope = x - self.previous;
        let filtered = slope * s.smoothing + self.slope * (1.0 - s.smoothing);
        self.slope = slope;
        self.previous = x;
        x - (slope - filtered)
    }
    fn soft_clip(&mut self, x: f64, ceiling: f64) -> f64 {
        let previous = std::mem::replace(&mut self.before_clip, x);
        airwindows_dsp::clip::soften_pair(previous, x, ceiling, 0.2135, || {}).1
    }
    fn process(&mut self, x: f64, s: &Settings, depth: Option<f64>) -> f64 {
        let (bridge, second) = self.harmonics(x / s.target, s);
        let corrected = self.correct_bass(bridge, second, s);
        let dry = self.smooth_slope(corrected, s);
        let clipped = self.soft_clip(dry, s.ceiling);
        match depth {
            Some(scale) => self.quantizer.shape_legacy(clipped, dry, scale),
            None => clipped,
        }
    }
}
impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: airwindows_dsp::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(params[0], sample_rate);
        let depth = match MODES.index(params[1]) {
            0 => Some(quantize::CD),
            1 => Some(quantize::HD),
            _ => None,
        };
        // At 32 bits the signal bypasses the fixed-point shaper. The
        // correction includes the clipper's previous error, which may
        // be almost full scale. Never apply it to a later passage.
        if depth.is_none() && !left.is_empty() {
            for channel in &mut self.channels {
                channel.quantizer.shaping = 0.;
            }
        }
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            let mut frame = [
                self.channels[0].process(a, &settings, depth),
                self.channels[1].process(b, &settings, depth),
            ];
            if depth.is_none() {
                frame = self.noise.output(frame, precision);
            }
            [*l, *r] = frame.map(|x| x.clamp(-settings.ceiling, settings.ceiling));
        }
    }
}

#[test]
fn the_float_path_does_not_store_a_clipping_correction() {
    use airwindows_dsp::Precision;
    let mut state = State::default();
    let mut l = [-0.875, 0.875, 0.875];
    state.render(Precision::Double, 44100., &[1., 0.], &mut l, &mut [0.; 3]);
    let error = state.channels[0].quantizer.shaping;
    assert!(error < -0.6);
    state.render(Precision::Double, 44100., &[1., 1.], &mut [], &mut []);
    assert_eq!(state.channels[0].quantizer.shaping, error);
    state.render(
        Precision::Double,
        44100.,
        &[1., 1.],
        &mut [0.; 1024],
        &mut [0.; 1024],
    );
    assert_eq!(state.channels[0].quantizer.shaping, 0.);
    l.fill(0.);
    state.render(Precision::Double, 44100., &[1., 0.], &mut l, &mut [0.; 3]);
    assert!(l.iter().all(|x| x.abs() <= 1. / quantize::CD));
}
