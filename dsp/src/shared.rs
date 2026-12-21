//! Immutable coefficients shared only while processors are alive.
//! A static owning a heap buffer would strand it on module unload.
#[cfg(all(target_os = "macos", feature = "process-tables"))]
pub(crate) use airwindows_tables::Coefficients;
#[cfg(not(all(target_os = "macos", feature = "process-tables")))]
pub(crate) type Coefficients = Box<[f64]>;

use std::sync::{Arc, RwLock, Weak};

// Rust's native RwLock stores its state inline on our macOS target.
// The first use of a static Mutex there leaves a 64-byte allocation.
// Only setup and the final drop take the lock. Audio uses the live Arc.
#[derive(Debug)]
pub(crate) struct Cache<T: 'static>(RwLock<Weak<Shared<T>>>);

#[derive(Debug)]
pub(crate) struct Shared<T: 'static> {
    cache: &'static Cache<T>,
    value: T,
}

impl<T> Cache<T> {
    pub(crate) const fn new() -> Self {
        Self(RwLock::new(Weak::new()))
    }

    // Setup and final release only. A contended blocking lock on
    // Darwin initializes thread-local parking state in each dylib.
    // Late in a large session dyld can abort the process at that first
    // access. Retry without joining the wait queue. Sleep between
    // attempts because another instance may be building the whole bank.
    fn entry(&self) -> std::sync::RwLockWriteGuard<'_, Weak<Shared<T>>> {
        #[cfg(target_vendor = "apple")]
        loop {
            match self.0.try_write() {
                Ok(guard) => return guard,
                Err(std::sync::TryLockError::Poisoned(e)) => return e.into_inner(),
                Err(std::sync::TryLockError::WouldBlock) => {
                    std::thread::sleep(std::time::Duration::from_micros(50));
                }
            }
        }
        #[cfg(not(target_vendor = "apple"))]
        self.0
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(crate) fn acquire(&'static self, build: impl FnOnce() -> T) -> Arc<Shared<T>> {
        let mut entry = self.entry();
        if let Some(existing) = entry.upgrade() {
            return existing;
        }
        let owner = Arc::new(Shared {
            cache: self,
            value: build(),
        });
        *entry = Arc::downgrade(&owner);
        owner
    }
}

impl<T> std::ops::Deref for Shared<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

#[cfg(test)]
impl<T> Shared<T> {
    pub(crate) fn lock_setup(&self) -> impl Drop + '_ {
        self.cache.entry()
    }
}

impl<T> Drop for Shared<T> {
    fn drop(&mut self) {
        // Release the weak control block too. Another instance may have
        // installed a replacement since our strong count reached zero.
        let mut entry = self.cache.entry();
        if std::ptr::eq(entry.as_ptr(), self) {
            *entry = Weak::new();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent_instances_share_coefficients_until_the_last_drop() {
        static SLOT: Cache<Vec<u8>> = Cache::new();
        let start = std::sync::Barrier::new(12);
        let owners = std::thread::scope(|scope| {
            let jobs: Vec<_> = (0..12)
                .map(|_| {
                    scope.spawn(|| {
                        start.wait();
                        SLOT.acquire(|| vec![0; 2048])
                    })
                })
                .collect();
            jobs.into_iter()
                .map(|j| j.join().unwrap())
                .collect::<Vec<_>>()
        });
        assert!(owners.iter().all(|t| Arc::ptr_eq(t, &owners[0])));
        let observer = Arc::downgrade(&owners[0]);
        drop(owners);
        assert!(observer.upgrade().is_none());
        assert!(Weak::ptr_eq(&SLOT.0.read().unwrap(), &Weak::new()));
    }
}
