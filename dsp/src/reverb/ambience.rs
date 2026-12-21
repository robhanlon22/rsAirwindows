//! The 488 stereo tap pairs shared by BrightAmbience2 and BrightAmbience3.
//! Each processor owns its clock, sample precision, feedback and gain.

mod taps;

use crate::{delay::History, math};
use taps::TAPS;

pub type Delay<T> = History<[T; 2], 32_768>;

/// Consecutive stereo taps selected by the Start and Length controls.
#[derive(Debug, Clone, Copy)]
pub struct Cluster(&'static [[u16; 2]]);

impl PartialEq for Cluster {
    fn eq(&self, other: &Self) -> bool {
        // Every cluster is a slice of the same static tap table.
        std::ptr::eq(self.0, other.0)
    }
}

impl Cluster {
    /// Slide the entire cluster earlier if its end would run past the table.
    pub fn new(start: usize, length: usize) -> Self {
        let length = length.clamp(1, TAPS.len());
        let start = start.min(TAPS.len() - length);
        Self(&TAPS[start..start + length])
    }

    pub fn count(&self) -> usize {
        self.0.len()
    }

    // Each tap stays in its original order within each sum. The
    // table bound below lets the power-of-two ring fold both indices
    // without a redundant bounds check on every reflection.
    #[inline]
    fn add<T: Copy + Default + Into<f64>>(sum: &mut [f64; 2], delay: &Delay<T>, [l, r]: [u16; 2]) {
        sum[0] += delay.at(usize::from(l) % 32_768)[0].into();
        sum[1] += delay.at(usize::from(r) % 32_768)[1].into();
    }

    #[inline]
    fn read<T: Copy + Default + Into<f64>>(&self, delay: &Delay<T>, divisor: f64) -> [f64; 2] {
        let mut sum = [0.; 2];
        for &tap in self.0 {
            Self::add(&mut sum, delay, tap);
        }
        sum.map(|x| x / divisor)
    }
}

const _: () = {
    let mut i = 0;
    while i < TAPS.len() {
        assert!(TAPS[i][0] < 32_768 && TAPS[i][1] < 32_768);
        i += 1;
    }
};

/// Return the same taps to the feedback loop and wet output. Both
/// branches share the design clock through the last feedback stage.
pub fn reflect<T: Copy + Default + Into<f64>>(
    delay: &mut Delay<T>,
    frame: [T; 2],
    [(a, scale_a), (b, scale_b)]: [(Cluster, f64); 2],
    fraction: f64,
) -> [f64; 2] {
    delay.push(frame);
    if fraction == 0. {
        return a.read(delay, scale_a);
    }
    // Advance both serial sums in parallel during a fade. A length
    // edit with unchanged start shares its entire common prefix.
    let common = a.count().min(b.count());
    let (left, tail_a) = a.0.split_at(common);
    let (right, tail_b) = b.0.split_at(common);
    let mut first = [0.; 2];
    let mut second = [0.; 2];
    if std::ptr::eq(left, right) {
        for &tap in left {
            Cluster::add(&mut first, delay, tap);
        }
        second = first;
    } else {
        for (&x, &y) in left.iter().zip(right) {
            Cluster::add(&mut first, delay, x);
            Cluster::add(&mut second, delay, y);
        }
    }
    for &tap in tail_a {
        Cluster::add(&mut first, delay, tap);
    }
    for &tap in tail_b {
        Cluster::add(&mut second, delay, tap);
    }
    math::mix(
        first.map(|x| x / scale_a),
        second.map(|x| x / scale_b),
        fraction,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_settings_keep_the_cluster_width_and_the_last_pair() {
        let cluster = Cluster::new(488, 481);
        assert_eq!(cluster.count(), 481);
        assert_eq!(cluster.0[0], [67, 71]);
        assert_eq!(cluster.0[480], [32537, 32533]);
        assert_eq!(Cluster::new(488, 488).0, &TAPS);
    }

    #[test]
    fn moving_clusters_preserve_separate_summation_order() {
        let mut line = Delay::<f64>::default();
        for i in 0..32800 {
            line.push([(f64::from(i) * 0.13).cos(), (f64::from(i) * 0.69).sin()]);
        }
        for (start, length) in [(5, 481), (5, 11), (67, 34), (10, 478)] {
            let a = Cluster::new(5, 249);
            let b = Cluster::new(start, length);
            let mixed = reflect(&mut line, [0.; 2], [(a, 2.3), (b, 1.9)], 0.321);
            let reference = math::mix(a.read(&line, 2.3), b.read(&line, 1.9), 0.321);
            assert_eq!(mixed.map(f64::to_bits), reference.map(f64::to_bits));
        }
    }

    #[test]
    fn one_click_returns_at_different_offsets_for_each_channel() {
        let mut history = Delay::<f32>::default();
        let cluster = Cluster::new(1, 1);
        for frame in 0..=32775 {
            let input = if frame % 32768 == 0 {
                [1., -0.5]
            } else {
                [0.; 2]
            };
            history.push(input);
            let result = cluster.read(&history, 1.);
            let expected = match frame % 32768 {
                5 => [1., 0.],
                7 => [0., -0.5],
                _ => [0.; 2],
            };
            assert_eq!(result, expected);
        }
    }
}
