//! Channel5 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::channel, noise};
use metadata::MODES;

type Clocked = channel::Clocked<State, 3>;
airwindows_dsp::plugin!(stereo, Processor, metadata::METADATA);

#[derive(Default)]
struct Processor {
    desk: airwindows_dsp::ramp::Continuous<Clocked, 3, 0b110>,
    bus: [Bus; 2],
    tail: usize,
}

#[derive(Default)]
struct Bus {
    error: f64,
    run: i8,
    quiet: usize,
}

impl Bus {
    fn shape(&mut self, sample: f64, hold: usize) -> f64 {
        if sample.abs() > 1e-6 {
            self.quiet = 0;
        } else if self.quiet >= hold {
            self.error = 0.;
            self.run = 0;
            return sample;
        } else {
            self.quiet += 1;
        }
        // Channel5 sums the current, uncorrected float rounding error.
        // A periodic slew limit can round in only one direction. Stop
        // that drift after 32 nonzero residuals of the same sign, and
        // bound the slower random walk to -100 dBFS.
        let residual = sample - f64::from(sample as f32);
        if residual > 0. {
            self.run = self.run.max(0).saturating_add(1);
        } else if residual < 0. {
            self.run = self.run.min(0).saturating_sub(1);
        }
        self.error = if self.run.unsigned_abs() >= 32 {
            0.
        } else {
            noise::flush_tiny((self.error + residual).clamp(-1e-5, 1e-5))
        };
        sample + self.error
    }
}

impl Kernel<3> for Processor {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            desk: Kernel::prepared(c),
            bus: Default::default(),
            tail: 0,
        }
    }

    fn reset(&mut self) {
        self.desk.reset();
        self.bus = Default::default();
        self.tail = 0;
    }

    fn set_block_tail(&mut self, frames: usize) {
        self.tail = frames;
        self.desk.set_block_tail(frames);
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // Shape the actual output bus after conversion, model changes
        // and control ramps. Only a host buffer boundary bleeds charge.
        self.desk
            .render(Precision::Double, rate, params, left, right);
        let last = std::mem::take(&mut self.tail) == 0;
        if !precision.is_single() || params[2] == 0. {
            self.bus = Default::default();
            return;
        }
        let hold = (2048. * rate / 44_100.) as usize;
        for (bus, channel) in self.bus.iter_mut().zip([left, right]) {
            for sample in channel {
                *sample = bus.shape(*sample, hold);
            }
            if last {
                bus.error = noise::flush_tiny(bus.error * 0.999999);
            }
        }
    }
}

#[derive(Default, Clone)]
struct State {
    bank: usize,
    bass: [[f64; 2]; 2],
    previous: [f64; 2],
}

impl airwindows_dsp::filters::menu::Select for State {
    const MODES: airwindows_dsp::Menu = MODES;
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[desk, drive, output] = params;
        let trim = f64::from(output);
        let model = channel::Model::new(MODES.index(desk));
        let density = f64::from(drive).powf(2.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r];
            let bank = self.bank;
            self.bank ^= 1;
            let output = std::array::from_fn(|i| {
                let bass = &mut self.bass[bank][i];
                let dry = channel::highpass(input[i], bass, model.bass);
                // Unlike the other Channel variants there is no input
                // noise to stop the two bass filters decaying indefinitely.
                *bass = noise::flush_tiny(*bass);
                let driven = channel::rectifier(dry, density);
                let limited = channel::limit(driven, self.previous[i], model.slew);
                self.previous[i] = limited;
                limited * trim
            });
            [*l, *r] = output;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_bus_accumulates_current_error_and_bleeds_once_per_host_buffer() {
        for rate in [44_100., 48_000., 192_000.] {
            let mut single = Processor::default();
            let mut double = Processor::default();
            let mut error = [0.; 2];
            for frame in 0..8192 {
                let t = std::f64::consts::TAU * f64::from(frame) / rate;
                let input = [0.25 * (t * 997.).cos(), 0.375 * (t * 3511.).sin()];
                let params = [0., if frame < 4000 { 0. } else { 0.5 }, 1.];
                let tail = 127 - frame as usize % 128;
                let run = |kernel: &mut Processor, precision| {
                    let [mut l, mut r] = input.map(|x| [f64::from(x as f32)]);
                    kernel.set_block_tail(tail);
                    kernel.render(precision, rate, &params, &mut l, &mut r);
                    [l[0], r[0]]
                };
                let dry = run(&mut double, Precision::Double);
                let shaped = run(&mut single, Precision::Single);
                for i in 0..2 {
                    error[i] += dry[i] - f64::from(dry[i] as f32);
                    assert!(
                        (shaped[i] - (dry[i] + error[i])).abs() < 1e-14,
                        "{rate} Hz frame {frame} channel {i}"
                    );
                    if tail == 0 {
                        error[i] *= 0.999999;
                    }
                }
            }
        }
    }

    #[test]
    fn a_periodic_rounding_error_cannot_build_a_dc_offset() {
        let mut state = Processor::default();
        for _ in 0..64 {
            let mut l: [f64; 1024] = std::array::from_fn(|i| if i % 4 < 2 { 1. } else { -1. });
            let mut r = l.map(|x| -x);
            state.render(Precision::Single, 44_100., &[0., 0., 1.], &mut l, &mut r);
            assert!(
                state
                    .bus
                    .iter()
                    .all(|x| x.error.abs() < f64::from(f32::EPSILON))
            );
        }
        let mut l = [0.; 256];
        let mut r = l;
        state.render(Precision::Single, 44_100., &[0., 0., 0.], &mut l, &mut r);
        // The continuous Output ramp must finish before digital black.
        assert!(l[88..].iter().chain(&r[88..]).all(|&x| x == 0.));
        assert!(state.bus.iter().all(|bus| bus.error == 0.));
    }

    #[test]
    fn bounded_error_expires_per_lane_and_a_mute_clears_it_immediately() {
        let mut state = Processor::default();
        for polarity in [-1., 1.] {
            let mut bus = Bus::default();
            // Alternating but unequal residuals evade the one-way guard.
            for i in 0..2048 {
                let delta = if i % 2 == 0 { -2e-9 } else { 2e-8 };
                bus.shape(polarity * (0.75 + delta), 2048);
                assert!(bus.error.abs() <= 1e-5);
            }
            assert_eq!(bus.error, polarity * 1e-5);
            for _ in 0..2048 {
                assert_eq!(bus.shape(0., 2048), polarity * 1e-5);
            }
            assert_eq!(bus.shape(0., 2048), 0.);
        }
        state.bus[0].error = 1e-6;
        state.bus[1].error = -1e-6;
        let mut l = [0.25; 16];
        let mut r = [-0.25; 16];
        state.render(Precision::Single, 44_100., &[0., 0., 0.], &mut l, &mut r);
        assert_eq!((l, r), ([0.; 16], [0.; 16]));
        assert!(state.bus.iter().all(|bus| bus.error == 0.));
    }

    #[test]
    fn both_bass_banks_settle_after_an_impulse() {
        let mut state = State::default();
        state.render(
            Precision::Double,
            44_100.,
            &[0., 0., 1.],
            &mut [0.125; 2],
            &mut [-0.125; 2],
        );
        for _ in 0..300 {
            state.render(
                Precision::Double,
                44_100.,
                &[0., 0., 1.],
                &mut [0.; 1024],
                &mut [0.; 1024],
            );
        }
        assert_eq!(state.bass, [[0.; 2]; 2]);
    }
}
