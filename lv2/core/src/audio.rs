//! Transfer a stereo LV2 block without aliasing host memory.
const CHUNK: usize = 8192;

/// Preallocated stereo planes for effects that widen single-precision audio.
/// Construct once in the plug-in's instantiate callback.
#[derive(Debug)]
pub struct Stereo {
    left: Box<[f64]>,
    right: Box<[f64]>,
}

impl Default for Stereo {
    fn default() -> Self {
        Self {
            left: vec![0.; CHUNK].into_boxed_slice(),
            right: vec![0.; CHUNK].into_boxed_slice(),
        }
    }
}

fn normal(x: f32) -> f32 {
    if x.is_normal() { x } else { 0. }
}

/// # Safety
/// Both inputs must contain a readable float at this index.
unsafe fn input_frame(inputs: [*mut f32; 2], i: usize) -> [f64; 2] {
    // SAFETY: The caller checked the ports. LV2 does not guarantee alignment.
    inputs.map(|p| f64::from(normal(unsafe { p.add(i).read_unaligned() })))
}

impl Stereo {
    /// Maximum number of frames in one render callback. Additional delay
    /// or mixing scratch can be allocated once at instantiation.
    pub const CAPACITY: usize = CHUNK;

    /// Offer a read-only pass before rendering an oversized block. Supply
    /// the same planes as [`Self::render`]. A missing port skips both passes.
    ///
    /// # Safety
    /// Both connected inputs must hold `frames` readable floats for this call.
    pub unsafe fn scan(
        ports: [*mut f32; 4],
        frames: usize,
        scan: impl FnOnce(&mut dyn ExactSizeIterator<Item = [f64; 2]>),
    ) {
        if ports.iter().any(|p| p.is_null()) {
            return;
        }
        let mut input = (0..frames).map(|i| {
            // SAFETY: Both inputs span the complete block and neither output
            // has been written. Only sample values reach the callback.
            unsafe { input_frame([ports[0], ports[1]], i) }
        });
        scan(&mut input);
    }

    /// Port order is left in, right in, left out, right out. A missing port
    /// skips the block. Invalid and subnormal samples are replaced with zero.
    /// The callback receives the number of frames left after each chunk so a
    /// processor can preserve its ramp across a large host block.
    ///
    /// # Safety
    /// Connected ports must hold `frames` readable input or writable output
    /// samples for this call. Inputs can alias outputs at whole-plane boundaries.
    pub unsafe fn render(
        &mut self,
        ports: [*mut f32; 4],
        frames: usize,
        mut render: impl FnMut(&mut [f64], &mut [f64], usize),
    ) {
        if ports.iter().any(|p| p.is_null()) {
            return;
        }
        let [in_l, in_r, out_l, out_r] = ports;
        for start in (0..frames).step_by(CHUNK) {
            let count = CHUNK.min(frames - start);
            let left = &mut self.left[..count];
            let right = &mut self.right[..count];
            for (i, (l, r)) in left.iter_mut().zip(&mut *right).enumerate() {
                // SAFETY: Both inputs span this chunk. Read before either
                // output is touched, including crossed in-place connections.
                [*l, *r] = unsafe { input_frame([in_l, in_r], start + i) };
            }
            render(left, right, frames - start - count);
            for (i, (&l, &r)) in left.iter().zip(right.iter()).enumerate() {
                // SAFETY: Each destination spans the complete chunk.
                unsafe {
                    out_l.add(start + i).write_unaligned(normal(l as f32));
                    out_r.add(start + i).write_unaligned(normal(r as f32));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossed_audio_preserves_channels_and_block_tail_without_allocating() {
        let mut scratch = Stereo::default();
        let n = CHUNK * 2 + 1;
        let mut a = vec![0.25; n];
        let mut b = vec![-0.75; n];
        let l = a.as_mut_ptr();
        let r = b.as_mut_ptr();
        let mut seen = 0;
        let calls = allocation_counter::measure(|| {
            // SAFETY: Both full planes remain exclusively available here.
            unsafe {
                scratch.render([l, r, r, l], n, |left, right, tail| {
                    seen += left.len();
                    assert_eq!(seen + tail, n);
                    assert!(left.iter().all(|&x| x == 0.25));
                    assert!(right.iter().all(|&x| x == -0.75));
                });
            }
        });
        assert_eq!(calls.count_total, 0);
        assert_eq!(seen, n);
        assert!(a.iter().all(|&x| x == -0.75));
        assert!(b.iter().all(|&x| x == 0.25));
    }

    #[test]
    fn missing_ports_zero_frames_and_non_finite_audio() {
        let mut scratch = Stereo::default();
        let mut a = [f32::NAN, f32::from_bits(1)];
        let mut b = [f32::INFINITY, 0.5];
        let l = a.as_mut_ptr();
        let r = b.as_mut_ptr();
        // SAFETY: The connected ports have space for two frames.
        unsafe {
            Stereo::scan([l, r, std::ptr::null_mut(), r], 2, |_| panic!());
            Stereo::scan([l, r, l, r], 2, |input| {
                assert_eq!(input.len(), 2);
                assert_eq!(input.next(), Some([0., 0.]));
                assert_eq!(input.next(), Some([0., 0.5]));
                assert_eq!(input.next(), None);
            });
            scratch.render([l, r, std::ptr::null_mut(), r], 2, |_, _, _| panic!());
            scratch.render([l, r, l, r], 0, |_, _, _| panic!());
            scratch.render([l, r, l, r], 2, |left, right, _| {
                assert_eq!(left, [0., 0.]);
                assert_eq!(right, [0., 0.5]);
                left[0] = f64::MAX;
                right[0] = f64::NAN;
            });
        }
        assert_eq!(a, [0., 0.]);
        assert_eq!(b, [0., 0.5]);
    }
}
