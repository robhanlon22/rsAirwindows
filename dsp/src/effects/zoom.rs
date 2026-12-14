//! Zoom · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Zoom", "rszoom", &[Parameter::new("Zoom", 0.5)]);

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
        let &[control_zoom] = params;
        let mut zoom = f64::from(control_zoom) * 2.0 - 1.0;
        let zoom_stages = f64::abs(zoom) * 4.0 + 1.0;
        {
            let mut count: i32 = 0;
            while f64::from(count) < f64::sqrt(zoom_stages) {
                zoom *= f64::abs(zoom);
                count += 1;
            }
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            {
                let mut count: i32 = 0;
                while f64::from(count) < zoom_stages {
                    if zoom > 0.0 {
                        let mut closer: f64 = input_sample_l * 1.57079633;
                        closer = closer.clamp(-1.57079633, 1.57079633);
                        input_sample_l = input_sample_l * (1.0 - zoom) + f64::sin(closer) * zoom;
                        closer = input_sample_r * 1.57079633;
                        closer = closer.clamp(-1.57079633, 1.57079633);
                        input_sample_r = input_sample_r * (1.0 - zoom) + f64::sin(closer) * zoom;
                    }
                    if zoom < 0.0 {
                        let mut farther = f64::abs(input_sample_l) * 1.57079633;
                        if farther > 1.57079633 {
                            farther = 1.0;
                        } else {
                            farther = 1.0 - f64::cos(farther);
                        }
                        if input_sample_l > 0.0 {
                            input_sample_l =
                                input_sample_l * (1.0 + zoom) - farther * zoom * 1.57079633;
                        }
                        if input_sample_l < 0.0 {
                            input_sample_l =
                                input_sample_l * (1.0 + zoom) + farther * zoom * 1.57079633;
                        }
                        farther = f64::abs(input_sample_r) * 1.57079633;
                        if farther > 1.57079633 {
                            farther = 1.0;
                        } else {
                            farther = 1.0 - f64::cos(farther);
                        }
                        if input_sample_r > 0.0 {
                            input_sample_r =
                                input_sample_r * (1.0 + zoom) - farther * zoom * 1.57079633;
                        }
                        if input_sample_r < 0.0 {
                            input_sample_r =
                                input_sample_r * (1.0 + zoom) + farther * zoom * 1.57079633;
                        }
                    }
                    count += 1;
                }
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
