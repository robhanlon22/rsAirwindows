//! The 488 stereo tap pairs shared by BrightAmbience2 and BrightAmbience3.
//! Each processor owns its clock, sample precision, feedback and gain.

mod taps;

use crate::{delay::History, math, resample::WetClock};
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

    /// Read both ends of a transition from the same write cursor.
    #[inline]
    fn read<T: Copy + Default + Into<f64>>(
        &self,
        delay: &Delay<T>,
        divisor: f64,
        advance: usize,
    ) -> [f64; 2] {
        let mut sum = [0.; 2];
        for &[l, r] in self.0 {
            sum[0] += delay.at(usize::from(l).saturating_sub(advance))[0].into();
            sum[1] += delay.at(usize::from(r).saturating_sub(advance))[1].into();
        }
        sum.map(|x| x / divisor)
    }
}

/// Record once and compute the actual feedback and the aligned wet return
/// from that same history. Moving the feedback taps would retune the room.
pub fn reflect<T: Copy + Default + Into<f64>>(
    delay: &mut Delay<T>,
    frame: [T; 2],
    clock: &mut WetClock,
    [(a, scale_a), (b, scale_b)]: [(Cluster, f64); 2],
    fraction: f64,
) -> [f64; 2] {
    delay.push(frame);
    let read = |advance| {
        let first = a.read(delay, scale_a, advance);
        if fraction == 0. {
            first
        } else {
            math::mix(first, b.read(delay, scale_b, advance), fraction)
        }
    };
    let echoes = read(0);
    let advance = clock.lookahead();
    clock.push(if advance == 0 { echoes } else { read(advance) });
    echoes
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
            let result = cluster.read(&history, 1., 0);
            let expected = match frame % 32768 {
                5 => [1., 0.],
                7 => [0., -0.5],
                _ => [0.; 2],
            };
            assert_eq!(result, expected);
        }
    }
}
