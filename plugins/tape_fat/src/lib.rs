//! TapeFat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, tape::fatness};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<
    airwindows_dsp::resample::Calibrated<State, 2, airwindows_dsp::resample::Linear<0, true>>,
    2,
    0b1,
>;

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    filter: fatness::Filter,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[balance, depth] = params;
        let tone = fatness::Settings::standalone(balance, depth);
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r].map(noise::flush_tiny);
            let output = self.filter.process(input, tone);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn lean_and_fat_keep_the_signed_low_end_without_adding_a_dc_offset() {
    for depth in [0., 5.5 / 29., 1.] {
        let taps = fatness::tap_count(f64::from(depth));
        for balance in [0., 0.25, 0.5, 0.75, 1.] {
            let wet = 2. * f64::from(balance) - 1.;
            for level in [0.375, 16.] {
                let mut left = [0.; 512];
                left[..256].fill(level);
                let mut right = left.map(|x| -x);
                (DESCRIPTOR.activate)(44100.).process(
                    44100.,
                    &[balance, depth],
                    &mut left,
                    &mut right,
                );
                let scaled = level * 8_388_608.;
                let response = (scaled * (taps + 1.) / taps).trunc() / 8_388_608.;
                let expected = level * (1. - wet.max(0.)) + wet * response;
                for i in 127..256 {
                    assert_eq!([left[i], right[i]], [expected, -expected]);
                }
                for i in 383..512 {
                    assert_eq!([left[i], right[i]], [0., 0.]);
                }
            }
        }
    }
}
