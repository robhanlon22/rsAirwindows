//! Supply sag and thickness shaping shared by PowerSag and Logical4.
pub(crate) fn apply<const SPAN: usize>(
    x: f64,
    history: &mut [f64],
    control: &mut f64,
    cursor: usize,
    delay: usize,
    intensity: f64,
) -> f64 {
    let level = x.abs() * intensity;
    history[cursor] = level;
    history[cursor + SPAN] = level;
    *control += level / delay as f64;
    *control -= history[cursor + delay] / delay as f64;
    *control -= 1e-6;
    let gain = if *control > 1.0 {
        (1.0 - (*control - 1.0)).max(0.5)
    } else {
        1.0
    };
    *control = control.clamp(0.0, 1.0);
    color(x, (1.0 - *control) * 2.0 - 1.0) * gain
}
fn color(x: f64, thickness: f64) -> f64 {
    let level = x.abs().min(crate::clip::SINE_LIMIT);
    let bridge = if thickness > 0.0 {
        level.sin()
    } else {
        1.0 - level.cos()
    };
    let wet = thickness.abs();
    if x > 0.0 {
        x * (1.0 - wet) + bridge * wet
    } else {
        x * (1.0 - wet) - bridge * wet
    }
}
