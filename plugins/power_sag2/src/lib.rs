//! PowerSag2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, buffer, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PowerSag2",
    "rspsah",
    &[
        Parameter::new("Range", 0.3),
        Parameter::new("Inv/Wet", 0.5).linear(-1.0, 1.0),
    ],
);

#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    control_l: f64,
    control_r: f64,
    cursor: usize,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            d_l: buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 16386),
            d_r: buffer(old.map(|s| &mut s.d_r), 0.0, 16386),
            control_l: 0.0,
            control_r: 0.0,
            cursor: 0,
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_range, control_inv_wet] = params;
        let depth = f64::powf(f64::from(control_range), 4.0);
        let offset: i32 = (depth * 16383.0) as i32 + 1;
        let wet = f64::from(control_inv_wet) * 2.0 - 1.0;

        let delay = offset as usize;
        for (l, r) in left.iter_mut().zip(right) {
            let [x, y] = self.noise.input(*l, *r);
            let a = sag(
                x,
                &mut self.d_l,
                &mut self.control_l,
                self.cursor,
                delay,
                wet,
            );
            let b = sag(
                y,
                &mut self.d_r,
                &mut self.control_r,
                self.cursor,
                delay,
                wet,
            );
            self.cursor = self.cursor.checked_sub(1).unwrap_or(SPAN);
            [*l, *r] = self.noise.output([a, b], precision);
        }
    }
}
const SPAN: usize = 16384;
fn sag(
    x: f64,
    history: &mut [f64],
    control: &mut f64,
    cursor: usize,
    delay: usize,
    wet: f64,
) -> f64 {
    let read = cursor + delay;
    let read = if read > SPAN { read - SPAN } else { read };
    history[cursor] = x.abs();
    *control += history[cursor];
    *control -= history[read];
    *control = control.clamp(0.0, delay as f64);
    let burst = x * (*control / (delay as f64).sqrt());
    let gain = (x / if burst == 0.0 { 1.0 } else { burst }).clamp(0.0, 1.0);
    let difference = x - x * gain;
    let dry = if wet < 0.0 { x * (wet + 1.0) } else { x };
    dry - difference * wet
}
