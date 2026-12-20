//! RingModulatorMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    MonoKernel, Precision, math, noise, ramp,
    ring::{Carrier, Mix},
};

airwindows_dsp::plugin!(
    paired,
    ramp::Retraced<State, 3>,
    metadata::METADATA,
    ramp::Retraced<State<2>, 3>
);

#[derive(Debug)]
struct State<const N: usize = 1> {
    carrier: Carrier,
    seeds: [u32; N],
}

impl<const N: usize> Default for State<N> {
    fn default() -> Self {
        Self {
            carrier: Default::default(),
            seeds: [123_456_789; N],
        }
    }
}

impl<const N: usize> State<N> {
    fn render_lanes(&mut self, rate: f64, params: &[f32; 3], mut samples: [&mut [f64]; N]) {
        let [frequency, soar, mix] = params.map(f64::from);
        let delta = frequency.powf(5.);
        let scale = math::scale(rate);
        let mix = Mix::new(soar, mix);
        for i in 0..samples[0].len() {
            let input = std::array::from_fn::<_, N, _>(|ch| samples[ch][i]);
            let frame = self.carrier.frame(input, delta, scale, mix);
            for ((lane, seed), value) in samples.iter_mut().zip(&mut self.seeds).zip(frame) {
                lane[i] = value;
                noise::xorshift(seed);
                noise::dither(&mut lane[i], *seed, 5.5e-36);
            }
        }
    }
}

impl MonoKernel<3> for State {
    fn render_mono(&mut self, _: Precision, rate: f64, params: &[f32; 3], samples: &mut [f64]) {
        self.render_lanes(rate, params, [samples]);
    }
}

impl airwindows_dsp::Kernel<3> for State<2> {
    fn render(
        &mut self,
        _: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.render_lanes(rate, params, [left, right]);
    }
}
