//! PlatformWindow for a DAW-provided parent. Baseview owns the native view
//! lifetime. GPUI owns all scene construction, hit testing, fonts and rendering.
use anyhow::Result;
use baseview::{MouseCursor, WindowContext, WindowSize};
use futures::channel::oneshot;
use gpui::{
    Bounds, Capslock, CursorStyle, DevicePixels, DispatchEventResult, Modifiers, Pixels,
    PlatformAtlas, PlatformDisplay, PlatformInput, PlatformInputHandler, PlatformWindow, Point,
    PromptButton, PromptLevel, RequestFrameOptions, Scene, Size, WindowAppearance,
    WindowBackgroundAppearance, WindowBounds, WindowControlArea, WindowVisibility, px, size,
};
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

#[cfg(not(target_os = "macos"))]
mod atlas;

#[cfg(target_os = "macos")]
use gpui_platform_apple::metal_renderer::MetalRenderer as Renderer;
#[cfg(not(target_os = "macos"))]
use gpui_renderer_wgpu::{WgpuRenderer as Renderer, WgpuSurfaceConfig};

#[cfg(target_os = "macos")]
fn renderer(ctx: &WindowContext) -> Result<(Renderer, Arc<dyn PlatformAtlas>)> {
    let raw_window_handle::RawWindowHandle::AppKit(handle) = ctx.window_handle()?.as_raw() else {
        anyhow::bail!("expected a macOS view");
    };
    let renderer = Renderer::new(Default::default(), false, false)?;
    // SAFETY: Baseview provides its live NSView on the main thread for the
    // duration of this callback. AppKit retains the layer, never the Rust view.
    let view = unsafe { handle.ns_view.cast::<objc2_app_kit::NSView>().as_ref() };
    // This is the backing layer of the child itself. AppKit sizes it with the
    // view. Tracking the parent layer as well would apply each resize twice.
    if let Some(layer) = renderer.layer() {
        view.setLayer(Some(layer));
        view.setWantsLayer(true);
        layer.setAutoresizingMask(objc2_quartz_core::CAAutoresizingMask::LayerNotSizable);
    } else {
        anyhow::bail!("Metal did not create a backing layer");
    }
    view.setHidden(true);
    let atlas = Arc::clone(renderer.sprite_atlas());
    Ok((renderer, atlas))
}

#[cfg(not(target_os = "macos"))]
fn config(ctx: &WindowContext) -> WgpuSurfaceConfig {
    WgpuSurfaceConfig {
        size: device_size(ctx.size()),
        transparent: false,
        preferred_present_mode: None,
    }
}

#[cfg(windows)]
fn renderer(ctx: &WindowContext) -> Result<(Renderer, Arc<dyn PlatformAtlas>)> {
    use gpui_renderer_wgpu::wgpu::Backends;

    // Never create a WGL instance, even when probing adapters. wgpu-hal
    // retains a window procedure and posts shutdown to a detached thread.
    // Either can execute after a host unloads the plug-in DLL.
    renderer_for(ctx, Backends::VULKAN).or_else(|first| {
        renderer_for(ctx, Backends::DX12).map_err(|second| {
            anyhow::anyhow!("Vulkan failed ({first:#}), Direct3D 12 failed ({second:#})")
        })
    })
}

#[cfg(not(any(windows, target_os = "macos")))]
fn renderer(ctx: &WindowContext) -> Result<(Renderer, Arc<dyn PlatformAtlas>)> {
    let window = ctx.platform_handle();
    let gpu = gpui_renderer_wgpu::GpuContext::default();
    let renderer = Renderer::new(Rc::clone(&gpu), &window, config(ctx), None)?;
    // Mesa's software Vulkan path can report successful presentation to
    // a black X11 child. Keep GPUI's normal hardware choice. On llvmpipe,
    // select EGL locally without altering the DAW's loader environment.
    #[cfg(target_os = "linux")]
    if gpu.borrow().as_ref().is_some_and(|device| {
        use gpui_renderer_wgpu::wgpu::{Backend, DeviceType};
        let adapter = device.adapter.get_info();
        adapter.backend == Backend::Vulkan
            && adapter.device_type == DeviceType::Cpu
            && adapter.name.starts_with("llvmpipe")
    }) {
        drop(renderer);
        drop(gpu);
        return renderer_for(ctx, gpui_renderer_wgpu::wgpu::Backends::GL);
    }
    let gpu = gpu.borrow();
    let context = gpu
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("GPUI did not create a device"))?;
    let atlas = atlas::Atlas::new(&renderer, Arc::clone(&context.device));
    Ok((renderer, Arc::new(atlas)))
}

#[cfg(any(target_os = "linux", windows))]
fn renderer_for(
    ctx: &WindowContext,
    backends: gpui_renderer_wgpu::wgpu::Backends,
) -> Result<(Renderer, Arc<dyn PlatformAtlas>)> {
    use gpui_renderer_wgpu::{WgpuContext, wgpu};
    let window = ctx.platform_handle();
    let config = config(ctx);
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends,
        ..wgpu::InstanceDescriptor::new_with_display_handle(Box::new(window.clone()))
    });
    let surface = instance.create_surface(window.clone())?;
    let context = WgpuContext::new(instance, &surface, &config, None)?;
    drop(surface);
    let device = Arc::clone(&context.device);
    let renderer = Renderer::new(Rc::new(RefCell::new(Some(context))), &window, config, None)?;
    let atlas = atlas::Atlas::new(&renderer, device);
    Ok((renderer, Arc::new(atlas)))
}

fn device_size(s: WindowSize) -> Size<DevicePixels> {
    size(
        DevicePixels(s.physical.width.max(1) as i32),
        DevicePixels(s.physical.height.max(1) as i32),
    )
}

type FrameCallback = Box<dyn FnMut(RequestFrameOptions)>;
type ResizeCallback = Box<dyn FnMut(Size<Pixels>, f32)>;
type InputCallback = Box<dyn FnMut(PlatformInput) -> DispatchEventResult>;

struct State {
    ctx: WindowContext,
    renderer: RefCell<Renderer>,
    atlas: Arc<dyn PlatformAtlas>,
    dimensions: Cell<WindowSize>,
    appearance: Cell<WindowAppearance>,
    sampled: Cell<Instant>,
    appearance_changed: RefCell<Option<Box<dyn FnMut()>>>,
    mouse: Cell<Point<Pixels>>,
    #[cfg(not(target_os = "macos"))]
    retry_draw: Cell<bool>,
    frame: RefCell<Option<FrameCallback>>,
    resize: RefCell<Option<ResizeCallback>>,
    input: RefCell<Option<InputCallback>>,
}

impl Drop for State {
    fn drop(&mut self) {
        self.renderer.get_mut().destroy();
    }
}

#[derive(Clone)]
/// A GPUI child surface for a custom scene renderer. Its platform window
/// handles the device scale, backing layer, sprite atlas and GPU lifetime.
pub struct Surface(Rc<State>);

impl std::fmt::Debug for Surface {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Surface")
            .field("size", &self.size())
            .finish_non_exhaustive()
    }
}

impl Surface {
    /// Current logical and physical dimensions of the child.
    pub fn size(&self) -> WindowSize {
        self.0.dimensions.get()
    }

    /// Baseview context for requesting paint or keyboard focus.
    pub fn context(&self) -> &WindowContext {
        &self.0.ctx
    }

    pub(super) fn new(ctx: WindowContext) -> Result<Self> {
        let dimensions = ctx.size();
        let (renderer, atlas) = renderer(&ctx)?;
        let surface = Self(Rc::new(State {
            renderer: RefCell::new(renderer),
            atlas,
            appearance: Cell::new(
                crate::appearance::current(&ctx).unwrap_or(WindowAppearance::Dark),
            ),
            sampled: Cell::new(Instant::now()),
            appearance_changed: RefCell::default(),
            ctx,
            dimensions: Cell::new(dimensions),
            mouse: Cell::default(),
            #[cfg(not(target_os = "macos"))]
            retry_draw: Cell::new(false),
            frame: RefCell::default(),
            resize: RefCell::default(),
            input: RefCell::default(),
        }));
        surface.resized(dimensions);
        Ok(surface)
    }

    // Reuse the child's UI timer. Desktop notifications must never outlive
    // the plug-in, and opening an editor must not change the host's theme.
    pub(super) fn refresh_appearance(&self, showing: bool) {
        let interval = if cfg!(target_os = "linux") {
            1_000
        } else {
            250
        };
        if !showing && self.0.sampled.get().elapsed() < Duration::from_millis(interval) {
            return;
        }
        self.0.sampled.set(Instant::now());
        if let Some(next) = crate::appearance::current(self.context())
            && next != self.0.appearance.get()
            && let Ok(mut observer) = self.0.appearance_changed.try_borrow_mut()
        {
            self.0.appearance.set(next);
            if let Some(changed) = observer.as_mut() {
                changed();
            }
            self.0.ctx.request_redraw();
        }
    }

    #[cfg(target_os = "macos")]
    pub(super) fn show_child(&self, show: bool) {
        // Baseview's show/hide only acts on top-level NSWindows on macOS.
        if let Ok(handle) = self.0.ctx.window_handle()
            && let raw_window_handle::RawWindowHandle::AppKit(child) = handle.as_raw()
        {
            // SAFETY: The WindowContext owns this live view for this main-thread callback.
            let view = unsafe { child.ns_view.cast::<objc2_app_kit::NSView>().as_ref() };
            view.setHidden(!show);
        }
    }

    // Swapchain reconfiguration and temporary occlusion can discard the
    // only frame of a static editor. Retry on the next visible tick.
    #[cfg(not(target_os = "macos"))]
    pub(super) fn retry(&self) {
        if self.0.retry_draw.replace(false) {
            self.0.ctx.request_redraw();
        }
    }

    pub(super) fn cursor(&self, style: CursorStyle) {
        let cursor = if style == CursorStyle::PointingHand {
            MouseCursor::Hand
        } else {
            MouseCursor::Default
        };
        let _ = self.0.ctx.set_mouse_cursor(cursor);
    }

    pub(super) fn frame(&self) {
        if let Ok(mut callback) = self.0.frame.try_borrow_mut()
            && let Some(f) = callback.as_mut()
        {
            f(RequestFrameOptions {
                require_presentation: true,
                ..Default::default()
            });
        }
    }

    pub(super) fn send_input(&self, event: PlatformInput) {
        if let PlatformInput::MouseMove(e) = &event {
            self.0.mouse.set(e.position);
        }
        if let Ok(mut callback) = self.0.input.try_borrow_mut()
            && let Some(f) = callback.as_mut()
        {
            f(event);
        }
    }

    pub(super) fn resized(&self, dimensions: WindowSize) {
        self.0.dimensions.set(dimensions);
        {
            let mut renderer = self.0.renderer.borrow_mut();
            #[cfg(target_os = "macos")]
            if let Some(layer) = renderer.layer() {
                layer.setContentsScale(dimensions.scale_factor);
            }
            renderer.update_drawable_size(device_size(dimensions));
        }
        if let Some(f) = self.0.resize.borrow_mut().as_mut() {
            f(self.content_size(), self.scale_factor());
        }
    }
}

impl HasWindowHandle for Surface {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.0.ctx.window_handle()
    }
}
impl HasDisplayHandle for Surface {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        self.0.ctx.display_handle()
    }
}

impl PlatformWindow for Surface {
    fn gpu_specs(&self) -> Option<gpui::GpuSpecs> {
        None
    }
    fn update_ime_position(&self, _: Bounds<Pixels>) {}
    fn bounds(&self) -> Bounds<Pixels> {
        Bounds::new(Point::default(), self.content_size())
    }
    fn window_bounds(&self) -> WindowBounds {
        WindowBounds::Windowed(self.bounds())
    }
    fn content_size(&self) -> Size<Pixels> {
        let s = self.0.dimensions.get().logical;
        size(px(s.width as f32), px(s.height as f32))
    }
    fn resize(&mut self, size: Size<Pixels>) {
        let _ = self.0.ctx.resize(baseview::dpi::LogicalSize::new(
            f64::from(size.width),
            f64::from(size.height),
        ));
    }
    fn scale_factor(&self) -> f32 {
        self.0.dimensions.get().scale_factor as f32
    }
    fn appearance(&self) -> WindowAppearance {
        self.0.appearance.get()
    }
    fn display(&self) -> Option<Rc<dyn PlatformDisplay>> {
        None
    }
    fn mouse_position(&self) -> Point<Pixels> {
        self.0.mouse.get()
    }
    fn modifiers(&self) -> Modifiers {
        Modifiers::default()
    }
    fn capslock(&self) -> Capslock {
        Capslock::default()
    }
    fn is_active(&self) -> bool {
        true
    }
    fn visibility(&self) -> WindowVisibility {
        WindowVisibility::Visible
    }
    fn is_hovered(&self) -> bool {
        self.bounds().contains(&self.mouse_position())
    }
    fn background_appearance(&self) -> WindowBackgroundAppearance {
        WindowBackgroundAppearance::Opaque
    }
    fn on_request_frame(&self, callback: FrameCallback) {
        self.0.frame.replace(Some(callback));
    }
    fn on_input(&self, callback: InputCallback) {
        self.0.input.replace(Some(callback));
    }
    fn on_resize(&self, callback: ResizeCallback) {
        self.0.resize.replace(Some(callback));
    }
    fn draw(&self, scene: &Scene) {
        let mut renderer = self.0.renderer.borrow_mut();
        #[cfg(target_os = "macos")]
        renderer.draw(scene);
        #[cfg(not(target_os = "macos"))]
        {
            // Consume GPUI's second reclaim trigger, including after
            // its own error recovery clears the atlas between draws.
            renderer.sprite_atlas().take_dropped_textures();
            let drawn = renderer.draw(scene);
            self.0.retry_draw.set(renderer.needs_redraw() || !drawn);
        }
    }
    fn schedule_frame(&self) {
        self.0.ctx.request_redraw();
    }
    fn frame_waker(&self) -> Option<Rc<dyn Fn()>> {
        let context = self.0.ctx.clone();
        Some(Rc::new(move || context.request_redraw()))
    }
    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        Arc::clone(&self.0.atlas)
    }
    fn is_subpixel_rendering_supported(&self) -> bool {
        false
    }

    // Window management, keyboard focus and text entry belong to the DAW.
    fn is_maximized(&self) -> bool {
        false
    }
    fn set_input_handler(&mut self, _: PlatformInputHandler) {}
    fn take_input_handler(&mut self) -> Option<PlatformInputHandler> {
        None
    }
    fn prompt(
        &self,
        _: PromptLevel,
        _: &str,
        _: Option<&str>,
        _: &[PromptButton],
    ) -> Option<oneshot::Receiver<usize>> {
        None
    }
    fn activate(&self) {}
    fn set_title(&mut self, _: &str) {}
    fn set_background_appearance(&self, _: WindowBackgroundAppearance) {}
    fn minimize(&self) {}
    fn zoom(&self) {}
    fn toggle_fullscreen(&self) {}
    fn is_fullscreen(&self) -> bool {
        false
    }
    fn on_active_status_change(&self, _: Box<dyn FnMut(bool)>) {}
    fn on_visibility_change(&self, _: Box<dyn FnMut(WindowVisibility)>) {}
    fn on_hover_status_change(&self, _: Box<dyn FnMut(bool)>) {}
    fn on_moved(&self, _: Box<dyn FnMut()>) {}
    fn on_display_changed(&self, _: Box<dyn FnMut()>) {}
    fn on_should_close(&self, _: Box<dyn FnMut() -> bool>) {}
    fn on_hit_test_window_control(&self, _: Box<dyn FnMut() -> Option<WindowControlArea>>) {}
    fn on_close(&self, _: Box<dyn FnOnce()>) {}
    fn on_appearance_changed(&self, callback: Box<dyn FnMut()>) {
        *self.0.appearance_changed.borrow_mut() = Some(callback);
    }
    #[cfg(target_os = "windows")]
    fn get_raw_handle(&self) -> windows::Win32::Foundation::HWND {
        if let Ok(handle) = self.window_handle()
            && let raw_window_handle::RawWindowHandle::Win32(win) = handle.as_raw()
        {
            return windows::Win32::Foundation::HWND(win.hwnd.get() as *mut _);
        }
        windows::Win32::Foundation::HWND::default()
    }
}
