//! StoneFireComp · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    air::Crossover,
    linked::pop::{Compression, Compressor},
    math, noise,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 10, 0b0010001000>, metadata::METADATA);

#[derive(Default)]
struct State {
    crossover: Crossover,
    fire: Compressor,
    stone: Compressor,
    noise: noise::Stereo,
}
impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [fire, fa, fr, ft, stone, sa, sr, st, range, ratio] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let fire_settings = Compression::native([fire, ratio, fa, fr], scale);
        let stone_settings = Compression::native([stone, ratio, sa, sr], scale);
        let fire_trim = (ft * 2.).powf(3.);
        let stone_trim = (st * 2.).powf(3.);
        let cutoff = 1. - range.powf(2.);
        self.crossover.prepare(sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let (stone, dry) = self.crossover.split(dry, cutoff);
            let fire: [f64; 2] = std::array::from_fn(|i| dry[i] - stone[i]);
            let high = self.fire.process(fire, &fire_settings, fire_trim);
            let low = self.stone.process(stone, &stone_settings, stone_trim);
            [*l, *r] = self
                .noise
                .output([low[0] + high[0], low[1] + high[1]], precision);
        }
    }
}
