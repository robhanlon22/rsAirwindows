//! Cable lengths are channel counts. MixMaster uses eight pairs per cable.
use super::SLOTS;

/// Number of modulation jacks on a Consolidated panel.
pub const CABLES: usize = 10;
/// Maximum number of polyphonic channels per Rack cable.
pub const CHANNELS: usize = 16;
const PAIRS: usize = CHANNELS / 2;

/// A Rack cable. Disconnected ports have zero channels.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct Port {
    /// Active channels, capped at [CHANNELS] when reading.
    pub channels: u32,
    /// Voltages in channel order.
    pub voltages: [f32; CHANNELS],
}
impl Port {
    fn len(&self) -> usize {
        (self.channels as usize).min(CHANNELS)
    }
    /// Missing or non-finite inputs read as 0 V.
    #[must_use]
    pub fn get(&self, i: usize) -> f32 {
        if i < self.len() && self.voltages[i].is_finite() {
            self.voltages[i]
        } else {
            0.
        }
    }
}

/// A single sample of input, modulation, panel controls and output.
/// Each CV jack belongs to the knob at the same index.
#[repr(C)]
#[derive(Debug)]
pub struct Frame<const CV: usize = CABLES> {
    /// Left and right ports, or the two banks of interleaved pairs.
    pub inputs: [Port; 2],
    /// Per-control modulation. A mono cable applies to every voice.
    pub cv: [Port; CV],
    /// Normalized control positions in descriptor order.
    pub knobs: [f32; SLOTS],
    /// Signed modulation depths. A gain of one maps 5 V to the full range.
    pub atten: [f32; CV],
    /// Linear gain applied before the processor.
    pub input_gain: f32,
    /// Linear gain applied to the processor output.
    pub output_gain: f32,
    /// The two output ports, including the number of active channels.
    pub outputs: [Port; 2],
}

impl<const CV: usize> Default for Frame<CV> {
    fn default() -> Self {
        Self {
            inputs: [Port::default(); 2],
            cv: [Port::default(); CV],
            knobs: [0.; SLOTS],
            atten: [0.; CV],
            input_gain: 1.,
            output_gain: 1.,
            outputs: [Port::default(); 2],
        }
    }
}

impl<const CV: usize> Frame<CV> {
    pub(super) fn value(&self, j: usize, voice: usize) -> f32 {
        let mut value = self.knobs[j];
        if let Some(cv) = self.cv.get(j) {
            let voltage = cv.get(if cv.channels == 1 { 0 } else { voice });
            value = (f64::from(value) + f64::from(voltage) * 0.2 * f64::from(self.atten[j])) as f32;
        }
        if value.is_finite() {
            value.clamp(0., 1.)
        } else {
            0.
        }
    }

    /// Drive both outputs with a single silent channel.
    pub fn clear(&mut self) {
        self.outputs = [Port {
            channels: 1,
            ..Port::default()
        }; 2];
    }
}

/// Values match the original patch keys.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
#[non_exhaustive]
pub enum Routing {
    /// Sum the channels of each input before processing.
    Sum = 0,
    /// Process each left and right pair as an independent voice.
    Poly = 1,
    /// Read and write interleaved left and right channels.
    Interleaved = 2,
    /// Sum all interleaved pairs into one stereo signal.
    InterleavedSum = 3,
    /// Split interleaved pairs onto separate left and right cables.
    Unpack = 4,
    /// Combine separate left and right cables into interleaved pairs.
    Pack = 5,
}
impl Routing {
    /// Decode the mode stored in a Rack patch.
    #[must_use]
    pub const fn from_id(id: u32) -> Option<Self> {
        Some(match id {
            0 => Self::Sum,
            1 => Self::Poly,
            2 => Self::Interleaved,
            3 => Self::InterleavedSum,
            4 => Self::Unpack,
            5 => Self::Pack,
            _ => return None,
        })
    }
    pub(super) fn capacity(self) -> usize {
        match self {
            Self::Sum | Self::InterleavedSum => 1,
            _ => CHANNELS,
        }
    }
    pub(super) fn channels(self, [l, r]: &[Port; 2]) -> usize {
        match self {
            Self::Sum | Self::InterleavedSum => 1,
            Self::Poly | Self::Pack => l.len().max(r.len()).max(1),
            // An unused second cable still carries a single 0 V channel in Rack.
            Self::Interleaved | Self::Unpack if r.len() >= 2 => PAIRS + r.len().div_ceil(2),
            Self::Interleaved | Self::Unpack => l.len().div_ceil(2).max(1),
        }
    }
    pub(super) fn outputs<const CV: usize>(self, frame: &mut Frame<CV>, count: usize) {
        let [l, r] = &mut frame.outputs;
        if matches!(self, Self::Interleaved | Self::Pack) {
            l.channels = (2 * count.min(PAIRS)) as u32;
            r.channels = (2 * count.saturating_sub(PAIRS)) as u32;
            if r.channels == 0 {
                // Rack cannot drive an empty cable. Clear its residual voltage.
                r.channels = 1;
                r.voltages[0] = 0.;
            }
        } else {
            l.channels = count as u32;
            r.channels = count as u32;
        }
    }
    pub(super) fn read<const CV: usize>(self, frame: &Frame<CV>, i: usize) -> [f64; 2] {
        let [l, r] = &frame.inputs;
        let right = if r.len() == 0 { l } else { r };
        let scale = |x: f32| f64::from(x) * 0.2 * f64::from(frame.input_gain);
        let pair = match self {
            Self::Sum => {
                [l, right].map(|port| scale((0..port.len()).map(|i| port.get(i)).sum()) as f32)
            }
            Self::InterleavedSum => {
                let mut pair = [0f32; 2];
                for port in &frame.inputs {
                    for c in 0..port.len() {
                        // The original float += double rounds after the sum.
                        let side = &mut pair[c % 2];
                        *side = (f64::from(*side) + scale(port.get(c))) as f32;
                    }
                }
                pair
            }
            Self::Poly | Self::Pack => [l, right].map(|port| scale(port.get(i)) as f32),
            Self::Unpack | Self::Interleaved => {
                let port = &frame.inputs[i / PAIRS];
                let c = i % PAIRS * 2;
                [c, c + 1].map(|channel| scale(port.get(channel)) as f32)
            }
        };
        pair.map(f64::from)
    }
    pub(super) fn write<const CV: usize>(self, frame: &mut Frame<CV>, i: usize, pair: [f64; 2]) {
        let [l, r] = pair.map(|x| x as f32 * 5. * frame.output_gain);
        if matches!(self, Self::Interleaved | Self::Pack) {
            let port = &mut frame.outputs[i / PAIRS];
            let c = i % PAIRS * 2;
            port.voltages[c] = l;
            port.voltages[c + 1] = r;
        } else {
            frame.outputs[0].voltages[i] = l;
            frame.outputs[1].voltages[i] = r;
        }
    }
}
