//! One processor instance per LV2 handle. Only setup and cleanup own memory.
//! Control ports are read once, even when a large audio block needs several chunks.
use super::{FIRST, PLUGINS, PREFIX, normalized};
use airwindows_catalog::MAX_PARAMETERS;
use airwindows_dsp::{Descriptor, Effect, bypass::DryDelay, ramp::Control};
use airwindows_editor::EDITOR;
use airwindows_lv2_core::Stereo;
use airwindows_panel::{Factory, Feed};
use atomic_refcell::AtomicRefCell;
use lv2_sys::{LV2_Descriptor, LV2_Feature, LV2_Handle};
use std::{
    ffi::{CStr, c_char, c_void},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr::{null, null_mut},
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering::Relaxed},
    },
};

pub(super) struct Plugin {
    pub desc: &'static Descriptor,
    pub values: Arc<[AtomicU32]>,
    pub feed: Option<Arc<Feed>>,
    buffers: AtomicRefCell<Buffers>,
}

struct Buffers {
    ports: Box<[*mut f32]>,
    params: [f32; MAX_PARAMETERS],
    audio: Stereo,
    engine: Engine,
}

struct Engine {
    rate: f64,
    effect: Box<dyn Effect>,
    delay: DryDelay,
    dry: Box<[[f64; 2]]>,
    mix: Control,
}

impl Plugin {
    fn new(name: &str, rate: f64) -> Option<Self> {
        if !(44_100.0..=192_000.0).contains(&rate) {
            return None;
        }
        let desc = airwindows_processors::find(name)?.descriptor();
        if desc.name != name {
            return None;
        }
        let entry = airwindows_catalog::entries().find(|e| e.metadata.name == name)?;
        let feed = Factory::stream(entry.has_editor().then_some(EDITOR), desc);
        let engine = Engine {
            rate,
            effect: Feed::observe(feed.as_ref(), (desc.activate)(rate)),
            delay: DryDelay::new(desc.max_latency_at(rate)),
            dry: vec![[0.; 2]; Stereo::CAPACITY].into_boxed_slice(),
            mix: Control::default(),
        };
        let mut params = [0.; MAX_PARAMETERS];
        for (value, parameter) in params.iter_mut().zip(desc.params) {
            *value = parameter.default;
        }
        Some(Self {
            desc,
            values: desc
                .params
                .iter()
                .map(|p| AtomicU32::new(p.default.to_bits()))
                .collect(),
            feed,
            buffers: AtomicRefCell::new(Buffers {
                ports: vec![null_mut(); FIRST + desc.params.len() + 2].into_boxed_slice(),
                params,
                audio: Stereo::default(),
                engine,
            }),
        })
    }

    unsafe fn run(&self, frames: usize) {
        let Ok(mut buffers) = self.buffers.try_borrow_mut() else {
            return;
        };
        let Buffers {
            ports,
            params,
            engine,
            audio,
        } = &mut *buffers;
        let read = |port: *mut f32| {
            // SAFETY: LV2 input controls borrow one float for the duration of run.
            (!port.is_null()).then(|| unsafe { port.read_unaligned() })
        };
        let params = &mut params[..self.desc.params.len()];
        for (i, value) in params.iter_mut().enumerate() {
            if let Some(next) = read(ports[FIRST + i]).and_then(|v| normalized(self.desc, i, v))
                && *value != next
            {
                *value = next;
                self.values[i].store(next.to_bits(), Relaxed);
            }
        }
        let enabled = read(ports[FIRST + params.len()]).is_none_or(|v| v > 0.);
        let latency = self.desc.configured_latency(engine.rate, |i| params[i]);
        engine.delay.set_latency(latency);
        let output = ports[FIRST + params.len() + 1];
        if !output.is_null() {
            // SAFETY: A connected output control lends one writable float, even on a flush.
            unsafe { output.write_unaligned(latency as f32) };
        }
        let planes = [ports[0], ports[1], ports[2], ports[3]];
        // SAFETY: Each connected plane spans frames floats. Stereo stages
        // both inputs before writing either output, including in-place.
        unsafe {
            if frames > Stereo::CAPACITY {
                Stereo::scan(planes, frames, |input| engine.effect.scan_block(input));
            }
            audio.render(planes, frames, |left, right, tail| {
                engine.process(left, right, tail, params, enabled);
            });
        }
    }
}

impl Engine {
    fn process(
        &mut self,
        l: &mut [f64],
        r: &mut [f64],
        tail: usize,
        params: &[f32],
        enabled: bool,
    ) {
        // Always advance both paths. Preserve tails through a bypass and
        // crossfade against the latency-aligned dry signal over two ms.
        let wet = enabled && self.mix.current() == Some(1.);
        if wet {
            self.delay.advance(l, r);
        } else {
            self.delay.capture(l, r, |i, dry| self.dry[i] = dry);
        }
        self.effect.set_block_tail(tail);
        self.effect.process_widened_f32(self.rate, params, l, r);
        if !wet {
            let target = if enabled { 1. } else { 0. };
            for (i, (left, right)) in l.iter_mut().zip(r).enumerate() {
                let mix = self.mix.at_rate(target, self.rate);
                if mix == 0. {
                    [*left, *right] = self.dry[i];
                } else if mix != 1. {
                    *left = self.dry[i][0] * (1. - mix) + *left * mix;
                    *right = self.dry[i][1] * (1. - mix) + *right * mix;
                }
            }
        }
    }
}

unsafe extern "C" fn instantiate(
    registration: *const LV2_Descriptor,
    rate: f64,
    _: *const c_char,
    _: *const *const LV2_Feature,
) -> LV2_Handle {
    catch_unwind(|| {
        // SAFETY: A non-null descriptor is borrowed from the scanning host.
        let uri = unsafe { registration.as_ref() }?.URI;
        if uri.is_null() {
            return None;
        }
        // SAFETY: The descriptor's URI is NUL-terminated and valid during instantiate.
        let name = unsafe { CStr::from_ptr(uri) }
            .to_str()
            .ok()?
            .strip_prefix(PREFIX)?;
        Some(Box::into_raw(Box::new(Plugin::new(name, rate)?)).cast())
    })
    .ok()
    .flatten()
    .unwrap_or(null_mut())
}

unsafe extern "C" fn connect(handle: LV2_Handle, index: u32, data: *mut c_void) {
    // SAFETY: LV2 lends the live instance until cleanup.
    if let Some(plugin) = unsafe { handle.cast::<Plugin>().as_ref() }
        && let Ok(mut buffers) = plugin.buffers.try_borrow_mut()
        && let Some(port) = buffers.ports.get_mut(index as usize)
    {
        *port = data.cast();
    }
}

unsafe extern "C" fn activate(handle: LV2_Handle) {
    // SAFETY: The host activates a live instance outside run.
    if let Some(plugin) = unsafe { handle.cast::<Plugin>().as_ref() } {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            if let Ok(mut buffers) = plugin.buffers.try_borrow_mut() {
                let engine = &mut buffers.engine;
                engine.effect.reset();
                engine.delay.reset();
                engine.mix = Control::default();
            }
        }));
    }
}

unsafe extern "C" fn run(handle: LV2_Handle, frames: u32) {
    // SAFETY: The host holds a live instance and all connected ports through this call.
    if let Some(plugin) = unsafe { handle.cast::<Plugin>().as_ref() } {
        // SAFETY: The exclusive audio lease covers the requested number of frames.
        let _ = catch_unwind(AssertUnwindSafe(|| unsafe { plugin.run(frames as usize) }));
    }
}

unsafe extern "C" fn cleanup(handle: LV2_Handle) {
    if !handle.is_null() {
        // SAFETY: The host returns the original instance once, after closing its UIs.
        unsafe { drop(Box::from_raw(handle.cast::<Plugin>())) };
    }
}

pub(super) struct Registration(LV2_Descriptor);
// SAFETY: Every pointer references an immutable static string or function.
unsafe impl Sync for Registration {}

impl Registration {
    pub(super) const fn new(uri: &'static CStr) -> Self {
        Self(LV2_Descriptor {
            URI: uri.as_ptr(),
            instantiate: Some(instantiate),
            connect_port: Some(connect),
            activate: Some(activate),
            run: Some(run),
            deactivate: None,
            cleanup: Some(cleanup),
            extension_data: None,
        })
    }
}

#[unsafe(no_mangle)]
extern "C" fn lv2_descriptor(i: u32) -> *const LV2_Descriptor {
    PLUGINS
        .get(i as usize)
        .map_or(null(), |row| &raw const row.0)
}

#[cfg(test)]
mod tests;
