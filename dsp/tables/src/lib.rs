//! Intern large immutable coefficient buffers across macOS plug-in images.
//! The registry, weak references and copies are all owned by Foundation.
#![cfg(target_os = "macos")]

use objc2::{
    ClassType, ffi,
    rc::Retained,
    runtime::{AnyObject, Sel},
};
use objc2_foundation::{NSData, NSHashTable};
use std::{ffi::c_void, ops::Deref, ptr, slice};

// objc2's debug pool tracker uses a thread-local Vec. Darwin can run
// out of TLS keys after a host loads hundreds of independent images.
// Keep this pool entirely in the Objective-C runtime, even in debug.
struct Pool(*mut c_void);

impl Drop for Pool {
    fn drop(&mut self) {
        // SAFETY: Pushed in intern, popped once on the same thread after
        // releasing the lock. No borrowed pool objects are returned.
        unsafe { ffi::objc_autoreleasePoolPop(self.0) };
    }
}

struct Guard(*mut AnyObject);

impl Drop for Guard {
    fn drop(&mut self) {
        // SAFETY: Only constructed following a successful entry on this thread.
        unsafe {
            ffi::objc_sync_exit(self.0);
        }
    }
}

fn intern(bytes: &[u8]) -> Retained<NSData> {
    // SAFETY: Every exit from this scope drains this thread's private pool.
    let _pool = Pool(unsafe { ffi::objc_autoreleasePoolPush() });
    let data = NSData::with_bytes(bytes);
    let owner = ptr::from_ref(NSHashTable::<NSData>::class())
        .cast_mut()
        .cast::<AnyObject>();
    // Local statics have different addresses in every AU, CLAP and
    // VST3. The Objective-C runtime interns this key once per process.
    let key = Sel::register(c"rsAirwindowsImmutableCoefficientsV1")
        .name()
        .as_ptr()
        .cast();
    // SAFETY: The Foundation class object is alive throughout the process.
    if unsafe { ffi::objc_sync_enter(owner) } != 0 {
        return data;
    }
    let _guard = Guard(owner);
    // SAFETY: All accesses are serialized. Only a weak table of immutable
    // NSData is associated with this versioned, process-wide selector.
    let old = unsafe { ffi::objc_getAssociatedObject(owner, key) };
    let registry = if old.is_null() {
        let table = NSHashTable::<NSData>::weakObjectsHashTable();
        // SAFETY: The association retains the table. Neither the class nor
        // the selector or table depends on the lifetime of this Rust image.
        unsafe {
            ffi::objc_setAssociatedObject(
                owner,
                key,
                Retained::as_ptr(&table).cast_mut().cast(),
                ffi::OBJC_ASSOCIATION_RETAIN,
            );
        };
        table
    } else {
        // SAFETY: The association retains the object until at least the end of this guard.
        unsafe { Retained::retain(old.cast_mut().cast::<NSHashTable<NSData>>()) }
            .expect("a non-null registry")
    };
    match registry.member(Some(&data)) {
        Some(old) => old,
        None => {
            registry.addObject(Some(&data));
            data
        }
    }
}

/// An immutable coefficient array. Reads only dereference a slice, even
/// if the plug-in that first built the array has since been unloaded.
#[derive(Debug)]
pub struct Coefficients(Storage);

#[derive(Debug)]
enum Storage {
    Local(Box<[f64]>),
    Shared {
        values: ptr::NonNull<[f64]>,
        _owner: Retained<NSData>,
    },
}

// SAFETY: The pointer refers only to immutable bytes owned by an NSData
// copy. The owner is safe to retain and release on any thread.
unsafe impl Send for Coefficients {}
// SAFETY: All access is read-only, with a lifetime bounded by the owner.
unsafe impl Sync for Coefficients {}

impl Coefficients {
    /// A short-lived window used only to construct a phase bank.
    pub fn temporary(values: Vec<f64>) -> Self {
        Self(Storage::Local(values.into_boxed_slice()))
    }
}

impl From<Vec<f64>> for Coefficients {
    fn from(buffer: Vec<f64>) -> Self {
        // Small integer-ratio banks are cheaper to keep local.
        if buffer.len() >= 1024 {
            // SAFETY: f64 has no padding. All bytes are initialized.
            let bytes = unsafe {
                slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), size_of_val(&*buffer))
            };
            // Use a copy, never a Rust-backed deallocator that could outlive
            // this image. Drain temporary owners here even on host threads.
            let shared = intern(bytes);
            // SAFETY: Every entry is an immutable Foundation copy.
            let data = unsafe { shared.as_bytes_unchecked() };
            if data.as_ptr().cast::<f64>().is_aligned() && data == bytes {
                // SAFETY: Same extent and bit patterns as the source f64s,
                // aligned and stable for the lifetime of this retained copy.
                let values =
                    unsafe { slice::from_raw_parts(data.as_ptr().cast::<f64>(), buffer.len()) };
                return Self(Storage::Shared {
                    values: ptr::NonNull::from(values),
                    _owner: shared,
                });
            }
        }
        Self::temporary(buffer)
    }
}

impl Default for Coefficients {
    fn default() -> Self {
        Self(Storage::Local(Box::default()))
    }
}

impl Deref for Coefficients {
    type Target = [f64];

    #[inline]
    fn deref(&self) -> &Self::Target {
        match &self.0 {
            Storage::Local(data) => data,
            // SAFETY: _owner retains the immutable array for at least this borrow.
            Storage::Shared { values, .. } => unsafe { values.as_ref() },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2::rc::Weak;
    use std::sync::RwLock;

    // Foundation can temporarily retain weak members while looking up
    // unrelated data. Observe deallocation only after all such lookups
    // have drained their pools. The activation workers still run together.
    static LOOKUPS: RwLock<()> = RwLock::new(());

    #[test]
    fn shared_only_until_last_drop() {
        let _idle = LOOKUPS.write().unwrap();
        let build = || Coefficients::from(vec![7.; 3000]);
        let a = build();
        let b = build();
        let Storage::Shared { _owner, .. } = &a.0 else {
            panic!("Expected a shared buffer")
        };
        let observer = Weak::from_retained(_owner);
        assert!(ptr::eq(a.as_ptr(), b.as_ptr()));
        drop(a);
        assert!(observer.load().is_some());
        assert_eq!(b[2999], 7.);
        drop(b);
        assert!(observer.load().is_none());
    }

    #[test]
    fn sharing_requires_identical_bytes() {
        let _active = LOOKUPS.read().unwrap();
        let build = |x| {
            let mut v = vec![0.; 1200];
            v[1199] = x;
            Coefficients::from(v)
        };
        let a = build(0.);
        for x in [-0., f64::from_bits(1)] {
            let b = build(x);
            assert!(!ptr::eq(a.as_ptr(), b.as_ptr()));
            assert_eq!(b[1199].to_bits(), x.to_bits());
        }
        let small = Coefficients::from(vec![1.; 42]);
        assert!(matches!(small.0, Storage::Local(_)));
    }

    #[test]
    fn simultaneous_activations_retain_one_copy() {
        let _active = LOOKUPS.read().unwrap();
        let start = std::sync::Barrier::new(12);
        let owners = std::thread::scope(|scope| {
            let jobs: Vec<_> = (0..12)
                .map(|_| {
                    scope.spawn(|| {
                        start.wait();
                        Coefficients::from(vec![2.; 4096])
                    })
                })
                .collect();
            jobs.into_iter()
                .map(|j| j.join().expect("activation"))
                .collect::<Vec<_>>()
        });
        assert!(
            owners
                .iter()
                .all(|x| ptr::eq(x.as_ptr(), owners[0].as_ptr()))
        );
    }
}
