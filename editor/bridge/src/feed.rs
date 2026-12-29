//! Single render writer, zero or more independent readers. The writer
//! never waits for a reader. Slow readers skip overwritten increments.
use super::Reading;
use airwindows_dsp::{Effect, console::meter::Capture};
use std::sync::{
    Arc,
    atomic::{
        AtomicU32, AtomicU64, AtomicUsize,
        Ordering::{Acquire, Relaxed, Release},
        fence,
    },
};

const CAPACITY: usize = 32;

#[derive(Debug, Default)]
struct Slot {
    version: AtomicU64,
    values: [AtomicU32; 12],
}

/// Bounded display history. A host may temporarily stall its UI thread
/// without discarding every column between two paints.
#[derive(Debug, Default)]
pub struct Feed {
    readers: AtomicUsize,
    latest: AtomicU64,
    slots: [Slot; CAPACITY],
}

impl Feed {
    /// Wrap once at activation. No allocation or host interaction when rendering.
    pub fn observe(feed: Option<&Arc<Self>>, effect: Box<dyn Effect>) -> Box<dyn Effect> {
        match feed {
            Some(feed) => Box::new(Observed {
                effect,
                feed: Arc::clone(feed),
                capture: Capture::default(),
                running: false,
            }),
            None => effect,
        }
    }

    /// Is any editor still observing this instance?
    pub fn observed(&self) -> bool {
        self.readers.load(Relaxed) > 0
    }

    /// Enable observation while this view is alive.
    pub fn subscribe(feed: Option<&Arc<Self>>) -> Reader {
        if let Some(feed) = feed {
            feed.readers.fetch_add(1, Relaxed);
        }
        Reader {
            feed: feed.cloned(),
            cursor: feed.map_or(0, |f| f.latest.load(Acquire)),
        }
    }

    /// Single writer only. Publish one complete window. In VST3 the UI
    /// component may have its own feed filled by connection messages.
    pub fn publish(&self, reading: Reading) {
        let n = self.latest.load(Relaxed).wrapping_add(1);
        let slot = &self.slots[n as usize % CAPACITY];
        slot.version.store(0, Relaxed);
        fence(Release);
        let Reading {
            peak: [a, b],
            rms: [c, d],
            slew: [e, f],
            zero: [g, h],
            lights: [i, j, k, l],
        } = reading;
        for (value, cell) in [a, b, c, d, e, f, g, h, i, j, k, l]
            .into_iter()
            .zip(&slot.values)
        {
            cell.store(value.to_bits(), Relaxed);
        }
        slot.version.store(n, Release);
        self.latest.store(n, Release);
    }
}

/// A display cursor. Start at the live edge whenever the window opens.
#[derive(Debug)]
pub struct Reader {
    feed: Option<Arc<Feed>>,
    cursor: u64,
}

impl Reader {
    /// Read up to the newest completed increment without waiting.
    pub fn drain(&mut self, mut draw: impl FnMut(Reading)) {
        let Some(feed) = &self.feed else { return };
        let latest = feed.latest.load(Acquire);
        self.cursor = self.cursor.max(latest.saturating_sub(CAPACITY as u64));
        while self.cursor < latest {
            self.cursor += 1;
            let slot = &feed.slots[self.cursor as usize % CAPACITY];
            if slot.version.load(Acquire) != self.cursor {
                continue;
            }
            let [a, b, c, d, e, f, g, h, i, j, k, l] = slot
                .values
                .each_ref()
                .map(|v| f32::from_bits(v.load(Relaxed)));
            fence(Acquire);
            if slot.version.load(Relaxed) == self.cursor {
                draw(Reading {
                    peak: [a, b],
                    rms: [c, d],
                    slew: [e, f],
                    zero: [g, h],
                    lights: [i, j, k, l],
                });
            }
        }
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        if let Some(feed) = &self.feed {
            feed.readers.fetch_sub(1, Relaxed);
        }
    }
}

struct Observed {
    effect: Box<dyn Effect>,
    feed: Arc<Feed>,
    capture: Capture,
    running: bool,
}

impl Observed {
    fn render(&mut self, f: impl FnOnce(&mut dyn Effect)) {
        if self.feed.readers.load(Relaxed) == 0 {
            self.running = false;
            f(&mut *self.effect);
            return;
        }
        if !self.running {
            self.capture = Capture::default();
            self.running = true;
        }
        if let Some(data) = self.capture.render(|| f(&mut *self.effect)) {
            self.feed.publish(data);
        }
    }
}

impl Effect for Observed {
    fn scan_block(&mut self, input: &mut dyn ExactSizeIterator<Item = [f64; 2]>) {
        self.effect.scan_block(input);
    }

    fn set_block_tail(&mut self, frames: usize) {
        self.effect.set_block_tail(frames);
    }

    fn reset(&mut self) {
        self.running = false;
        self.effect.reset();
    }

    fn process(&mut self, rate: f64, p: &[f32], l: &mut [f64], r: &mut [f64]) {
        self.render(|effect| effect.process(rate, p, l, r));
    }

    fn process_f32(&mut self, rate: f64, p: &[f32], l: &mut [f64], r: &mut [f64]) {
        self.render(|effect| effect.process_f32(rate, p, l, r));
    }

    fn process_widened_f32(&mut self, rate: f64, p: &[f32], l: &mut [f64], r: &mut [f64]) {
        self.render(|effect| effect.process_widened_f32(rate, p, l, r));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readers_neither_steal_columns_nor_replay_the_previous_view() {
        let feed = Arc::new(Feed::default());
        let mut a = Feed::subscribe(Some(&feed));
        let mut b = Feed::subscribe(Some(&feed));
        for n in 1..=50 {
            feed.publish(Reading {
                peak: [n as f32; 2],
                ..Reading::default()
            });
        }
        for reader in [&mut a, &mut b] {
            let mut peaks = Vec::new();
            reader.drain(|reading| peaks.push(reading.peak[0] as i32));
            assert_eq!(peaks, (19..=50).collect::<Vec<_>>());
            reader.drain(|_| panic!("duplicated frame"));
        }
        drop((a, b));
        assert_eq!(feed.readers.load(Relaxed), 0);
        Feed::subscribe(Some(&feed)).drain(|_| panic!("old history"));
    }
}
