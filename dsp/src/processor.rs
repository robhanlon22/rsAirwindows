//! Host-independent lifecycle and in-place block processing.

/// A stateful processor that replaces both channels of a stereo block in place.
///
/// Pass equal-length slices and a sample rate in Hz from 44,100 through 192,000.
/// Mono effects keep independent histories for the two channels.
///
/// Supply one normalized value per control in [`crate::Descriptor::params`] order.
/// Values outside `0.0..=1.0` are clamped. To change a control partway through
/// a block, split both channels at that frame and process each part in turn.
///
/// Empty or mismatched buffers, an invalid rate, a wrong control count or a
/// nonfinite control value leave the buffers and processor state unchanged.
/// In valid blocks, both paths replace any input sample that converts to a
/// nonfinite `f32` with silence.
pub trait Effect: Send {
    /// Clear all histories in place, retaining the allocated delay storage.
    fn reset(&mut self);
    /// Render a stereo block in place using the double-precision signal path.
    fn process(&mut self, rate: f64, params: &[f32], left: &mut [f64], right: &mut [f64]);
    /// Render in place with single-precision input and output rounding.
    ///
    /// Supply `f64` buffers as for [`Self::process`]. Samples are rounded to
    /// `f32` on the way in and out of the processor.
    fn process_f32(&mut self, rate: f64, params: &[f32], left: &mut [f64], right: &mut [f64]);
}

/// Fill the previous buffer with `value` and take its storage, leaving it empty.
/// Pass `None` at setup to allocate `len` elements.
///
/// # Panics
/// In debug builds, panics if the previous buffer has a different length.
pub fn buffer<T: Copy>(previous: Option<&mut Box<[T]>>, value: T, len: usize) -> Box<[T]> {
    if let Some(storage) = previous {
        debug_assert_eq!(storage.len(), len);
        storage.fill(value);
        std::mem::take(storage)
    } else {
        vec![value; len].into_boxed_slice()
    }
}

/// Both paths use double-precision scratch buffers. The selected host format
/// determines input rounding, dither and a few processor-specific coefficients.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Precision {
    /// Round input and output samples to `f32`.
    Single,
    /// Use `f64` input and output samples.
    Double,
}

impl Precision {
    /// Whether the host requested the single-precision signal path.
    pub const fn is_single(self) -> bool {
        matches!(self, Self::Single)
    }
}

/// Signal processing and per-instance state for an effect with `N` controls.
///
/// The [descriptor](crate::Descriptor) binds `N` to the control array length.
/// Allocate delay lines in [`Default`] so rendering can run without allocation.
pub trait Kernel<const N: usize>: Default + Send {
    /// Restore the initial state. Override this to reuse heap-backed storage
    /// with [`buffer`] when resetting on the audio thread.
    fn reset(&mut self) {
        *self = Self::default();
    }

    /// Process a block in place at `rate` Hz. [`Effect`] supplies normalized
    /// controls and nonempty channels of equal length.
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    );
}

/// A single channel of audio with its own history and random generator.
/// The host supplies the same controls to both instances of a stereo pair.
pub trait MonoKernel<const N: usize>: Default + Send {
    /// Restore the initial state, retaining any storage allocated at setup.
    fn reset(&mut self) {
        *self = Self::default();
    }

    /// Process one nonempty channel in place at the given sample rate in Hz.
    fn render_mono(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        samples: &mut [f64],
    );
}

/// Two independent instances of a mono kernel, one per stereo channel.
/// [`Descriptor::mono`](crate::Descriptor::mono()) wraps the kernel automatically.
#[derive(Debug, Default)]
pub struct Dual<T>(T, T);

impl<T: MonoKernel<N>, const N: usize> Kernel<N> for Dual<T> {
    fn reset(&mut self) {
        self.0.reset();
        self.1.reset();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0.render_mono(precision, rate, params, left);
        self.1.render_mono(precision, rate, params, right);
    }
}

struct Processor<T, const N: usize>(T);

pub(crate) fn make<T: Kernel<N> + 'static, const N: usize>() -> Box<dyn Effect> {
    Box::new(Processor::<T, N>(T::default()))
}

impl<T: Kernel<N>, const N: usize> Effect for Processor<T, N> {
    fn reset(&mut self) {
        self.0.reset();
    }
    fn process(&mut self, rate: f64, params: &[f32], left: &mut [f64], right: &mut [f64]) {
        self.process_block(Precision::Double, rate, params, left, right)
    }
    fn process_f32(&mut self, rate: f64, params: &[f32], left: &mut [f64], right: &mut [f64]) {
        self.process_block(Precision::Single, rate, params, left, right)
    }
}

impl<T: Kernel<N>, const N: usize> Processor<T, N> {
    fn process_block(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if left.is_empty() || left.len() != right.len() || !(44100.0..=192000.0).contains(&rate) {
            return;
        }
        let Some(controls) = normalized::<N>(params) else {
            return;
        };
        prepare(left, precision);
        prepare(right, precision);
        self.0.render(precision, rate, &controls, left, right);
        if precision.is_single() {
            round_to_float(left);
            round_to_float(right);
        }
    }
}

// Validate the entire control block before writing either channel or changing
// any signal history. The array lives on the stack even under automation.
fn normalized<const N: usize>(params: &[f32]) -> Option<[f32; N]> {
    let controls: &[f32; N] = params.try_into().ok()?;
    if controls.iter().any(|x| !x.is_finite()) {
        return None;
    }
    Some(controls.map(|x| x.clamp(0.0, 1.0)))
}

fn prepare(samples: &mut [f64], precision: Precision) {
    for x in samples {
        let float = *x as f32;
        if !float.is_finite() {
            *x = 0.0;
        } else if precision.is_single() {
            *x = f64::from(float);
        }
    }
}

fn round_to_float(samples: &mut [f64]) {
    for x in samples {
        *x = f64::from(*x as f32);
    }
}
