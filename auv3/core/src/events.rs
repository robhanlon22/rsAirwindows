//! Translate the AU linked list once. Expand ramps lazily so even a very
//! long automation gesture needs only one piece of state per control.
use objc2_audio_toolbox::{self as au, AURenderEventType as Kind};
use std::ffi::c_void;
use std::marker::PhantomData;
use std::ptr::NonNull;

const LIMIT: usize = 8192;

/// Host events for exactly one call to the render block. The handle may
/// only be consumed during that call, even when automation spans blocks.
#[derive(Clone, Copy, Debug)]
pub struct Events<'a> {
    head: *const c_void,
    time: f64,
    frames: usize,
    lifetime: PhantomData<&'a ()>,
}
impl<'a> Events<'a> {
    /// The AU lends the entire event list for the render lifetime.
    pub(super) unsafe fn borrowed(head: *const c_void, time: f64, frames: usize) -> Self {
        Self {
            head,
            time,
            frames,
            lifetime: PhantomData,
        }
    }
}

// AudioToolbox omits the union from its generated bindings. These fields
// follow the SDK's #pragma pack(4) in AUAudioUnitImplementation.h. Read
// fields by value and never read parameter data from MIDI.
#[repr(C, packed(4))]
struct Header {
    next: *const Header,
    time: i64,
    kind: Kind,
    reserved: u8,
}
#[repr(C, packed(4))]
struct Parameter {
    next: *const Header,
    time: i64,
    kind: Kind,
    reserved: [u8; 3],
    duration: u32,
    address: u64,
    value: f32,
}
const _: () = assert!(
    size_of::<Header>() == 20
        && align_of::<Header>() == 4
        && size_of::<Parameter>() == 36
        && align_of::<Parameter>() == 4
        && std::mem::offset_of!(Parameter, duration) == 20
        && std::mem::offset_of!(Parameter, address) == 24
        && std::mem::offset_of!(Parameter, value) == 32
);

#[derive(Debug, Clone, Copy)]
struct Event {
    at: usize,
    index: usize,
    value: f32,
    duration: u32,
}

#[derive(Debug, Default, Clone, Copy)]
struct Ramp {
    from: f32,
    to: f32,
    duration: u32,
    // A zero-frame flush can arm a ramp without consuming its first sample.
    elapsed: Option<u32>,
}
#[derive(Debug)]
struct Ramps<const COUNT: usize> {
    active: u64,
    slots: [Ramp; COUNT],
}

impl<const COUNT: usize> Default for Ramps<COUNT> {
    fn default() -> Self {
        Self {
            active: 0,
            slots: [Ramp::default(); COUNT],
        }
    }
}

/// Bounded automation for up to 64 parameter addresses. One ramp per
/// control can span arbitrarily many blocks without further allocation.
#[derive(Debug)]
pub struct Automation<const COUNT: usize> {
    queue: Vec<Event>,
    ramps: Ramps<COUNT>,
    generation: u64,
}
impl<const COUNT: usize> Default for Automation<COUNT> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const COUNT: usize> Automation<COUNT> {
    /// Reserve the queue outside render. COUNT must fit a 64-bit active mask.
    #[must_use]
    pub fn new() -> Self {
        const {
            assert!(COUNT <= 64);
        }
        Self {
            queue: Vec::with_capacity(LIMIT),
            ramps: Ramps::default(),
            generation: 0,
        }
    }
    /// Forget all queued changes and active ramps.
    pub fn reset(&mut self) {
        self.ramps.active = 0;
        self.queue.clear();
    }
    /// Translate one ordered list without allocating. Return a value and
    /// whether it can ramp, or None to ignore the event. Changing the
    /// processor generation cancels prior ramps before they can be applied.
    /// Non-rampable controls accept steps and ignore nonzero-duration ramps.
    ///
    /// # Errors
    /// Rejects a misaligned list or more than 8,192 nodes, including cycles.
    /// On error discard this block without calling changes.
    pub fn load(
        &mut self,
        events: Events<'_>,
        generation: u64,
        mut map: impl FnMut(usize, f32) -> Option<(f32, bool)>,
    ) -> Result<(), i32> {
        let Events {
            head, time, frames, ..
        } = events;
        if self.generation != generation {
            self.reset();
            self.generation = generation;
        }
        self.queue.clear();
        let mut cursor = head.cast::<Header>();
        let mut count = 0;
        while let Some(node) = NonNull::new(cursor.cast_mut()) {
            let current = node.as_ptr();
            count += 1;
            if count > LIMIT || !current.is_aligned() {
                return Err(au::kAudioUnitErr_InvalidParameterValue);
            }
            // SAFETY: Every event begins with a pointer, sample time and tag.
            let (next, sample, kind) =
                unsafe { ((*current).next, (*current).time, (*current).kind) };
            let parameter = current.cast::<Parameter>();
            cursor = next;
            if !matches!(kind, Kind::Parameter | Kind::ParameterRamp) {
                continue;
            }
            // SAFETY: The AU tag identifies the initialized parameter member.
            let (i, value, duration) = unsafe {
                (
                    (*parameter).address as usize,
                    (*parameter).value,
                    if kind == Kind::ParameterRamp {
                        (*parameter).duration
                    } else {
                        0
                    },
                )
            };
            if i >= COUNT {
                continue;
            }
            let Some((value, rampable)) = map(i, value) else {
                continue;
            };
            // AUScheduleParameterBlock in AUAudioUnit.h excludes nonzero
            // durations for parameters without kAudioUnitParameterFlag_CanRamp.
            if duration != 0 && !rampable {
                continue;
            }
            // AUAudioUnit.h reserves only offsets 0..4096 from
            // AUEventSampleTimeImmediate, regardless of the render size.
            // Later frames use an absolute sample time, which can be negative.
            let immediate = sample.saturating_sub(au::AUEventSampleTimeImmediate);
            let offset = if (0..4096).contains(&immediate) {
                immediate
            } else {
                sample.saturating_sub(time as i64)
            };
            let at = offset.max(0) as usize;
            if at >= frames.max(1) || self.queue.last().is_some_and(|e| e.at > at) {
                continue;
            }
            self.queue.push(Event {
                at,
                index: i,
                value,
                duration,
            });
        }
        Ok(())
    }

    /// Read (address, destination) for ramps still in progress after draining
    /// [Self::changes]. AudioToolbox refreshes its parameter cache once per
    /// scheduled event. Its value provider needs the destination, even when
    /// the DSP is still interpolating across render calls.
    pub fn ramp_targets(&self) -> impl Iterator<Item = (usize, f32)> + '_ {
        let mut active = self.ramps.active;
        std::iter::from_fn(move || {
            if active == 0 {
                return None;
            }
            let i = active.trailing_zeros() as usize;
            active &= active - 1;
            Some((i, self.ramps.slots[i].to))
        })
    }

    /// Consume the current block in sample-offset order, yielding
    /// (offset, address, value). Drain the iterator even on a zero-frame
    /// flush so subsequent blocks inherit the correct ramp state.
    pub fn changes(
        &mut self,
        values: [f32; COUNT],
        frames: usize,
    ) -> impl Iterator<Item = (usize, usize, f32)> + '_ {
        let ramps = &mut self.ramps;
        let mut events = self.queue.as_slice();
        let mut values = values;
        let mut send = 0u64;
        let mut at = 0;
        let mut next = 0;
        std::iter::from_fn(move || {
            loop {
                if send != 0 {
                    let i = send.trailing_zeros() as usize;
                    send &= send - 1;
                    return Some((at, i, values[i]));
                }
                if ramps.active == 0 {
                    next = events.first()?.at;
                }
                if next >= frames.max(1) {
                    return None;
                }
                at = next;
                next += 1;
                // Continue a previous ramp up to its endpoint. A scheduled event
                // at this offset can supersede it without an intermediate sample.
                let mut active = if frames == 0 { 0 } else { ramps.active };
                send = active;
                while active != 0 {
                    let i = active.trailing_zeros() as usize;
                    active &= active - 1;
                    let ramp = &mut ramps.slots[i];
                    let elapsed = ramp.elapsed.map_or(0, |n| n + 1);
                    ramp.elapsed = Some(elapsed);
                    if elapsed == ramp.duration {
                        values[i] = ramp.to;
                        ramps.active &= !(1 << i);
                    } else {
                        let t = f64::from(elapsed) / f64::from(ramp.duration);
                        values[i] =
                            (f64::from(ramp.from) * (1. - t) + f64::from(ramp.to) * t) as f32;
                    }
                }
                while let Some((&e, rest)) = events.split_first()
                    && e.at == at
                {
                    events = rest;
                    let i = e.index;
                    if e.duration == 0 {
                        values[i] = e.value;
                        ramps.active &= !(1 << i);
                        send |= 1 << i;
                    } else {
                        ramps.slots[i] = Ramp {
                            from: values[i],
                            to: e.value,
                            duration: e.duration,
                            elapsed: (frames != 0).then_some(0),
                        };
                        ramps.active |= 1 << i;
                    }
                }
            }
        })
    }
}

#[cfg(test)]
mod tests;
