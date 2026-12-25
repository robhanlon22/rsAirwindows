use objc2_core_audio_types::{
    AudioStreamBasicDescription, kAudioFormatFlagIsNonInterleaved,
    kAudioFormatFlagsNativeFloatPacked, kAudioFormatLinearPCM,
};

/// Native-endian, packed, non-interleaved floating-point PCM.
/// Products independently negotiate rates, channels and supported precisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(
    clippy::exhaustive_enums,
    reason = "hosts must map both native float widths to their precision policy"
)]
pub enum PlanarFloat {
    /// One 32-bit sample per channel buffer per frame.
    F32,
    /// One 64-bit sample per channel buffer per frame.
    F64,
}

impl PlanarFloat {
    /// Describe a bus, using the per-buffer byte count even for stereo.
    #[must_use]
    pub const fn stream(self, rate: f64, channels: u32) -> AudioStreamBasicDescription {
        let bytes = match self {
            Self::F32 => 4,
            Self::F64 => 8,
        };
        AudioStreamBasicDescription {
            mSampleRate: rate,
            mFormatID: kAudioFormatLinearPCM,
            mFormatFlags: kAudioFormatFlagsNativeFloatPacked | kAudioFormatFlagIsNonInterleaved,
            mBytesPerPacket: bytes,
            mFramesPerPacket: 1,
            mBytesPerFrame: bytes,
            mChannelsPerFrame: channels,
            mBitsPerChannel: 8 * bytes,
            mReserved: 0,
        }
    }

    /// Recognize the exact bus layout, including flags, packet size and channel count.
    /// The caller validates the sample rate and any mono layout exceptions.
    #[must_use]
    pub fn from_stream(stream: &AudioStreamBasicDescription, channels: u32) -> Option<Self> {
        let width = match stream.mBytesPerFrame {
            4 => Self::F32,
            8 => Self::F64,
            _ => return None,
        };
        (*stream == width.stream(stream.mSampleRate, channels)).then_some(width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bus_layout_is_independent_of_rate_and_precision_policy() {
        for width in [PlanarFloat::F32, PlanarFloat::F64] {
            for channels in [1, 2] {
                let stream = width.stream(88_123.0, channels);
                let read = |s| PlanarFloat::from_stream(&s, channels);
                assert_eq!(read(stream), Some(width));
                assert_eq!(PlanarFloat::from_stream(&stream, 3 - channels), None);
                for change in [
                    |s: &mut AudioStreamBasicDescription| s.mBitsPerChannel -= 1,
                    |s: &mut AudioStreamBasicDescription| s.mFramesPerPacket += 1,
                    |s: &mut AudioStreamBasicDescription| s.mBytesPerPacket *= 2,
                    |s: &mut AudioStreamBasicDescription| s.mBytesPerFrame = 3,
                    |s: &mut AudioStreamBasicDescription| s.mFormatID = 0,
                    |s: &mut AudioStreamBasicDescription| s.mReserved = 1,
                    |s: &mut AudioStreamBasicDescription| {
                        s.mFormatFlags &= !kAudioFormatFlagIsNonInterleaved;
                    },
                ] {
                    let mut invalid = stream;
                    change(&mut invalid);
                    assert_eq!(read(invalid), None);
                }
            }
        }
    }
}
