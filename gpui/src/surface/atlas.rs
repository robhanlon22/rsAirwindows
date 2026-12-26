//! GPUI 0.3 can spawn a detached reclaim thread both during eviction
//! and after presentation. A DAW can unload the plug-in at any time after
//! closing the view. Keep both kinds of work on the view's own thread.
use anyhow::Result;
use gpui::{AtlasKey, AtlasTextureId, AtlasTile, DevicePixels, PlatformAtlas, Size};
use gpui_renderer_wgpu::{WgpuAtlas, WgpuRenderer, wgpu};
use std::{borrow::Cow, sync::Arc};

pub(super) struct Atlas {
    inner: Arc<WgpuAtlas>,
    device: Arc<wgpu::Device>,
}

impl Atlas {
    pub(super) fn new(renderer: &WgpuRenderer, device: Arc<wgpu::Device>) -> Self {
        Self {
            inner: Arc::clone(renderer.sprite_atlas()),
            device,
        }
    }

    fn evict(&self, remove: impl FnOnce(&WgpuAtlas)) {
        // Only this editor submits to the device. Wait for its previous
        // frame on eviction (e.g. a change in glyph scale), never on the
        // audio thread or ordinary draws. GPUI's own post-removal poll
        // will now see an empty queue and skip its asynchronous path.
        if matches!(
            self.device.poll(wgpu::PollType::Wait {
                submission_index: None,
                // Do not stall the host UI on a wedged GPU.
                timeout: Some(std::time::Duration::from_millis(16)),
            }),
            Ok(wgpu::PollStatus::QueueEmpty)
        ) {
            remove(&self.inner);
        } else {
            // If the device stalls or is lost, follow GPUI's full-cache
            // recovery path. Clearing the atlas marks glyphs invalid
            // without spawning a worker when the device is still busy.
            self.inner.clear();
        }
    }
}

impl PlatformAtlas for Atlas {
    fn get_or_insert_with<'a>(
        &self,
        key: AtlasKey,
        build: &mut dyn FnMut() -> Result<Option<(Size<DevicePixels>, Cow<'a, [u8]>)>>,
    ) -> Result<Option<AtlasTile>> {
        self.inner.get_or_insert_with(key, build)
    }

    fn remove(&self, key: &AtlasKey) {
        self.evict(|atlas| atlas.remove(key));
    }

    fn remove_where(&self, predicate: &mut dyn FnMut(&AtlasKey) -> bool) {
        self.evict(|atlas| atlas.remove_where(predicate));
    }

    fn texture_bytes(&self, id: AtlasTextureId) -> usize {
        self.inner.texture_bytes(id)
    }

    fn take_glyphs_invalidated(&self) -> bool {
        self.inner.take_glyphs_invalidated()
    }
}
