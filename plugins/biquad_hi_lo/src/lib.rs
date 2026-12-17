//! BiquadHiLo · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::{
        Highpass, Lowpass,
        limits::THREE,
        sections::{Cut, Tuning},
    },
    noise,
    stages::StereoSilence,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    silence: StereoSilence,
    high: Cut,
    low: Cut,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [high, low] = params.map(f64::from);
        let high_pass = (high != 0.0)
            .then(|| Tuning::new::<Highpass>((high * 330.0 + 20.0) / sample_rate, THREE));
        let low_pass = (low != 0.0).then(|| {
            Tuning::new::<Lowpass>(
                ((1.0 - low).powf(2.0) * 17000.0 + 3000.0) / sample_rate,
                THREE,
            )
        });
        let quiet = self.silence.count_block([left, right]);
        self.high.prepare(high_pass, left.len(), quiet);
        self.low.prepare(low_pass, left.len(), quiet);
        if high == 0. && low == 0. {
            for (l, r) in left.iter_mut().zip(right) {
                let input = self.noise.input(*l, *r);
                [*l, *r] = self.noise.output(input, precision);
            }
            return;
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = self.high.process(input);
            let frame = self.low.process(frame);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_filters_discard_history_after_a_long_bypass() {
        for controls in [[0.65, 0.], [0., 0.65]] {
            let mut state = State::default();
            let mut silent = [0.; 2048];
            let mut right = silent;
            // The transient reaches all three sections before bypass.
            let mut l = [0.125; 512];
            let mut r = [-0.25; 512];
            l[511] = -0.25;
            r[511] = 0.125;
            state.render(Precision::Double, 44_100., &controls, &mut l, &mut r);
            state.render(
                Precision::Double,
                44_100.,
                &[0.; 2],
                &mut silent,
                &mut right,
            );
            l.fill(0.);
            r.fill(0.);
            state.render(Precision::Double, 44_100., &controls, &mut l, &mut r);
            let peak = l.into_iter().chain(r).map(f64::abs).fold(0., f64::max);
            assert!(peak < 1e-5, "{controls:?} replayed {peak}");
        }
    }

    #[test]
    fn asymmetric_cutoff_changes_do_not_pump_the_filter_banks() {
        for (rate, high, low) in [(44100.0, 1, 3), (192000.0, 8, 2)] {
            let mut state = State::default();
            for block in 0..2600 {
                let (control, input, n) = if block % 2 == 0 {
                    (0.99, 0.125, high)
                } else {
                    (0.01, -0.25, low)
                };
                let mut l = [input; 8];
                let mut r = [input * -0.75; 8];
                state.render(
                    Precision::Double,
                    rate,
                    &[control; 2],
                    &mut l[..n],
                    &mut r[..n],
                );
                assert!(
                    l.into_iter().chain(r).all(|x| x.abs() < 4096.0),
                    "{rate} Hz, block {block} gave {l:?} {r:?}"
                );
            }
        }
    }
}
