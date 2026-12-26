//! The Rack SDK calls this private C ABI from bridge.cpp. A model keeps a
//! catalog index for this process only. Rack persists the plug-in and model
//! slugs, so moving a descriptor in the registry leaves patches intact.

use airwindows_dsp::Descriptor;
use airwindows_rack_core::{Engine, Frame, Processor, Routing, SLOTS};
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

#[cfg(test)]
mod tests;

type Sample = Frame<SLOTS>;

struct Module {
    desc: &'static Descriptor,
    engine: Engine,
}

fn at(index: u32) -> Option<&'static Descriptor> {
    airwindows_processors::entries()
        .nth(index as usize)
        .map(airwindows_processors::Entry::descriptor)
}

fn checked<T: Default>(work: impl FnOnce() -> T) -> T {
    catch_unwind(AssertUnwindSafe(work)).unwrap_or_default()
}

#[unsafe(no_mangle)]
extern "C" fn rsaw_count() -> u32 {
    airwindows_processors::entries().len() as u32
}

#[unsafe(no_mangle)]
extern "C" fn rsaw_params(index: u32) -> u32 {
    at(index).map_or(0, |desc| desc.params.len() as u32)
}

#[unsafe(no_mangle)]
extern "C" fn rsaw_default(index: u32, slot: u32) -> f32 {
    at(index)
        .and_then(|d| d.params.get(slot as usize))
        .map_or(0., |p| p.default)
}

#[unsafe(no_mangle)]
extern "C" fn rsaw_new(index: u32) -> *mut Module {
    checked(|| {
        let desc = at(index)?;
        if desc.params.len() > SLOTS {
            return None;
        }
        Some(Box::into_raw(Box::new(Module {
            desc,
            engine: Engine::default(),
        })))
    })
    .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rsaw_free(module: *mut Module) {
    if !module.is_null() {
        // SAFETY: The Rack module releases the box once after its last callback.
        checked(|| drop(unsafe { Box::from_raw(module) }));
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rsaw_prepare(module: *const Module, mode: u32, block: u32, rate: f32) -> bool {
    // SAFETY: The C++ module retains its box across this configuration change.
    let Some(module) = (unsafe { module.as_ref() }) else {
        return false;
    };
    let next = checked(|| {
        Processor::new(
            module.desc,
            Routing::from_id(mode)?,
            block as usize,
            f64::from(rate),
        )
    });
    let valid = next.is_some();
    module.engine.set(next);
    valid
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rsaw_step(module: *const Module, sample: *mut Sample) {
    // SAFETY: Rack provides exclusive access to the initialized sample. The
    // live module is shared with the control thread but never aliases it.
    let Some(frame) = (unsafe { sample.as_mut() }) else {
        return;
    };
    let rendered = checked(|| {
        // SAFETY: Rack keeps its module alive for the whole process callback.
        let Some(module) = (unsafe { module.as_ref() }) else {
            return false;
        };
        module.engine.step(frame);
        true
    });
    if !rendered {
        frame.clear();
    }
}

fn text(desc: &Descriptor, field: u32, slot: usize, value: f32) -> Option<String> {
    match field {
        0 => Some(desc.plugin_name()),
        1 => Some(desc.params.get(slot)?.name.to_owned()),
        2 if slot < desc.params.len() && value.is_finite() => Some(format!(
            "{}{}{}",
            desc.display(slot, f64::from(value)),
            desc.unit_separator(slot),
            desc.unit(slot)
        )),
        _ => None,
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rsaw_text(
    index: u32,
    field: u32,
    slot: u32,
    value: f32,
    result: *mut u8,
    capacity: usize,
) -> usize {
    if result.is_null() || capacity == 0 {
        return 0;
    }
    // SAFETY: bridge.cpp lends its nonempty writable buffer for the call.
    let output = unsafe { std::slice::from_raw_parts_mut(result, capacity) };
    output[0] = 0;
    checked(|| {
        let Some(s) = at(index).and_then(|d| text(d, field, slot as usize, value)) else {
            return 0;
        };
        let end = s.floor_char_boundary(capacity - 1);
        output[..end].copy_from_slice(&s.as_bytes()[..end]);
        output[end] = 0;
        s.len()
    })
}

#[unsafe(no_mangle)]
unsafe extern "C" fn rsaw_parse(index: u32, slot: u32, input: *const c_char) -> f32 {
    checked(|| {
        if input.is_null() {
            return None;
        }
        // SAFETY: input is a live NUL-terminated std::string from the Rack UI.
        let value = unsafe { CStr::from_ptr(input) }.to_str().ok()?;
        at(index)?.parse_display(slot as usize, value)
    })
    .map_or(-1., |v| v as f32)
}
