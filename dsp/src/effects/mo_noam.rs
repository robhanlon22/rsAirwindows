//! MoNoam · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&[
    "Bypass", "Mono", "MonoR", "MonoL", "Side", "SideM", "SideR", "SideL",
]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "MoNoam",
    "rsmnom",
    &[Parameter::new("Monotor", 0.0).menu(MODES)],
);

const K_BYPASS: i32 = 0;
const K_MONO: i32 = 1;
const K_MONOR: i32 = 2;
const K_MONOL: i32 = 3;
const K_SIDE: i32 = 4;
const K_SIDEM: i32 = 5;
const K_SIDER: i32 = 6;
const K_SIDEL: i32 = 7;
#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_monotor] = params;
        let processing = MODES.index(control_monotor) as i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut mid: f64 = input_sample_l + input_sample_r;
            let mut side: f64 = input_sample_l - input_sample_r;
            if processing == K_MONO || processing == K_MONOR || processing == K_MONOL {
                side = 0.0;
            }
            if processing == K_SIDE
                || processing == K_SIDEM
                || processing == K_SIDER
                || processing == K_SIDEL
            {
                mid = 0.0;
            }
            input_sample_l = (mid + side) / 2.0;
            input_sample_r = (mid - side) / 2.0;
            if processing == K_SIDEM || processing == K_SIDER || processing == K_SIDEL {
                input_sample_l = -input_sample_l;
            }
            if processing == K_MONOR || processing == K_SIDER {
                input_sample_l = 0.0;
            }
            if processing == K_MONOL || processing == K_SIDEL {
                input_sample_r = 0.0;
            }
            if processing == K_BYPASS {
                input_sample_l = *left_sample;
                input_sample_r = *right_sample;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
