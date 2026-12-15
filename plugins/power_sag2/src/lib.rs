//! PowerSag2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PowerSag2",
    "rspsah",
    &[
        Parameter::new("Range", 0.3),
        Parameter::new("Inv/Wet", 0.5).linear(-1.0, 1.0),
    ],
);

const SPAN: usize = 16384;
type Frame = [f64; 2];

struct State {
    history: Box<[Frame]>,
    control: Frame,
    cursor: usize,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            history: vec![[0.0; 2]; SPAN + 1].into_boxed_slice(),
            control: [0.0; 2],
            cursor: 0,
            noise: Default::default(),
        }
    }
}

impl State {
    fn follow(&mut self, input: Frame, delay: usize) {
        // Both endpoints are live. A full-span read at zero reaches
        // the far endpoint, whereas at other slots it reads this write.
        let read = self.cursor + delay;
        let read = if read > SPAN { read - SPAN } else { read };
        let level = input.map(f64::abs);
        self.history[self.cursor] = level;
        for (ch, value) in level.into_iter().enumerate() {
            let sum = self.control[ch] + value - self.history[read][ch];
            self.control[ch] = sum.clamp(0.0, delay as f64);
        }
        self.cursor = self.cursor.checked_sub(1).unwrap_or(SPAN);
    }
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
        self.history.fill([0.0; 2]);
        self.control = [0.0; 2];
        self.cursor = 0;
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [range, mix] = params.map(f64::from);
        let delay = (range.powf(4.0) * 16383.0) as usize + 1;
        let scale = (delay as f64).sqrt();
        let wet = mix * 2.0 - 1.0;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            self.follow(input, delay);
            let frame = std::array::from_fn(|ch| sag(input[ch], self.control[ch] / scale, wet));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SPAN, State};
    #[test]
    fn a_full_span_delay_keeps_the_two_endpoints_distinct() {
        let mut state = State::default();
        state.follow([0.75, -0.25], SPAN);
        assert_eq!(state.control, [0.75, 0.25]);
        state.follow([-0.125, 1.0], SPAN);
        assert_eq!(state.control, [0.75, 0.25]);
        assert_eq!(state.history[0], [0.75, 0.25]);
        assert_eq!(state.history[SPAN], [0.125, 1.0]);
    }
}
