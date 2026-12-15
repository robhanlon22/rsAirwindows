//! Memoryless transfer curves used in the individual and selectable console models.
pub(crate) fn cubic(x: f64) -> f64 {
    x * x.abs() * x.abs()
}

pub(crate) fn arcsine(x: f64) -> f64 {
    x.clamp(-1.0, 1.0).asin()
}

pub(crate) fn zero_channel(x: f64) -> f64 {
    let x = x.clamp(-1.4137166941154, 1.4137166941154);
    x / 2.0 * (2.8274333882308 - x.abs())
}

pub(crate) fn zero_buss(x: f64) -> f64 {
    let x = x.clamp(-2.8, 2.8);
    x * 2.0 / (3.0 - x.abs())
}

pub(crate) fn seven_channel(x: f64) -> f64 {
    let x = x.clamp(-1.097, 1.097);
    spiral(x) * 0.8 + x.sin() * 0.2
}

pub(crate) fn spiral(x: f64) -> f64 {
    let magnitude = if x == 0.0 { 1.0 } else { x.abs() };
    (x * x.abs()).sin() / magnitude
}

pub(crate) fn seven_buss(x: f64) -> f64 {
    let x = x.clamp(-1.0, 1.0);
    let magnitude = if x == 0.0 { 1.0 } else { x.abs() };
    (x * x.abs()).asin() / magnitude * 0.6180339887498949 + x.asin() * 0.381966011250105
}

/// The asymmetric fourth-power transfer used before transient compensation.
/// Keep 12 dB of headroom in the biased signal, as in ChannelX. The caller
/// handles zero gain before applying the inverse scale.
pub(crate) fn bias(sample: f64, gain: f64) -> f64 {
    let x = (sample * gain).clamp(-4.0, 4.0);
    (x * x * -0.166666666666666 * (x * x) + x) / gain
}

// The ninth-order expansion diverges under overload. Keep the channel's
// useful range and the bus's extra 6 dB of summing headroom.
pub(crate) fn bit_shift_channel(x: f64) -> f64 {
    let x = x.clamp(-4.0, 4.0);
    x + (x.powf(5.0) / 128.0 + x.powf(9.0) / 262144.0 - (x.powf(3.0) / 8.0 + x.powf(7.0) / 4096.0))
}

pub(crate) fn bit_shift_buss(x: f64) -> f64 {
    let x = x.clamp(-2.0, 2.0);
    x + (x.powf(3.0) / 4.0 + x.powf(5.0) / 8.0 + x.powf(7.0) / 16.0 + x.powf(9.0) / 32.0)
}

pub(crate) struct Tube {
    pub(crate) order: i32,
    pub(crate) attenuation: f64,
    gain: f64,
}

impl Tube {
    pub(crate) fn new(control: f32, steps: f64) -> Self {
        let order = (steps * (1.0 - f64::from(control)) + 1.0) as i32;
        Self {
            order,
            attenuation: 1.0 / f64::from(order + 1),
            gain: 1.0 + 1.0 / f64::from(order),
        }
    }

    pub(crate) fn saturate(&self, x: f64) -> f64 {
        let mut power = x;
        for _ in 0..self.order {
            power *= x;
        }
        if self.order % 2 == 1 && x != 0.0 {
            power = power / x * x.abs();
        }
        (x - power * self.attenuation) * self.gain
    }
}

pub(crate) struct Density {
    drive: f64,
    blend: f64,
}

impl Density {
    pub(crate) fn new(control: f64) -> Self {
        let amount = control * 5.0 - 1.0;
        let mut blend = amount.abs();
        while blend > 1.0 {
            blend -= 1.0;
        }
        Self {
            drive: amount * amount.abs(),
            blend,
        }
    }

    pub(crate) fn process(&self, mut x: f64) -> f64 {
        use crate::clip::SINE_LIMIT;
        let mut count = self.drive;
        while count > 1.0 {
            let magnitude = (x.abs() * SINE_LIMIT).min(SINE_LIMIT).sin();
            x = if x > 0.0 { magnitude } else { -magnitude };
            count -= 1.0;
        }
        let angle = (x.abs() * SINE_LIMIT).min(SINE_LIMIT);
        let rectified = if self.drive > 0.0 {
            angle.sin()
        } else {
            1.0 - angle.cos()
        };
        let dry = x * (1.0 - self.blend);
        if x > 0.0 {
            dry + rectified * self.blend
        } else {
            dry - rectified * self.blend
        }
    }
}

fn stage(x: f64, amount: f64) -> f64 {
    let factor = x.abs() * amount;
    (x - x * factor * factor) * (1.0 + amount)
}

pub(crate) fn drive_curve(mut x: f64, mut drive: f64) -> f64 {
    x = x.clamp(-1.0, 1.0);
    while drive > 0.6 {
        drive -= 0.6;
        x = stage(x, 0.6);
    }
    stage(x, drive)
}
