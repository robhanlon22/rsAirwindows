//! Decode a complete C++ reference before starting either host. A damaged
//! block must not count as a bypassed render or an empty comparison.
use super::RenderMode;
use airwindows_dsp::Metadata;
use airwindows_host::MAX_FRAMES;
use std::io::{self, Read};

pub(super) struct Case {
    pub rate: u32,
    pub blocks: Vec<Block>,
}

struct Reference<'a>(&'a [u8]);

impl Reference<'_> {
    fn read<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        let mut value = [0; N];
        self.0.read_exact(&mut value)?;
        Ok(value)
    }

    fn word(&mut self) -> io::Result<u32> {
        Ok(u32::from_le_bytes(self.read()?))
    }

    fn count(&mut self) -> io::Result<usize> {
        usize::try_from(self.word()?).map_err(io::Error::other)
    }

    fn samples(&mut self, frames: usize) -> io::Result<Vec<f64>> {
        (0..frames)
            .map(|_| Ok(f64::from_le_bytes(self.read()?)))
            .collect()
    }

    // The DSP deliberately ignores invalid blocks and sanitizes samples.
    // A damaged reference must never pass by comparing the dry buffers.
    fn block(&mut self, count: usize) -> io::Result<Block> {
        let frames = self.count()?;
        if frames == 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "empty block"));
        }
        let mut params = Vec::with_capacity(count);
        for index in 0..count {
            let value = f32::from_le_bytes(self.read()?);
            if !(0.0..=1.0).contains(&value) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid normalized parameter {index} ({value})"),
                ));
            }
            params.push(value);
        }
        // Four f64 channels follow the controls. Check the size before allocating.
        if frames > self.0.len() / size_of::<[f64; 4]>() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                format!("missing data for {frames} stereo input and output frames"),
            ));
        }
        if frames > MAX_FRAMES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("reference block exceeds {MAX_FRAMES} frames"),
            ));
        }
        let left = self.samples(frames)?;
        let right = self.samples(frames)?;
        if let Some(frame) = left
            .iter()
            .zip(&right)
            .position(|(&l, &r)| !(l as f32).is_finite() || !(r as f32).is_finite())
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid input at frame {frame}"),
            ));
        }
        Ok(Block {
            params,
            input: [left, right],
            expected: [self.samples(frames)?, self.samples(frames)?],
        })
    }
}

pub(super) struct Block {
    pub params: Vec<f32>,
    pub input: [Vec<f64>; 2],
    pub expected: [Vec<f64>; 2],
}

// Counts and defaults alone cannot distinguish many processors or
// the two VST precisions. Validate the source before decoding any audio.
pub(super) fn payload<'a>(
    file: &'a [u8],
    name: &str,
    mode: RenderMode,
    upstream: bool,
) -> io::Result<&'a [u8]> {
    let host = match mode {
        RenderMode::Single => "vst32",
        RenderMode::Double => "vst64",
        RenderMode::AudioUnit => "au",
    };
    let source = if upstream { "upstream" } else { "corrected" };
    let expected = format!("AWREF1 {host} {source} {name}\n");
    file.strip_prefix(expected.as_bytes()).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "expected reference header {:?}. Run make-reference again with the same flags.",
                expected.trim_end()
            ),
        )
    })
}

pub(super) fn parse(effect: &Metadata, data: &[u8], rates: &[u32]) -> io::Result<Vec<Case>> {
    let mut src = Reference(data);
    let cases = src.count()?;
    let count = src.count()?;
    if count != effect.params.len() || cases == 0 {
        return Err(io::Error::other(format!(
            "unexpected reference header with {cases} cases, {count} parameters, Rust has {}",
            effect.params.len()
        )));
    }
    if cases != rates.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "expected {} rates, found {cases}. Run make-reference again.",
                rates.len()
            ),
        ));
    }
    let mut parsed = Vec::with_capacity(rates.len());
    for (case, &expected) in rates.iter().enumerate() {
        let rate = src.word()?;
        if rate != expected {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("case {case} has sample rate {rate} Hz, expected {expected} Hz"),
            ));
        }
        let blocks = src.count()?;
        if blocks == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("case {case} has no blocks"),
            ));
        }
        let mut parsed_blocks = Vec::new();
        for index in 0..blocks {
            let block = src.block(count).map_err(|err| {
                io::Error::new(err.kind(), format!("case {case}, block {index}: {err}"))
            })?;
            if case == 0 && index == 0 {
                for (p, value) in effect.params.iter().zip(&block.params) {
                    if p.default != *value {
                        return Err(io::Error::other(format!(
                            "default for {} is {}, expected {value}",
                            p.name, p.default
                        )));
                    }
                }
            }
            parsed_blocks.push(block);
        }
        parsed.push(Case {
            rate,
            blocks: parsed_blocks,
        });
    }
    if !src.0.is_empty() {
        return Err(io::Error::other("unexpected trailing reference data"));
    }
    Ok(parsed)
}
