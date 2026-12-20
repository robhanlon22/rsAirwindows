//! PowerSag2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, ramp};

airwindows_dsp::plugin!(stereo, ramp::Continuous<State, 2, 0b10>, metadata::METADATA);

const SPAN: usize = 16_384;
const GROUP: usize = 8;
const BLOCKS: usize = SPAN / GROUP;
const START: usize = 2 * BLOCKS;
type Frame = [f64; 2];

fn add([l, r]: Frame, [x, y]: Frame) -> Frame {
    [l + x, r + y]
}

/// Store a tree of complete groups followed by the raw magnitudes. Queries
/// rebuild partial groups in the same binary order as a full tree. A loud
/// sample leaving the window cannot erase a quieter one through cancellation.
struct Levels {
    sums: Box<[Frame]>,
    next: usize,
}

impl Default for Levels {
    fn default() -> Self {
        Self {
            sums: vec![[0.; 2]; START + SPAN].into_boxed_slice(),
            next: 0,
        }
    }
}

impl Levels {
    fn reset(&mut self) {
        self.next = 0;
        self.sums.fill([0.; 2]);
    }

    #[inline]
    fn push(&mut self, frame: Frame) {
        let slot = self.next;
        self.sums[START + slot] = frame.map(f64::abs);
        self.next = (slot + 1) % SPAN;
        // Recent ranges end at the write head. They only consume this
        // group as a whole once the last slot has been filled.
        if !self.next.is_multiple_of(GROUP) {
            return;
        }
        let mut node = BLOCKS + slot / GROUP;
        self.sums[node] = self.partial(slot / GROUP, GROUP);
        while node > 1 {
            node /= 2;
            self.sums[node] = add(self.sums[node * 2], self.sums[node * 2 + 1]);
        }
    }

    #[inline]
    fn partial(&self, index: usize, stride: usize) -> Frame {
        let x = &self.sums[START + index * stride..];
        if stride == 1 {
            return x[0];
        }
        let a = add(x[0], x[1]);
        if stride == 2 {
            return a;
        }
        let b = add(a, add(x[2], x[3]));
        if stride == 4 {
            return b;
        }
        add(b, add(add(x[4], x[5]), add(x[6], x[7])))
    }

    // Take whole subtrees wherever they fit. Consume at most two
    // unpaired nodes per level of the tree, including across a wrap.
    #[inline(always)]
    fn range(&self, start: usize, end: usize) -> Frame {
        let mut lo = start;
        let mut hi = end;
        let mut sum = [0.; 2];
        for stride in [1, 2, 4] {
            if lo == hi {
                return sum;
            }
            if !lo.is_multiple_of(2) {
                sum = add(sum, self.partial(lo, stride));
                lo += 1;
            }
            if !hi.is_multiple_of(2) {
                hi -= 1;
                sum = add(sum, self.partial(hi, stride));
            }
            lo /= 2;
            hi /= 2;
        }
        lo += BLOCKS;
        hi += BLOCKS;
        while lo < hi {
            if !lo.is_multiple_of(2) {
                sum = add(sum, self.sums[lo]);
                lo += 1;
            }
            if !hi.is_multiple_of(2) {
                hi -= 1;
                sum = add(sum, self.sums[hi]);
            }
            lo /= 2;
            hi /= 2;
        }
        sum
    }

    #[inline(always)]
    fn recent(&self, count: usize) -> Frame {
        if count == SPAN {
            if self.next.is_multiple_of(GROUP) {
                return self.sums[1];
            }
            // Only the whole-window fast path includes both sides of
            // a partially replaced group. Rebuild just its ancestors.
            let index = self.next / GROUP;
            let mut node = BLOCKS + index;
            let mut sum = self.partial(index, GROUP);
            while node > 1 {
                let sibling = self.sums[node ^ 1];
                sum = if node.is_multiple_of(2) {
                    add(sum, sibling)
                } else {
                    add(sibling, sum)
                };
                node /= 2;
            }
            sum
        } else if count <= self.next {
            self.range(self.next - count, self.next)
        } else {
            add(
                self.range(SPAN + self.next - count, SPAN),
                self.range(0, self.next),
            )
        }
    }
}

#[derive(Default)]
struct State {
    levels: Levels,
    clock: airwindows_dsp::resample::WetClock,
    range: ramp::Crossfade<usize>,
    level: Option<Frame>,
    alternate: Option<(Frame, f64)>,
    noise: noise::Stereo,
}

fn sag(x: f64, level: f64, wet: f64) -> f64 {
    let burst = x * level;
    let gain = (x / if burst == 0.0 { 1.0 } else { burst }).clamp(0.0, 1.0);
    let difference = x - x * gain;
    let dry = if wet < 0.0 { x * (wet + 1.0) } else { x };
    dry - difference * wet
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.levels.reset();
        self.clock = Default::default();
        self.range = Default::default();
        self.level = None;
        self.alternate = None;
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [range, mix] = params.map(f64::from);
        let delay = (range.powf(4.0) * (SPAN - 1) as f64) as usize + 1;
        let wet = mix * 2.0 - 1.0;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            if let Some(demand) = self.clock.input(input.map(f64::abs), rate) {
                self.levels.push(demand);
                // The original nonlinear transfer can step by 0.053
                // even between the four- and five-tap settings. Share
                // history, then fade complete responses at the supply rate.
                let (a, b, mix) = self.range.advance(delay, 44100.);
                let read = |width: usize| {
                    let scale = (width as f64).sqrt();
                    self.levels
                        .recent(width)
                        .map(|x| x.min(width as f64) / scale)
                };
                self.level = Some(read(a));
                self.alternate = (a != b).then(|| (read(b), math::smoothstep(mix)));
            }
            let apply = |level: Frame| std::array::from_fn(|ch| sag(input[ch], level[ch], wet));
            let mut frame = apply(self.level.unwrap_or([1.; 2]));
            if let Some((other, mix)) = self.alternate {
                frame = math::mix(frame, apply(other), mix);
            }
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_window_keeps_pairwise_rounding_inside_a_partial_group() {
        fn pairwise(samples: &[Frame]) -> Frame {
            if samples.len() == 1 {
                return samples[0];
            }
            let (left, right) = samples.split_at(samples.len() / 2);
            add(pairwise(left), pairwise(right))
        }

        let mut levels = Levels::default();
        let mut samples = vec![[0.; 2]; SPAN];
        for i in 0..2 * SPAN {
            let frame = [
                if i % 997 == 0 { 1e16 } else { 1. },
                (i as f64 * 0.73).sin().abs(),
            ];
            samples[i % SPAN] = frame;
            levels.push(frame);
            if i >= SPAN && i % (SPAN / 4 + GROUP) < GROUP {
                assert_eq!(levels.recent(SPAN), pairwise(&samples), "write {i}");
            }
        }
    }

    #[test]
    fn every_range_matches_a_direct_sum_before_and_after_wrap() {
        let mut levels = Levels::default();
        let mut audio = Vec::new();
        for end in [105, SPAN, SPAN + 1, SPAN + 11_003, 2 * SPAN] {
            for i in audio.len()..end {
                let frame = [(i % 17) as f64 * 0.25, -((i % 5) as f64) * 0.125];
                audio.push(frame);
                levels.push(frame);
            }
            let mut expected = [0.; 2];
            for width in 1..=SPAN {
                if width <= audio.len() {
                    expected = add(expected, audio[end - width].map(f64::abs));
                }
                assert_eq!(levels.recent(width), expected, "end {end} width {width}");
            }
        }
        levels.reset();
        assert_eq!(levels.recent(SPAN), [0.; 2]);
    }
}
