//! Host-independent lifecycle and in-place block processing.

/// In-place processing on two slices. Mono kernels process each side independently.
/// Both paths accept 44.1 through 192 kHz and normalized parameters in catalog order.
/// Mismatched buffers, invalid rates and malformed parameter lists leave audio untouched.
pub trait Effect: Send {
    /// Clear all histories in place, retaining the allocated delay storage.
    fn reset(&mut self);
    /// Render a stereo block in place using the double-precision signal path.
    fn process(&mut self, rate: f64, params: &[f32], left: &mut [f64], right: &mut [f64]);
    /// Host single-precision path, with f64 scratch buffers for intermediate processing.
    fn process_f32(&mut self, rate: f64, params: &[f32], left: &mut [f64], right: &mut [f64]);
}

/// Recycle a heap-backed buffer during reset. Only initial creation allocates.
pub(crate) fn buffer<T: Copy>(previous: Option<&mut Box<[T]>>, value: T, len: usize) -> Box<[T]> {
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
pub(crate) enum Precision {
    Single,
    Double,
}

impl Precision {
    pub(crate) const fn is_single(self) -> bool {
        matches!(self, Self::Single)
    }
}

// Connect the descriptor's control count to the kernel's array pattern.
// Validate the dynamic host slice once, before entering this interface.
pub(crate) trait Kernel<const N: usize>: Default + Send {
    fn reset(&mut self) {
        *self = Self::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    );
}

#[derive(Default)]
pub(crate) struct Dual<T>(T, T);

impl<T: Kernel<N>, const N: usize> Kernel<N> for Dual<T> {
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
        self.0.render(precision, rate, params, left, right);
        self.1.render(precision, rate, params, right, left);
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
