//! Single-precision AUv3 rendering. No Objective-C calls or heap operations
//! in the callback. The cursor outlives resource deallocation and reactivation.
#![forbid(unsafe_code)]
use crate::{
    COUNT,
    session::{Bank, Session},
};
use airwindows_auv3_core::{Automation, Buffers, Events, RenderBlock};
use airwindows_dsp::{Effect, bypass::DryDelay, presets::ActivePreset};
use airwindows_panel::Feed;
use atomic_refcell::AtomicRefCell;
use objc2_audio_toolbox as au;
use std::sync::{Arc, SyncView, atomic::Ordering::Relaxed};

pub(super) struct Render {
    pub block: RenderBlock,
    // The kernel is Send and accessed only through an exclusive borrow.
    resources: Arc<AtomicRefCell<SyncView<Resources>>>,
}

#[derive(Default)]
struct Resources {
    active: ActivePreset,
    current: Option<(Buffers, Engine)>,
}

impl Render {
    pub(super) fn new(session: Arc<Session>) -> Self {
        let resources = Arc::new(AtomicRefCell::new(SyncView::new(Resources::default())));
        let shared = Arc::clone(&resources);
        let block = RenderBlock::new(move |request| {
            let mut slot = shared
                .try_borrow_mut()
                .map_err(|_| au::kAudioUnitErr_CannotDoInCurrentContext)?;
            let Resources { active, current } = slot.as_mut();
            let (buffers, engine) = current.as_mut().ok_or(au::kAudioUnitErr_Uninitialized)?;
            request.process(buffers, |audio, events| {
                let (bank, replaced) = session.banks.acquire(active);
                if replaced {
                    engine.automation.reset();
                }
                engine.run(&session, bank, audio, events)
            })
        });
        Self { block, resources }
    }

    pub(super) fn prepare(&self, session: &Session, rate: f64, channels: usize, max: u32) -> bool {
        let Ok(mut resources) = self.resources.try_borrow_mut() else {
            return false;
        };
        let Some(buffers) = Buffers::new(max, channels, channels) else {
            return false;
        };
        let engine = Engine {
            rate,
            effect: Feed::observe(session.feed.as_ref(), (session.desc.activate)(rate)),
            delay: DryDelay::new(session.desc.max_latency_at(rate)),
            audio: std::array::from_fn(|_| vec![0.; max as usize]),
            automation: Automation::new(),
        };
        session.rate.store(rate.to_bits(), Relaxed);
        resources.as_mut().current = Some((buffers, engine));
        true
    }

    pub(super) fn release(&self, session: &Session) {
        if let Ok(mut resources) = self.resources.try_borrow_mut()
            && let Some((_, e)) = resources.as_mut().current.take()
        {
            session.banks.latest().finish(&e.automation);
        }
    }

    pub(super) fn reset(&self, session: &Session) {
        if let Ok(mut resources) = self.resources.try_borrow_mut()
            && let Some((_, e)) = resources.as_mut().current.as_mut()
        {
            session.banks.latest().finish(&e.automation);
            e.automation.reset();
            e.delay.reset();
            e.effect.reset();
        }
    }
}

struct Engine {
    rate: f64,
    effect: Box<dyn Effect>,
    delay: DryDelay,
    audio: [Vec<f64>; 2],
    automation: Automation<COUNT>,
}

fn normal(x: f32) -> f32 {
    if x.is_normal() { x } else { 0. }
}

impl Engine {
    fn run(
        &mut self,
        session: &Session,
        bank: &Bank,
        [l, r]: [&mut [f32]; 2],
        events: Events<'_>,
    ) -> Result<(), i32> {
        let n = l.len();
        let desc = session.desc;
        let count = desc.params.len();
        self.automation.load(events, 0, |i, value| {
            (i < count && Some(i) != desc.setup_parameter() && value.is_finite())
                .then(|| (value.clamp(0., 1.), desc.menu(i).is_none()))
        })?;
        let mut params = std::array::from_fn(|i| bank.value(i));
        let [a, b] = &mut self.audio;
        let (a, b) = (&mut a[..n], &mut b[..n]);
        for i in 0..n {
            a[i] = f64::from(normal(l[i]));
            b[i] = f64::from(normal(r[i]));
        }
        let bypass = bank.bypass.load(Relaxed);
        self.delay
            .set_latency(desc.configured_latency(self.rate, |i| params[i]));
        if bypass {
            self.delay.capture(a, b, |i, dry| {
                [l[i], r[i]] = dry.map(|x| x as f32);
            });
        } else {
            self.delay.advance(a, b);
        }
        let mut changed = 0u64;
        let mut start = 0;
        for (at, i, value) in self.automation.changes(params, n) {
            // A step can cancel a ramp at its current value.
            changed |= 1 << i;
            if params[i] == value {
                continue;
            }
            if start < at {
                if start == 0 {
                    // Offer the complete sanitized callback before the
                    // first automation split overwrites either plane.
                    self.effect
                        .scan_block(&mut a.iter().zip(&*b).map(|(&x, &y)| [x, y]));
                }
                self.effect.set_block_tail(n - at);
                self.effect.process_widened_f32(
                    self.rate,
                    &params[..count],
                    &mut a[start..at],
                    &mut b[start..at],
                );
                start = at;
            }
            params[i] = value;
        }
        if start < n {
            self.effect.set_block_tail(0);
            self.effect.process_widened_f32(
                self.rate,
                &params[..count],
                &mut a[start..],
                &mut b[start..],
            );
        }
        bank.publish(changed, &params, &self.automation);
        if !bypass {
            for i in 0..n {
                l[i] = normal(a[i] as f32);
                r[i] = normal(b[i] as f32);
            }
        }
        Ok(())
    }
}
