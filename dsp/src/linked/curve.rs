use super::Dynamics;

#[derive(Debug, Default)]
pub struct Curve(Follower<1>);

#[derive(Debug)]
pub struct Follower<const MAX_GAIN: u8>(f64);
impl<const MAX_GAIN: u8> Default for Follower<MAX_GAIN> {
    fn default() -> Self {
        const { assert!(MAX_GAIN > 0) };
        Self(f64::from(MAX_GAIN))
    }
}

/// Signed gain update for a single sample after gain staging. At a
/// magnitude above 0.25 the angle jumps to four radians, reducing gain.
pub fn gain_delta(x: f64) -> f64 {
    let magnitude = (x * 4.0).abs();
    let angle = if magnitude > 1.0 { 4.0 } else { magnitude };
    angle.sin() * x.powf(4.0)
}

impl<const MAX_GAIN: u8> Follower<MAX_GAIN> {
    pub fn apply<const N: usize>(&mut self, dry: [f64; N]) -> [f64; N] {
        let gain = self.0.clamp(0.0078125, f64::from(MAX_GAIN));
        let frame = dry.map(|x| x * 0.5 * gain);
        self.0 = frame.into_iter().fold(gain, |g, x| g + gain_delta(x));
        frame.map(|x| x * 2.0)
    }
}

impl Dynamics<0> for Curve {
    type Settings = ();
    fn prepare<const N: usize>(&mut self, _: f64, _: &[f32; 0]) {}
    fn process<const N: usize>(&mut self, dry: [f64; N], (): &()) -> [f64; N] {
        self.0.apply(dry)
    }
}
