//! VerbSevens · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, noise,
    reverb::matrix::{LateMatrix, Topology},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

use airwindows_dsp::reverb::{
    Banks, PhaseReset, delay_banks,
    four::{cross_diffusion, reflections},
    render::Accumulator,
    reset_banks,
    stage::Rate,
};
const EARLY: [[usize; 4]; 4] = [
    [17, 19, 24, 6682],
    [31, 37, 41, 43],
    [47, 6312, 755, 6697],
    [67, 71, 73, 6638],
];
const LATE_DELAYS: [[usize; 6]; 6] = [
    [511, 1282, 772, 2663, 227, 763],
    [626, 265, 3699, 3489, 2923, 281],
    [592, 2551, 136, 2795, 2000, 1652],
    [394, 535, 2114, 69, 1239, 2822],
    [269, 508, 2962, 2959, 214, 189],
    [1120, 226, 530, 847, 539, 1989],
];

struct State {
    early: Banks<4>,
    feedback: [[f64; 4]; 2],
    late: LateMatrix,
    sampler: Accumulator,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            early: delay_banks(EARLY),
            feedback: [[0.0; 4]; 2],
            late: LateMatrix::new(LATE_DELAYS),
            sampler: Default::default(),
            noise: Default::default(),
        }
    }
}

impl State {
    fn reflect(&mut self, input: [f64; 2]) -> [f64; 2] {
        const FOUR: f64 = 0.0625 + 0.0625 + 0.03125;
        const SIX: f64 = 0.0078125 + 0.0078125 + 0.00390625;
        let previous = self.feedback;
        let early = std::array::from_fn(|ch| {
            let taps = reflections(
                &mut self.early[ch],
                input[ch],
                previous[ch],
                FOUR * 0.345,
                cross_diffusion,
            );
            self.feedback[1 - ch] = cross_diffusion(taps);
            let [a, b, c, d] = taps;
            (a + b + c + d) * (FOUR * 0.22)
        });
        self.late
            .process(early, SIX * 0.34, SIX * 0.32, Topology::Conference)
    }
}

impl Kernel<0> for State {
    fn reset(&mut self) {
        reset_banks(&mut self.early);
        self.feedback = [[0.0; 4]; 2];
        self.late.reset();
        self.sampler = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let rate = Rate::rockstar(1.0, (1.0 / 48000.0) * sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if let Some(input) =
                self.sampler
                    .accumulate(dry, rate.step, rate.limit, PhaseReset::Restart)
            {
                let response = self.reflect(input);
                self.sampler.push(response);
            }
            let frame = self.sampler.quadratic(1.0, -0.375);
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}
