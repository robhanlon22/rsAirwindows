use super::Dynamics;

pub(crate) type Curve = Follower<1>;
pub(crate) type Recurve = Follower<2>;

pub(crate) struct Follower<const MAX_GAIN: u8>(f64);
impl<const MAX_GAIN: u8> Default for Follower<MAX_GAIN> {
    fn default() -> Self {
        Self(f64::from(MAX_GAIN))
    }
}

fn gain_delta(x: f64) -> f64 {
    let magnitude = (x * 4.0).abs();
    let angle = if magnitude > 1.0 { 4.0 } else { magnitude };
    angle.sin() * x.powf(4.0)
}
impl<const MAX_GAIN: u8> Dynamics<0> for Follower<MAX_GAIN> {
    type Settings = ();
    fn prepare<const N: usize>(&mut self, _: f64, _: &[f32; 0]) {}
    fn process<const N: usize>(&mut self, dry: [f64; N], _: &()) -> [f64; N] {
        let gain = self.0.clamp(0.0078125, f64::from(MAX_GAIN));
        let frame = dry.map(|x| x * 0.5 * gain);
        self.0 = frame.into_iter().fold(gain, |g, x| g + gain_delta(x));
        frame.map(|x| {
            if MAX_GAIN == 2 {
                (x * 2.0).clamp(-0.9999, 0.9999)
            } else {
                x * 2.0
            }
        })
    }
}
