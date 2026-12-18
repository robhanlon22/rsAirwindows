//! TubeDesk · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::desk, math, noise, sag::StereoSupply};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    desks: [desk::Desk; 2],
    // 549 frames at 44.1 kHz become 2,390 at 192 kHz.
    // Round the storage up to the next group of 64.
    supply: StereoSupply<2432, 38>,
}

impl Kernel<0> for State {
    fn reset(&mut self) {
        self.supply.reset();
        self.desks = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let response = desk::Response::new(scale, 0.5, 0.128, 0.105);
        let depth = (549.0 * scale) as usize;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let driven = self.supply.apply(input, depth, 0.4384938);
            let output =
                std::array::from_fn(|i| self.desks[i].process(input[i], driven[i], &response));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn returning_to_a_longer_window_cannot_restore_the_old_supply_charge() {
    airwindows_validation::checks::assert_desk_rate_return::<State>(2390, 549, 1.);
}
