//! Bounded sample-offset automation for a single VST3 process call.
//!
//! Start one [`Track`] per queue. Read each queue at frame zero, then at
//! the earliest next boundary across tracks. Zero frames flush the queues.
//! No host references or heap allocations are retained in a track.
use vst3::{
    ComRef,
    Steinberg::{
        Vst::{IParamValueQueue, IParamValueQueueTrait},
        kResultOk,
    },
};

/// How a parameter consumes points in a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Mode {
    /// Interpolate from the previous value to the last point at each offset.
    Continuous,
    /// Hold each value until the next point.
    Discrete,
    /// Use the final valid value for the entire block.
    Setup,
}

/// Product-specific mapping for one block. Called on the audio thread.
pub trait Parameters {
    /// Return `None` for IDs this product does not accept.
    fn mode(&self, id: u32) -> Option<Mode>;
    /// Return the normalized value preceding the block for an accepted ID.
    fn normalized(&self, id: u32) -> f64;
}

/// Cache a future automation point by value. Never retain a host queue.
#[derive(Clone, Copy, Debug)]
enum Cursor {
    Start,
    Pending {
        id: u32,
        points: i32,
        index: i32,
        offset: usize,
        value: f64,
        // Previous point offset + 1, including zero for the implicit point.
        origin: usize,
        start: f64,
        continuous: bool,
        lookahead: Option<(usize, f64)>,
    },
    Done,
}

/// A single queue's position and latest update, stored entirely by value.
#[derive(Clone, Copy, Debug)]
pub struct Track {
    cursor: Cursor,
    update: Option<(u32, f64)>,
}

impl Track {
    /// Reset all active tracks to this value at the start of every call.
    pub const START: Self = Self {
        cursor: Cursor::Start,
        update: None,
    };

    /// Read the next changes through frame `at` in a block of `frames` samples.
    /// Borrow the same host queue for this track throughout the current block.
    /// The closure is skipped while interpolating between cached points.
    pub fn advance<'call>(
        &mut self,
        state: &impl Parameters,
        at: usize,
        frames: usize,
        borrow: impl FnOnce() -> Option<ComRef<'call, IParamValueQueue>>,
    ) {
        self.advance_by(
            state,
            at,
            frames,
            borrow,
            |queue| {
                // SAFETY: These accessors take only the live borrowed queue.
                unsafe { (queue.getParameterId(), queue.getPointCount()) }
            },
            |queue, i| {
                let mut offset = 0;
                let mut value = 0.0;
                // SAFETY: i is within the reported point count, and the
                // two local output slots are valid throughout the call.
                let status = unsafe { queue.getPoint(i, &raw mut offset, &raw mut value) };
                (status == kResultOk).then_some((offset, value))
            },
        );
    }

    /// Read a queue through independent accessors for its header and points.
    /// The header supplies the parameter ID and point count. A missing point
    /// is skipped without discarding subsequent changes.
    pub fn advance_by<Q>(
        &mut self,
        state: &impl Parameters,
        at: usize,
        frames: usize,
        borrow: impl FnOnce() -> Option<Q>,
        metadata: impl FnOnce(&Q) -> (u32, i32),
        point: impl FnMut(&Q, i32) -> Option<(i32, f64)>,
    ) {
        (self.cursor, self.update) =
            read_queue(state, self.cursor, at, frames, borrow, metadata, point);
    }

    /// The normalized update at the latest boundary. Products may read all
    /// queues before publishing any changes to the rest of the host.
    #[must_use]
    pub const fn update(&self) -> Option<(u32, f64)> {
        self.update
    }

    /// Next frame requiring an update after advancing at `at`, if any.
    #[must_use]
    pub fn next_boundary(&self, at: usize) -> Option<usize> {
        if let Cursor::Pending {
            offset,
            start,
            value,
            continuous,
            ..
        } = self.cursor
        {
            Some(if continuous && start != value {
                at.saturating_add(1)
            } else {
                offset
            })
        } else {
            None
        }
    }
}

fn interpolate(cursor: Cursor, at: usize) -> (Cursor, Option<(u32, f64)>) {
    let Cursor::Pending {
        id,
        start,
        origin,
        value,
        offset,
        continuous: true,
        ..
    } = cursor
    else {
        return (cursor, None);
    };
    let fraction = (at + 1 - origin) as f64 / (offset + 1 - origin) as f64;
    (cursor, Some((id, start + (value - start) * fraction)))
}

// Consume every point at most once. Keep one extra continuous endpoint
// to resolve duplicate offsets *before* interpolating toward the winner.
// Discrete queues use sample-and-hold, including bypass. A setup change
// applies to the entire callback, even when sent as a last-sample point.
fn read_queue<Q>(
    state: &impl Parameters,
    cursor: Cursor,
    at: usize,
    n: usize,
    borrow: impl FnOnce() -> Option<Q>,
    metadata: impl FnOnce(&Q) -> (u32, i32),
    mut point: impl FnMut(&Q, i32) -> Option<(i32, f64)>,
) -> (Cursor, Option<(u32, f64)>) {
    let (queue, id, points, first, mut current, mut future) = match cursor {
        Cursor::Start => {
            let Some(queue) = borrow() else {
                return (Cursor::Done, None);
            };
            let (id, points) = metadata(&queue);
            (Some(queue), id, points, 0, None, None)
        }
        Cursor::Pending { offset, .. } if at < offset => return interpolate(cursor, at),
        Cursor::Pending {
            id,
            points,
            index,
            offset,
            value,
            lookahead,
            ..
        } => {
            if index + 1 == points && lookahead.is_none() {
                return (Cursor::Done, Some((id, value)));
            }
            (
                borrow(),
                id,
                points,
                index + 1,
                Some((offset, value)),
                lookahead,
            )
        }
        Cursor::Done => return (Cursor::Done, None),
    };
    let Some(mode) = state.mode(id) else {
        return (Cursor::Done, None);
    };
    let setup = mode == Mode::Setup;
    let continuous = mode == Mode::Continuous;
    let mut last = first - 1;
    let mut lookahead = None;
    if let Some(queue) = queue {
        for index in first..points {
            last = index;
            let Some((offset, value)) = point(&queue, index) else {
                continue;
            };
            let offset = offset as usize;
            if !value.is_finite() || (n > 0 && offset >= n) {
                continue;
            }
            let value = value.clamp(0., 1.);
            if setup || n == 0 || offset <= at {
                current = Some((offset, value));
            } else if future.is_some_and(|(end, _)| offset > end) {
                lookahead = Some((offset, value));
                break;
            } else {
                future = Some((offset, value));
                if !continuous {
                    break;
                }
            }
        }
    }
    let update = current.map(|(_, value)| (id, value));
    let Some((offset, value)) = future else {
        return (Cursor::Done, update);
    };
    let (origin, start) = current.map_or_else(|| (0, state.normalized(id)), |(i, v)| (i + 1, v));
    let next = Cursor::Pending {
        id,
        points,
        index: last,
        offset,
        value,
        start,
        origin,
        continuous,
        lookahead,
    };
    if current.is_none() {
        interpolate(next, at)
    } else {
        (next, update)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Mapping;

    impl Parameters for Mapping {
        fn mode(&self, id: u32) -> Option<Mode> {
            match id {
                1 => Some(Mode::Continuous),
                4 => Some(Mode::Discrete),
                8 => Some(Mode::Setup),
                _ => None,
            }
        }

        fn normalized(&self, _: u32) -> f64 {
            0.0
        }
    }

    #[test]
    fn sparse_ids_share_boundaries_without_rereading_points() {
        let ids = [1, 4, 8, 7];
        let points = [
            [(3, 0.5), (3, 1.0)],
            [(1, 0.25), (2, 0.75)],
            [(1, 1.0), (3, 0.5)],
            [(0, 0.1), (3, 0.2)],
        ];
        let mut reads = [[0; 2]; 4];
        let mut tracks = [Track::START; 4];
        for at in 0..4 {
            let mut next = 4;
            for (i, track) in tracks.iter_mut().enumerate() {
                track.advance_by(
                    &Mapping,
                    at,
                    4,
                    || Some(()),
                    |()| (ids[i], 2),
                    |(), index| {
                        reads[i][index as usize] += 1;
                        Some(points[i][index as usize])
                    },
                );
                next = next.min(track.next_boundary(at).unwrap_or(4));
            }
            assert_eq!(next, at + 1);
            assert_eq!(tracks[0].update(), Some((1, (at + 1) as f64 / 4.0)));
            assert_eq!(
                tracks[1].update(),
                [None, Some((4, 0.25)), Some((4, 0.75)), None][at]
            );
            assert_eq!(tracks[2].update(), (at == 0).then_some((8, 0.5)));
            assert_eq!(tracks[3].update(), None);
        }
        assert_eq!(reads, [[1, 1], [1, 1], [1, 1], [0, 0]]);
    }
}
