//! Deterministic rates, automation, variable blocks and output encoding
//! shared by revision comparisons and the per-processor verification tests.
use crate::BUFFERED_START_RATE;
use airwindows_dsp::Metadata;
use airwindows_host::{SampleFormat, Vst3};
use std::{
    io,
    time::{Duration, Instant},
};

pub fn block_sizes(rate: u32) -> [usize; 8] {
    let mut sizes = [1, 17, 64, 127, 257, 512, 1024, 2048];
    if rate == BUFFERED_START_RATE {
        sizes.swap(0, 5);
    }
    sizes
}

// Each variable-size block starts with the reported latency, followed by
// the two sample bit patterns for each frame in host order.
pub fn location(rate: u32, mut offset: usize) -> String {
    let sizes = block_sizes(rate);
    let mut block = 0;
    loop {
        if offset < 4 {
            return format!("block {block} latency");
        }
        offset -= 4;
        let size = sizes[block % sizes.len()] * 16;
        if offset < size {
            let channel = if offset % 16 < 8 { "left" } else { "right" };
            return format!("block {block} frame {} {channel}", offset / 16);
        }
        offset -= size;
        block += 1;
    }
}

#[derive(Debug)]
pub struct Case<'a> {
    pub desc: &'a Metadata,
    pub rate: u32,
    pub single: bool,
    pub blocks: u32,
}

impl Case<'_> {
    /// Render a complete schedule with the native processor's reported latency.
    ///
    /// # Errors
    /// Returns a diagnostic for the first nonfinite sample.
    pub fn render(&self, processor: &mut Vst3<'_>) -> io::Result<(Vec<u8>, Duration)> {
        let format = if self.single {
            SampleFormat::Single
        } else {
            SampleFormat::Double
        };
        processor.prepare(f64::from(self.rate), format);
        self.measure(|rate, controls, left, right| {
            Ok(processor.render(format, rate, controls, left, right))
        })
    }

    pub(crate) fn measure(
        &self,
        mut render: impl FnMut(f64, &[f32], &mut [f64], &mut [f64]) -> io::Result<u32>,
    ) -> io::Result<(Vec<u8>, Duration)> {
        let mut output = Vec::new();
        let mut controls: Vec<_> = self.desc.params.iter().map(|p| p.default).collect();
        let rate = f64::from(self.rate);
        let sizes = block_sizes(self.rate);
        if self.rate == BUFFERED_START_RATE {
            // Loaded presets can expose a first-block fade even if a
            // processor's default settings bypass it.
            for (value, preset) in controls
                .iter_mut()
                .zip([0.18, 0.47, 0.34, 0.61, 0.73, 0.88].into_iter().cycle())
            {
                *value = preset;
            }
        }
        let mut seed = 0x25a4_13ef_u32;
        let mut signal = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            f64::from(seed) / f64::from(u32::MAX) - 0.5
        };
        let mut elapsed = Duration::ZERO;
        for block in 0..self.blocks {
            let frames = sizes[block as usize % sizes.len()];
            let mut left = vec![0.; frames];
            let mut right = vec![0.; frames];
            if block == 0 {
                left[0] = 0.25;
                right[0] = -0.125;
            } else if block >= 24 {
                for (i, value) in controls.iter_mut().enumerate() {
                    // Extended runs hold a single control at its endpoint long
                    // enough to force slow pitch heads to cross the write cursor.
                    *value = if (64..512).contains(&block) {
                        if i == 0 {
                            1.0
                        } else {
                            self.desc.params[i].default
                        }
                    } else {
                        match block % 11 {
                            0 => 0.0,
                            1 => 1.0,
                            2 => 0.5,
                            _ => ((block as usize * 37 + i * 13) % 101) as f32 / 100.0,
                        }
                    };
                }
                if block % 9 != 0 {
                    left.fill_with(&mut signal);
                    right.fill_with(&mut signal);
                }
            }
            let start = Instant::now();
            let latency = render(rate, &controls, &mut left, &mut right)?;
            elapsed += start.elapsed();
            output.extend(latency.to_le_bytes());
            for (frame, (l, r)) in left.into_iter().zip(right).enumerate() {
                if !l.is_finite() || !r.is_finite() {
                    return Err(io::Error::other(format!(
                        "nonfinite at {} Hz, block {block}, frame {frame}",
                        self.rate
                    )));
                }
                output.extend(l.to_le_bytes());
                output.extend(r.to_le_bytes());
            }
        }
        Ok((output, elapsed))
    }
}
