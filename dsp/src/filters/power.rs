//! Split a fitted inverse power response into two stable biquads at setup.
use super::Coefficients;

// Spectral factorization. Split D into (1+a*x+b*x²)(1+c*x+d*x²).
// Eliminating a and c gives this cubic for b+d. The largest real
// root pairs complex conjugates. Choose positive damping in each
// corresponding transfer function to put both poles inside the disk.
pub(crate) fn factor([u, v, w, t]: [f64; 4]) -> [[f64; 2]; 2] {
    let offset = v / 3.;
    let p = (u * w - 4. * t) / 3. - offset * offset;
    let q = (4. * v * t - u * u * t - w * w) * 0.5 + offset * (1.5 * p + 0.5 * offset * offset);
    let disc = q * q + p * p * p;
    let sum = offset
        + if disc > 0. {
            let root = disc.sqrt();
            (-q + root).cbrt() + (-q - root).cbrt()
        } else {
            let radius = (-p).sqrt();
            2. * radius * ((-q / radius.powi(3)).clamp(-1., 1.).acos() / 3.).cos()
        };
    let b = 0.5 * (sum + (sum * sum - 4. * t).max(0.).sqrt());
    let d = t / b;
    let difference = (u * u + 4. * (sum - v))
        .max(0.)
        .sqrt()
        .copysign(u * sum - 2. * w);
    [[(u + difference) * 0.5, b], [(u - difference) * 0.5, d]]
}

pub(crate) fn section(k: f64, a: f64, b: f64, zero: f64) -> Coefficients {
    if b == 0. {
        // Within a few ulps of 44.1 kHz, subtraction in the last
        // factor can round its vanishing slope to either side of zero.
        // Cancel the common Nyquist zero and pole before the square root.
        if a <= 0. {
            return Coefficients {
                feedforward: [1., 0., 0.],
                feedback: [0.; 2],
            };
        }
        let pole = a.sqrt();
        let gain = k / (k + pole);
        return Coefficients {
            feedforward: [gain, gain, 0.],
            feedback: [(k - pole) / (k + pole), 0.],
        };
    }
    let radius = b.sqrt();
    let damping = k * (a + 2. * radius).sqrt();
    let x = k * k;
    let norm = 1. / (x + damping + radius);
    let edge = (x + zero) * norm;
    Coefficients {
        feedforward: [edge, 2. * (x - zero) * norm, edge],
        feedback: [2. * (x - radius) * norm, (x - damping + radius) * norm],
    }
}
