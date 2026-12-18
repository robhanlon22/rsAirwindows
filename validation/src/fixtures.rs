//! Small processors for testing adapter behavior in isolation. Native tests
//! exercise the real plug-ins through their own exported factories.
use airwindows_dsp::{
    Descriptor, Dual, Kernel, Menu, Metadata, MonoKernel, Parameter, Precision, ramp,
};

/// A two-sample delay with a quieter wet signal, so a test can distinguish
/// bypass from wet playback even when both histories are aligned.
pub const DELAY: Descriptor = Descriptor::stereo::<Dual<Delay>, _>(
    Metadata::stereo("Delay", &[Parameter::new("Gain", 0.5)]).with_latency(2),
);

#[derive(Default)]
struct Delay([f64; 2]);

impl MonoKernel<1> for Delay {
    fn render_mono(&mut self, _: Precision, _: f64, [gain]: &[f32; 1], samples: &mut [f64]) {
        for sample in samples {
            let [oldest, recent] = self.0;
            self.0 = [recent, *sample];
            *sample = oldest * f64::from(*gain);
        }
    }
}

const GAIN: Parameter = Parameter::new("Gain", 0.5);
const TRIM: Parameter = Parameter::new("Trim", 0.5);
const GAINS: [Parameter; 3] = [GAIN, TRIM, Parameter::new("Level", 0.5)];
const MODE: Menu = Menu::indexed(&["Off", "Short", "Medium", "Long"]);

/// A stepped, automatable control with two intermediate choices.
pub const STEPPED: Descriptor = Descriptor::stereo::<Dual<Delay>, _>(
    Metadata::stereo("Stepped", &[Parameter::new("Level", 0.0).menu(MODE)]).with_latency(2),
);

/// Splitting a wet block changes the slope, making redundant automation observable.
pub const RAMP: Descriptor = Descriptor::stereo::<Gain, _>(Metadata::stereo("Ramp", &GAINS));

// Only the adapter delays the dry signal in these bypass tests. The wet
// path has no delay, so an accidental switch to wet fails the comparison.
pub const SETUP_DELAY: Descriptor = Descriptor::stereo::<Gain, _>(
    Metadata::stereo(
        "Setup",
        &[GAIN, TRIM, Parameter::new("Delay", 2.0 / 3.0).menu(MODE)],
    )
    .with_setup_latency(2, |value| [0, 64, 80, 84][MODE.index(value)], 80),
);

pub const LONG_DELAY: Descriptor = Descriptor::stereo::<Gain, _>(
    Metadata::stereo("Long", &GAINS).with_rate_dependent_latency(|rate| (rate / 20.0) as u32, 2205),
);

#[derive(Default)]
struct Gain(ramp::Targets<1>);

impl Kernel<3> for Gain {
    fn render(
        &mut self,
        _: Precision,
        _: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // All three controls start at unity. Changing any one moves the ramp.
        let [gain, trim, level] = params.map(f64::from);
        let block = self.0.update([(2.0 * gain) * (2.0 * trim) * (2.0 * level)]);
        for (l, r, frame) in ramp::frames(left, right) {
            let [scale] = block.at(frame);
            *l *= scale;
            *r *= scale;
        }
    }
}

#[derive(Default)]
struct Interrupted(bool);

impl Kernel<0> for Interrupted {
    fn reset(&mut self) {
        assert!(std::mem::replace(&mut self.0, true), "interrupted reset");
    }
    fn render(&mut self, _: Precision, _: f64, _: &[f32; 0], _: &mut [f64], _: &mut [f64]) {}
}

/// The first reset interrupts the processor with a panic. The second succeeds.
pub const INTERRUPTED_RESET: Descriptor =
    Descriptor::stereo::<Interrupted, _>(Metadata::stereo("Test", &[]));
