//! ButterComp2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Precision, linked::butter, math, noise, ramp};

airwindows_dsp::plugin!(
    stereo,
    ramp::Continuous<ramp::Batched<State>, 3>,
    metadata::METADATA
);

#[derive(Debug)]
struct State {
    silence: airwindows_dsp::stages::StereoSilence,
    channels: [butter::Channel<2>; 2],
    bank: usize,
    previous: [f64; 2],
    output: [airwindows_dsp::delay::Interval; 2],
    residue: [i32; 2],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            silence: Default::default(),
            channels: Default::default(),
            bank: 0,
            previous: [0.0; 2],
            output: Default::default(),
            residue: [0, 850010],
            noise: Default::default(),
        }
    }
}

impl ramp::Segments<3> for State {
    fn process<'a>(
        &mut self,
        precision: Precision,
        rate: f64,
        segments: impl ExactSizeIterator<Item = ramp::Segment<'a, 3>>,
    ) {
        let setup = butter::Settings::at_scale(math::scale(rate));
        let lag = airwindows_dsp::delay::FractionalTap::new(math::scale(rate) - 1.);
        for (params, left, right) in segments {
            let &[compress, output, wet] = params;
            let settings = setup(compress);
            let level = f64::from(output) * 2.;
            self.silence
                .visit_at(left, right, settings.hold, |l, r, past_hold| {
                    let dry = [
                        noise::residue(*l, &mut self.residue[0]),
                        noise::residue(*r, &mut self.residue[1]),
                    ];
                    let frame = std::array::from_fn(|i| {
                        self.channels[i].adaptive(
                            past_hold[i],
                            dry[i],
                            &settings,
                            self.bank,
                            self.previous[i],
                        ) * level
                    });
                    self.bank ^= 1;
                    // The detector listens after the mix, before dither.
                    let mixed = math::mix(dry, frame, f64::from(wet));
                    self.previous = std::array::from_fn(|i| self.output[i].delay(mixed[i], lag));
                    [*l, *r] = self.noise.output(mixed, precision);
                });
        }
    }
}
