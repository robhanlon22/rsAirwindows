//! The 488 stereo tap pairs shared by BrightAmbience2 and BrightAmbience3.
//! Each processor owns its clock, sample precision, feedback and gain.

mod taps;

use crate::delay::History;
use taps::TAPS;

pub type Delay<T> = History<[T; 2], 32_768>;

/// Consecutive stereo taps selected by the Start and Length controls.
#[derive(Debug)]
pub struct Cluster(&'static [[u16; 2]]);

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

    /// Record one stereo frame and accumulate taps in the original order.
    #[inline]
    pub fn reflect<T: Copy + Default + Into<f64>>(
        &self,
        delay: &mut Delay<T>,
        frame: [T; 2],
    ) -> [f64; 2] {
        delay.push(frame);
        let mut sum = [0.; 2];
        for &[l, r] in self.0 {
            sum[0] += delay.at(usize::from(l))[0].into();
            sum[1] += delay.at(usize::from(r))[1].into();
        }
        sum
    }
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
            let result = cluster.reflect(&mut history, input);
            let expected = match frame % 32768 {
                5 => [1., 0.],
                7 => [0., -0.5],
                _ => [0.; 2],
            };
            assert_eq!(result, expected);
        }
    }
}
