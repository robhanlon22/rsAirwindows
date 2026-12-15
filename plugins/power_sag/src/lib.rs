//! PowerSag · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, buffer, noise, sag};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PowerSag",
    "rspsag",
    &[Parameter::new("Depth", 0.0), Parameter::new("Speed", 0.3)],
);

#[derive(Debug)]
struct State {
    noise: noise::Stereo,
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    control_l: f64,
    control_r: f64,
    cursor: usize,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            noise: noise::Stereo::default(),
            d_l: buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 9000),
            d_r: buffer(old.map(|s| &mut s.d_r), 0.0, 9000),
            control_l: 0.0,
            control_r: 0.0,
            cursor: 0,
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
        let &[control_depth, control_speed] = params;
        let intensity = f64::powf(f64::from(control_depth), 5.0) * 80.0;
        let depth_a = f64::powf(f64::from(control_speed), 2.0);
        let offset_a: i32 = (depth_a * 3900.0) as i32 + 1;

        for (l, r) in left.iter_mut().zip(right) {
            let [x, y] = self.noise.input(*l, *r);
            let a = sag::apply::<SPAN>(
                x,
                &mut self.d_l,
                &mut self.control_l,
                self.cursor,
                offset_a as usize,
                intensity,
            );
            let b = sag::apply::<SPAN>(
                y,
                &mut self.d_r,
                &mut self.control_r,
                self.cursor,
                offset_a as usize,
                intensity,
            );
            self.cursor = self.cursor.checked_sub(1).unwrap_or(SPAN);
            [*l, *r] = self.noise.output([a, b], precision);
        }
    }
}
const SPAN: usize = 4000;
