//! BiquadStereo · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters};
use metadata::MODES;

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        filters::menu::Split<State, 4>,
        4,
        0b1110,
        filters::classic::ResponseChange<1, State>,
    >,
    metadata::METADATA
);

#[derive(Default, Clone)]
struct State(filters::classic::Cascade<1>);

impl airwindows_dsp::resample::Direct<4> for State {
    fn direct(input: [f64; 2], p: &[f32; 4]) -> [f64; 2] {
        let wet = f64::from(p[3]) * 2. - 1.;
        filters::classic::direct(input, wet, matches!(MODES.index(p[0]), 1 | 3))
    }
}

impl airwindows_dsp::filters::menu::Select for State {
    const MODES: airwindows_dsp::Menu = metadata::MODES;
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [mode, freq, q, wet] = *params;
        // Reproduce the original AU's Float32 parameter conversions and output dither.
        let settings = filters::classic::Settings::new(
            filters::classic::Mode::from_number(MODES.index(mode) + 1),
            f64::from((9.999999747378752e-05 + f64::from(freq) * 0.9999000000025262) as f32),
            f64::from((0.009999999776482582 + f64::from(q) * 29.990000000223517) as f32),
            f64::from((-1.0 + f64::from(wet) * 2.0) as f32),
        );
        // Round at the AU boundary. A band-limited reconstruction can
        // overshoot the largest finite host float before narrowing.
        let round =
            |x: &mut f64| *x = f64::from(airwindows_dsp::noise::float_history_sample(*x) as f32);
        left.iter_mut().chain(&mut *right).for_each(round);
        self.0.process(Precision::Single, &settings, left, right);
        left.iter_mut().chain(right).for_each(round);
    }
}
