//! SlewSonic · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::{
        Lowpass,
        sections::{Slew, Tuning},
    },
    math, noise,
};

airwindows_dsp::plugin!(stereo, SlewSonic, metadata::METADATA);

#[derive(Default)]
struct SlewSonic {
    last_active_mute: f32,
    path: airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 2, State, 96000>,
        2,
    >,
}

impl Kernel<2> for SlewSonic {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            last_active_mute: Default::default(),
            path: airwindows_dsp::Kernel::prepared(c),
        }
    }
    fn reset(&mut self) {
        self.last_active_mute = 0.;
        self.path.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        &[mute, bright]: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // While Bright is off, moving Mute must not retune a filter
        // whose final audible samples are still fading out.
        if bright > 0. {
            self.last_active_mute = mute;
        }
        self.path.render(
            precision,
            rate,
            &[self.last_active_mute, bright],
            left,
            right,
        );
    }
}

#[derive(Default)]
struct State {
    filter: Slew,
    noise: noise::Stereo,
}

impl airwindows_dsp::resample::Direct<2> for State {
    fn direct(input: [f64; 2], p: &[f32; 2]) -> [f64; 2] {
        let dry = (1. - 3. * f64::from(p[1])).max(0.).powi(2);
        input.map(|x| x.clamp(-1., 1.) * dry)
    }
    fn finish(output: [f64; 2]) -> [f64; 2] {
        output.map(|x| x.clamp(-1., 1.))
    }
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
        let [mute, bright] = params.map(f64::from);
        let frequency = ((mute * 20000.0 + 5000.0) / sample_rate).min(0.499);
        let tuning = Tuning::new::<Lowpass>(frequency, [2.2469796, 0.80193774, 0.55495813, 0.5]);
        let levels = math::stage_mix(bright);
        self.filter.prepare(&tuning, levels, [left, right]);
        if bright == 0. {
            for (l, r) in left.iter_mut().zip(right) {
                let input = self.noise.input(*l, *r);
                [*l, *r] = self
                    .noise
                    .output(input.map(|x| x.clamp(-1., 1.)), precision);
            }
            return;
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = self.filter.process(input);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
