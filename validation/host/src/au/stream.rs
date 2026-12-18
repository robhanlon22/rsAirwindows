//! Render arbitrary reference blocks through the AU's native float interface.

use super::{Component, Output, Result, Unit, check_latency};
use crate::MAX_FRAMES;
use airwindows_dsp::Metadata;
use std::fmt;

/// An AU registered in the validation process. Load once per effect and
/// open fresh instances for each sample rate.
pub struct AudioUnit<'a> {
    pub(super) component: Component,
    pub(super) desc: &'a Metadata,
}

impl fmt::Debug for AudioUnit<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AudioUnit")
            .field("name", &self.desc.name)
            .finish_non_exhaustive()
    }
}

impl<'a> AudioUnit<'a> {
    /// Load a trusted, locally built AU.
    ///
    /// # Errors
    /// Returns an error for a failed library load, factory check or registration.
    pub fn load(desc: &'a Metadata) -> Result<Self> {
        let path = crate::binary(desc, "au", "component").map_err(|e| e.to_string())?;
        let component =
            Component::load(&path, desc).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Self { component, desc })
    }

    /// Initialize a stereo stream. Mono effects get one independent AU per channel.
    ///
    /// # Errors
    /// Returns any instance creation, configuration or latency error.
    pub fn start(&self, rate: f64) -> Result<AuStream<'a>> {
        let channels = if self.desc.mono { 1 } else { 2 };
        let open = || -> Result<Unit<MAX_FRAMES>> {
            let unit = self.component.open::<MAX_FRAMES>()?;
            unit.initialize(rate, channels)?;
            check_latency(&unit, rate, self.desc.latency_at(rate))?;
            Ok(unit)
        };
        Ok(AuStream {
            desc: self.desc,
            rate,
            offset: 0,
            primary: open()?,
            right: self.desc.mono.then(open).transpose()?,
        })
    }
}

/// Continuous processing at one rate, with AU sample timestamps in frames.
pub struct AuStream<'a> {
    desc: &'a Metadata,
    rate: f64,
    offset: usize,
    primary: Unit<MAX_FRAMES>,
    right: Option<Unit<MAX_FRAMES>>,
}

impl fmt::Debug for AuStream<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuStream")
            .field("name", &self.desc.name)
            .field("rate", &self.rate)
            .field("offset", &self.offset)
            .finish_non_exhaustive()
    }
}

impl AuStream<'_> {
    /// Reset each live instance and restart the sample clock at zero.
    ///
    /// # Errors
    /// Returns an error if either AU rejects the reset.
    pub fn reset(&mut self) -> Result<()> {
        self.primary.reset(false)?;
        if let Some(right) = &self.right {
            right.reset(false)?;
        }
        self.offset = 0;
        Ok(())
    }

    /// Write the inputs at the current sample time and read back both native outputs.
    ///
    /// # Errors
    /// Returns a dimension, automation, latency or rendering error.
    pub fn process(&mut self, params: &[f32], left: &mut [f64], right: &mut [f64]) -> Result<()> {
        let frames = left.len();
        if !(1..=MAX_FRAMES).contains(&frames)
            || right.len() != frames
            || params.len() != self.desc.params.len()
        {
            return Err("invalid AU block dimensions".into());
        }
        let end = self
            .offset
            .checked_add(frames)
            .ok_or("AU sample clock overflow")?;
        let delay = self.desc.configured_latency(self.rate, |i| params[i]);
        for unit in std::iter::once(&self.primary).chain(&self.right) {
            for (id, &p) in params.iter().enumerate() {
                unit.set_parameter(id as u32, super::au_value(self.desc, id, p), 0)?;
            }
            check_latency(unit, self.rate, delay)?;
        }
        self.primary.supply(self.offset, [left, right]);
        let channels = if self.right.is_some() { 1 } else { 2 };
        let [l, mut r] = self
            .primary
            .render(channels, self.offset, frames, Output::Host)?;
        if let Some(other) = &self.right {
            other.supply(self.offset, [right, &[]]);
            [r, _] = other.render(1, self.offset, frames, Output::Host)?;
        }
        for (dst, src) in [(left, &l), (right, &r)] {
            for (d, &s) in dst.iter_mut().zip(src) {
                *d = f64::from(s);
            }
        }
        self.offset = end;
        Ok(())
    }

    /// Finish the stream, reporting any teardown errors.
    ///
    /// # Errors
    /// Returns an error if uninitialization or disposal fails.
    pub fn close(self) -> Result<()> {
        self.primary.close()?;
        if let Some(other) = self.right {
            other.close()?;
        }
        Ok(())
    }
}
