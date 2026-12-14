//! Pafnuty controls and Chebyshev polynomials, with DC terms omitted.
pub(crate) struct Harmonics<const N: usize> {
    levels: [f64; N],
    amount: f64,
}

fn weight(control: f32, scale: f64) -> f64 {
    let x = (f64::from(control) * 2.0 - 1.0) * scale;
    x * x.abs()
}

impl<const N: usize> Harmonics<N> {
    pub(crate) fn new(params: &[f32]) -> Self {
        const SCALE: [f64; 12] = [
            1.0, -0.6, -0.6, 0.45, 0.45, -0.38, -0.38, 0.35, 0.35, -0.32, -0.32, 0.3,
        ];
        let levels = std::array::from_fn(|i| weight(params[i], SCALE[i]));
        Self {
            levels,
            amount: weight(params[N], 1.0),
        }
    }

    pub(crate) fn process(&self, dry: f64) -> f64 {
        // Only the harmonic generator is bounded. The dry path retains overloads.
        let x = dry.clamp(-1.0, 1.0);
        let mut powers = [0.0; 14];
        powers[1] = x;
        let mut sum = 0.0;
        for (i, &level) in self.levels.iter().enumerate() {
            let order = i + 2;
            powers[order] = powers[order - 1] * x;
            if level == 0.0 {
                continue;
            }
            let term = match order {
                2 => 2.0 * powers[2],
                3 => 4.0 * powers[3] - 3.0 * powers[1],
                4 => 8.0 * powers[4] - 8.0 * powers[2],
                5 => 16.0 * powers[5] - 20.0 * powers[3] + 5.0 * powers[1],
                6 => 32.0 * powers[6] - 48.0 * powers[4] + 18.0 * powers[2],
                7 => 64.0 * powers[7] - 112.0 * powers[5] + 56.0 * powers[3] - 7.0 * powers[1],
                8 => 128.0 * powers[8] - 256.0 * powers[6] + 160.0 * powers[4] - 32.0 * powers[2],
                9 => {
                    256.0 * powers[9] - 576.0 * powers[7] + 432.0 * powers[5] - 120.0 * powers[3]
                        + 9.0 * powers[1]
                }
                10 => {
                    512.0 * powers[10] - 1280.0 * powers[8] + 1120.0 * powers[6] - 400.0 * powers[4]
                        + 50.0 * powers[2]
                }
                11 => {
                    1024.0 * powers[11] - 2816.0 * powers[9] + 2816.0 * powers[7]
                        - 1232.0 * powers[5]
                        + 220.0 * powers[3]
                        - 11.0 * powers[1]
                }
                12 => {
                    2048.0 * powers[12] - 6144.0 * powers[10] + 6912.0 * powers[8]
                        - 3584.0 * powers[6]
                        + 840.0 * powers[4]
                        - 72.0 * powers[2]
                }
                13 => {
                    4096.0 * powers[13] - 13312.0 * powers[11] + 16640.0 * powers[9]
                        - 9984.0 * powers[7]
                        + 2912.0 * powers[5]
                        - 364.0 * powers[3]
                        + 13.0 * powers[1]
                }
                _ => unreachable!(),
            };
            sum += term * level;
        }
        dry + sum * self.amount
    }
}
