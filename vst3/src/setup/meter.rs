//! Point-to-point meter transport. No addresses or process-wide last-instance
//! registry. The UI requests completed windows on its own timer. All SDK
//! messaging stays off the render thread.
use super::Connection;
use airwindows_panel::{Feed, Reader, Reading};
use atomic_refcell::AtomicRefCell;
use std::{ffi::CStr, sync::Arc};
use vst3::{
    ComRef,
    Steinberg::{
        Vst::{IAttributeListTrait, IMessage, IMessageTrait},
        kInvalidArgument, kResultFalse, kResultOk, tresult,
    },
};

const POLL: &CStr = c"rsAirwindows.meter.poll";
const CLOSE: &CStr = c"rsAirwindows.meter.close";
const DATA: &CStr = c"rsAirwindows.meter.data";
const KEYS: [&CStr; 12] = [
    c"pL", c"pR", c"rL", c"rR", c"sL", c"sR", c"zL", c"zR", c"a", c"b", c"c", c"d",
];

pub(crate) struct Sender {
    pub(crate) connection: Connection,
    feed: Arc<Feed>,
    reader: AtomicRefCell<Option<Reader>>,
}

fn matches(message: ComRef<'_, IMessage>, name: &CStr) -> bool {
    // SAFETY: IMessage owns a NUL-terminated ID during notify.
    unsafe {
        let ptr = message.getMessageID();
        !ptr.is_null() && CStr::from_ptr(ptr) == name
    }
}

impl Sender {
    pub(crate) fn new(feed: Arc<Feed>) -> Self {
        Self {
            connection: Connection::default(),
            feed,
            reader: AtomicRefCell::default(),
        }
    }

    pub(crate) fn close(&self) {
        self.reader.borrow_mut().take();
    }

    pub(crate) fn notify(&self, message: ComRef<'_, IMessage>) -> tresult {
        if matches(message, CLOSE) {
            self.close();
            return kResultOk;
        }
        if !matches(message, POLL) {
            return kResultFalse;
        }
        let mut data = Vec::new();
        self.reader
            .borrow_mut()
            .get_or_insert_with(|| Feed::subscribe(Some(&self.feed)))
            .drain(|frame| data.push(frame));
        for Reading {
            peak: [a, b],
            rms: [c, d],
            slew: [e, f],
            zero: [g, h],
            lights: [i, j, k, l],
        } in data
        {
            self.connection.send(DATA, |attrs| {
                KEYS.into_iter()
                    .zip([a, b, c, d, e, f, g, h, i, j, k, l])
                    .all(|(key, value)| {
                        // SAFETY: The message retains its attributes while they are filled.
                        unsafe { attrs.setFloat(key.as_ptr(), f64::from(value)) == kResultOk }
                    })
            });
        }
        kResultOk
    }
}

impl Connection {
    pub(crate) fn poll_meter(&self, active: bool) {
        self.send(if active { POLL } else { CLOSE }, |_| true);
    }
}

pub(crate) fn receive(feed: &Feed, message: ComRef<'_, IMessage>) -> tresult {
    if !matches(message, DATA) {
        return kResultFalse;
    }
    let mut values = [0.; 12];
    // SAFETY: IMessage owns the attribute list during notify. Each output
    // slot is valid for one double and is checked before publication.
    unsafe {
        let Some(attrs) = ComRef::from_raw(message.getAttributes()) else {
            return kInvalidArgument;
        };
        for (key, dst) in KEYS.into_iter().zip(&mut values) {
            let mut value = 0.;
            if attrs.getFloat(key.as_ptr(), &raw mut value) != kResultOk
                || !(value as f32).is_finite()
                || value < 0.
            {
                return kInvalidArgument;
            }
            *dst = value as f32;
        }
    }
    let [a, b, c, d, e, f, g, h, i, j, k, l] = values;
    feed.publish(Reading {
        peak: [a, b],
        rms: [c, d],
        slew: [e, f],
        zero: [g, h],
        lights: [i, j, k, l],
    });
    kResultOk
}
