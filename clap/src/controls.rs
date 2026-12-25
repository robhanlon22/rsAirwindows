//! CLAP menus use integer choices. The processor and saved state use normalized values.
use crate::Main;
use airwindows_dsp::{Metadata, presets::Revision};
use clack_extensions::params::{
    ParamDisplayWriter, ParamInfo, ParamInfoFlags, ParamInfoWriter, PluginMainThreadParams,
};
use clack_plugin::{events::event_types::ParamValueEvent, prelude::*, utils::Cookie};
use std::{
    ffi::CStr,
    fmt::{self, Write},
    sync::atomic::{AtomicU32, Ordering},
};

// A reserved ID keeps bypass stable if a new parameter is appended later.
const BYPASS: ClapId = ClapId::new(0x7fff_ffff);

#[derive(Debug)]
pub(super) struct Bank {
    // The active processor (or inactive flush) is the only writer.
    // Host queries never see intermediate edits in a same-offset group.
    staged: Box<[AtomicU32]>,
    values: Box<[AtomicU32]>,
    pub(super) revision: Revision,
}

impl Bank {
    pub(super) fn new(desc: &Metadata) -> Self {
        let values: Box<[_]> = desc
            .params
            .iter()
            .map(|p| p.default)
            .chain([0.])
            .map(|value| AtomicU32::new(value.to_bits()))
            .collect();
        Self {
            staged: values
                .iter()
                .map(|v| AtomicU32::new(v.load(Ordering::Relaxed)))
                .collect(),
            values,
            revision: Revision::default(),
        }
    }

    pub(super) fn get(&self, index: usize) -> f32 {
        f32::from_bits(self.values[index].load(Ordering::Relaxed))
    }

    pub(super) fn stage(&self, index: usize, value: f32) {
        self.staged[index].store(value.to_bits(), Ordering::Relaxed);
    }

    pub(super) fn staged(&self, index: usize) -> f32 {
        f32::from_bits(self.staged[index].load(Ordering::Relaxed))
    }

    pub(super) fn commit(&self) {
        self.revision.publish(|| {
            for (value, pending) in self.values.iter().zip(&self.staged) {
                value.store(pending.load(Ordering::Relaxed), Ordering::Relaxed);
            }
        });
    }

    pub(super) fn flush(&self, desc: &Metadata, input: &InputEvents<'_>) {
        for (_, index, value) in changes(desc, input) {
            self.stage(index, value);
        }
        self.commit();
    }
}

fn index_of(desc: &Metadata, id: ClapId) -> Option<usize> {
    if id == BYPASS {
        return Some(desc.params.len());
    }
    let i = id.get() as usize;
    (i < desc.params.len()).then_some(i)
}

fn plain(desc: &Metadata, i: usize, value: f64) -> f64 {
    desc.params.get(i).map_or(value, |p| p.host_value(value))
}

fn normalized(desc: &Metadata, i: usize, value: f64) -> Option<f32> {
    if !value.is_finite() {
        return None;
    }
    if i == desc.params.len() {
        return Some(f32::from(value >= 1.));
    }
    desc.params
        .get(i)?
        .normalize_host_value(value)
        .map(|v| v as f32)
}

/// Ignore unknown events and per-voice automation. Only global controls are advertised.
pub(super) fn changes<'a>(
    desc: &'a Metadata,
    input: &'a InputEvents<'_>,
) -> impl Iterator<Item = (usize, usize, f32)> + 'a {
    input.iter().filter_map(|raw| {
        let event = raw.as_event::<ParamValueEvent>()?;
        if !event.pckn().matches_all() {
            return None;
        }
        let i = index_of(desc, event.param_id()?)?;
        Some((
            event.header().time() as usize,
            i,
            normalized(desc, i, event.value())?,
        ))
    })
}

impl PluginMainThreadParams for Main<'_> {
    fn count(&self) -> u32 {
        self.shared.desc.params.len() as u32 + 1
    }

    fn get_info(&self, index: u32, writer: &mut ParamInfoWriter<'_>) {
        let desc = self.shared.desc;
        let i = index as usize;
        let mut flags = ParamInfoFlags::REQUIRES_PROCESS;
        if desc.setup_parameter() != Some(i) {
            flags |= ParamInfoFlags::IS_AUTOMATABLE;
        }
        let (id, name, min_value, max_value, default_value) = if i == desc.params.len() {
            flags |= ParamInfoFlags::IS_BYPASS | ParamInfoFlags::IS_STEPPED;
            (BYPASS, "Bypass", 0., 1., 0.)
        } else if let Some(param) = desc.params.get(i) {
            let steps = desc.menu_steps(i);
            if steps != 0 {
                flags |= ParamInfoFlags::IS_STEPPED | ParamInfoFlags::IS_ENUM;
            }
            (
                ClapId::new(index),
                param.name,
                param.host_value(0.),
                param.host_value(1.),
                param.host_value(f64::from(param.default)),
            )
        } else {
            return;
        };
        writer.set(&ParamInfo {
            id,
            name: name.as_bytes(),
            module: b"",
            flags,
            cookie: Cookie::empty(),
            min_value,
            max_value,
            default_value,
        });
    }

    fn get_value(&self, id: ClapId) -> Option<f64> {
        let desc = self.shared.desc;
        let i = index_of(desc, id)?;
        Some(plain(desc, i, f64::from(self.shared.slots.latest().get(i))))
    }

    fn value_to_text(
        &self,
        id: ClapId,
        value: f64,
        writer: &mut ParamDisplayWriter<'_>,
    ) -> fmt::Result {
        let desc = self.shared.desc;
        let i = index_of(desc, id).ok_or(fmt::Error)?;
        let x = normalized(desc, i, value).ok_or(fmt::Error)?;
        if id == BYPASS {
            let word = if x == 0. { "Off" } else { "On" };
            return match writer.remaining_len() {
                0 => Err(fmt::Error),
                n if n < word.len() => writer.write_str(if x == 0. { "0" } else { "1" }),
                _ => writer.write_str(word),
            };
        }
        let text = desc.display(i, f64::from(x));
        let unit = desc.unit(i);
        // Clack's writer truncates bytes. Never hand the host split UTF-8.
        if text.len() > writer.remaining_len() {
            return Err(fmt::Error);
        }
        writer.write_str(&text)?;
        let separator = desc.unit_separator(i);
        if !unit.is_empty() && separator.len() + unit.len() <= writer.remaining_len() {
            write!(writer, "{separator}{unit}")?;
        }
        Ok(())
    }

    fn text_to_value(&self, id: ClapId, text: &CStr) -> Option<f64> {
        let desc = self.shared.desc;
        let text = text.to_str().ok()?.trim();
        if id == BYPASS {
            return match text {
                "1" => Some(1.),
                "0" => Some(0.),
                s if s.eq_ignore_ascii_case("On") => Some(1.),
                s if s.eq_ignore_ascii_case("Off") => Some(0.),
                _ => None,
            };
        }
        let i = index_of(desc, id)?;
        Some(plain(desc, i, desc.parse_display(i, text)?))
    }

    fn flush(&self, input: &InputEvents<'_>, output: &mut OutputEvents<'_>) {
        let bank = self.shared.slots.latest();
        bank.flush(self.shared.desc, input);
        self.shared.editor_changes(bank, output);
    }
}

#[cfg(test)]
mod tests {
    use super::{normalized, plain};
    use airwindows_catalog::CATALOG;

    #[test]
    fn every_menu_choice_round_trips_in_the_processors_precision() {
        for desc in CATALOG {
            for i in 0..desc.params.len() {
                let steps = desc.menu_steps(i);
                if steps == 0 {
                    continue;
                }
                for choice in 0..=steps {
                    let x = normalized(desc, i, choice as f64).unwrap();
                    assert_eq!(
                        plain(desc, i, f64::from(x)),
                        choice as f64,
                        "{} control {i}",
                        desc.name
                    );
                    assert_eq!(normalized(desc, i, choice as f64 + 0.9), Some(x));
                }
                assert_eq!(normalized(desc, i, f64::INFINITY), None);
            }
        }
    }
}
