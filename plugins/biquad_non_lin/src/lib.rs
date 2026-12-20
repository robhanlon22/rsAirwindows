//! BiquadNonLin · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::{Bandpass, Coefficients, Lowpass, sections::RampedSection},
    noise, ramp,
};

airwindows_dsp::plugin!(
    stereo,
    ramp::Continuous<
        airwindows_dsp::resample::Calibrated<
            airwindows_dsp::filters::menu::Crossfade<State>,
            5,
            State,
        >,
        5,
        0b11110,
        airwindows_dsp::filters::classic::ResponseChange<4>,
    >,
    metadata::METADATA
);

impl airwindows_dsp::resample::Direct<5> for State {
    fn direct(input: [f64; 2], p: &[f32; 5]) -> [f64; 2] {
        let dry = 1. - (f64::from(p[4]) * 2. - 1.).max(0.);
        input.map(|x| x * dry)
    }
}

#[derive(Debug, Default, Clone)]
struct State {
    noise: noise::Stereo,
    filter: RampedSection,
}

impl airwindows_dsp::filters::menu::Select for State {
    const MODES: airwindows_dsp::Menu = metadata::MODES;
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[mode, frequency, q, drive, mix] = params;
        let bandpass = mode > 0.5;
        // Cube in the parameter's original precision before scaling.
        let cutoff =
            ((f64::from(frequency * frequency * frequency) * 0.9999 + 0.0001) * 0.499).max(0.0001);
        let resonance = (f64::from(q * q * q) * 29.99 + 0.01).max(0.0001);
        let drive = f64::from(drive).powf(2.0);
        let wet = f64::from(mix) * 2.0 - 1.0;
        let target = if bandpass {
            Coefficients::tune::<Bandpass>(cutoff, resonance)
        } else {
            Coefficients::tune::<Lowpass>(cutoff, resonance)
        };
        self.filter.retune(target);

        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let filtered = self.filter.filter_with(input, ramp::Ramp::END, |x, taps| {
                // Both outside taps belong to this response.
                let scale = (1.0 + x * drive).abs();
                for i in [0, 2] {
                    taps[i] = (taps[i] * scale).clamp(-1.0, 1.0);
                }
            });
            self.filter.bound::<16>();
            let output = std::array::from_fn(|ch| {
                let dry = if wet > 0.0 {
                    input[ch] * (1.0 - wet)
                } else {
                    input[ch]
                };
                filtered[ch] * wet + dry
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn the_last_tick_of_an_edit_does_not_ramp_over_the_next_callback() {
    // The 96 kHz host emits some control steps between filter ticks.
    // Commit the last step at the same time even if it precedes a long
    // run of identical, fully settled controls.
    let render = |chunk| {
        let mut processor = (DESCRIPTOR.create)();
        let mut samples = Vec::new();
        for (block, size) in [1, 7, 32, 173, 512, 257, 409, 1024].into_iter().enumerate() {
            let params: [f32; 5] =
                std::array::from_fn(|i| 0.18 + ((i * 29 + block * 7) % 32) as f32 * 0.02);
            let mut l: Vec<_> = (0..size)
                .map(|i| 0.25 * ((samples.len() + i) as f64 * 0.097).cos())
                .collect();
            let mut r = l.clone();
            for (a, b) in l.chunks_mut(chunk).zip(r.chunks_mut(chunk)) {
                processor.process(96000., &params, a, b);
            }
            samples.extend(l);
        }
        samples
    };
    for (i, (a, b)) in render(1024).into_iter().zip(render(1)).enumerate() {
        assert!((a - b).abs() < 1e-10, "frame {i}: {a} vs {b}");
    }
}
