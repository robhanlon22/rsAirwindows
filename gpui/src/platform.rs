//! The DAW owns its process, menus, windows and event loop. Expose exactly one
//! native drawing surface to GPUI. Never run another NSApplication, take over
//! the application delegate or touch the host's clipboard, menus or credentials.
use super::surface::Surface;
use anyhow::{Result, anyhow};
use futures::channel::oneshot;
use gpui::{
    Action, ActivityGuard, AnyWindowHandle, BackgroundExecutor, ClipboardItem, CursorStyle,
    DummyKeyboardMapper, ForegroundExecutor, Keymap, Menu, MenuItem, OperatingSystem,
    PathPromptOptions, Platform, PlatformDispatcher, PlatformDisplay, PlatformInfo,
    PlatformKeyboardLayout, PlatformKeyboardMapper, PlatformTarget, PlatformTextSystem,
    PlatformWindow, Priority, RunnableVariant, Task, ThermalState, WindowAppearance, WindowParams,
};
use std::{
    cell::RefCell,
    ffi::OsString,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, mpsc},
    thread::{self, ThreadId},
    time::{Duration, Instant},
};

struct Dispatcher {
    owner: ThreadId,
    sender: mpsc::Sender<(Instant, RunnableVariant)>,
}

impl PlatformDispatcher for Dispatcher {
    fn is_main_thread(&self) -> bool {
        thread::current().id() == self.owner
    }

    fn dispatch(&self, task: RunnableVariant, _: Priority) {
        self.dispatch_after(Duration::ZERO, task);
    }

    fn dispatch_on_main_thread(&self, task: RunnableVariant, _: Priority) {
        self.dispatch_after(Duration::ZERO, task);
    }

    fn dispatch_after(&self, duration: Duration, task: RunnableVariant) {
        let _ = self.sender.send((Instant::now() + duration, task));
    }

    fn spawn_realtime(&self, f: Box<dyn FnOnce() + Send>) {
        // GPUI requires this hook. Audio scheduling belongs to the DAW.
        // A view using this opt-in hook must join its own tasks before teardown.
        thread::spawn(f);
    }
}

/// All UI tasks run in the view's event loop, including delayed tasks. No
/// worker or timer may retain pointers to a plug-in after the host unloads it.
pub(super) struct Tasks {
    receiver: mpsc::Receiver<(Instant, RunnableVariant)>,
    pending: RefCell<Vec<(Instant, RunnableVariant)>>,
}

impl Tasks {
    pub(super) fn run(&self) {
        let Ok(mut pending) = self.pending.try_borrow_mut() else {
            return;
        };
        pending.extend(self.receiver.try_iter());
        let now = Instant::now();
        for (_, task) in pending.extract_if(.., |(due, _)| *due <= now) {
            task.run();
        }
    }
}

pub(super) struct Host {
    surface: Surface,
    dispatcher: Arc<Dispatcher>,
}

impl Host {
    pub(super) fn new(surface: Surface) -> (Self, Tasks) {
        let (sender, receiver) = mpsc::channel();
        let dispatcher = Arc::new(Dispatcher {
            owner: thread::current().id(),
            sender,
        });
        (
            Self {
                surface,
                dispatcher,
            },
            Tasks {
                receiver,
                pending: RefCell::default(),
            },
        )
    }
}

struct Keyboard;
impl PlatformKeyboardLayout for Keyboard {
    fn id(&self) -> &str {
        "host"
    }
    fn name(&self) -> &str {
        "Host"
    }
}

fn unavailable<T: 'static>() -> Task<Result<T>> {
    Task::ready(Err(anyhow!(
        "application service unavailable in an audio plug-in"
    )))
}

impl Platform for Host {
    fn platform_info(&self) -> PlatformInfo {
        let os = if cfg!(target_os = "macos") {
            OperatingSystem::Mac
        } else if cfg!(target_os = "windows") {
            OperatingSystem::Windows
        } else {
            OperatingSystem::Linux
        };
        PlatformInfo {
            os,
            target: PlatformTarget::Native,
        }
    }

    fn background_executor(&self) -> BackgroundExecutor {
        BackgroundExecutor::new(Arc::<Dispatcher>::clone(&self.dispatcher))
    }
    fn foreground_executor(&self) -> ForegroundExecutor {
        ForegroundExecutor::new(Arc::<Dispatcher>::clone(&self.dispatcher))
    }
    fn text_system(&self) -> Arc<dyn PlatformTextSystem> {
        crate::text_system()
    }
    fn run(&self, start: Box<dyn FnOnce()>) {
        start();
    }
    fn open_window(&self, _: AnyWindowHandle, _: WindowParams) -> Result<Box<dyn PlatformWindow>> {
        Ok(Box::new(self.surface.clone()))
    }
    fn window_appearance(&self) -> WindowAppearance {
        self.surface.appearance()
    }
    fn set_cursor_style(&self, style: CursorStyle) {
        self.surface.cursor(style);
    }

    // These facilities belong to the host. In particular, a call to quit
    // from GPUI must never terminate the user's workstation.
    fn quit(&self) {}
    fn restart(&self, _: Option<PathBuf>, _: Vec<OsString>) {}
    fn activate(&self, _: bool) {}
    fn hide(&self) {}
    fn hide_other_apps(&self) {}
    fn unhide_other_apps(&self) {}
    fn displays(&self) -> Vec<Rc<dyn PlatformDisplay>> {
        Vec::new()
    }
    fn primary_display(&self) -> Option<Rc<dyn PlatformDisplay>> {
        None
    }
    fn on_displays_changed(&self, _: Box<dyn FnMut()>) {}
    fn active_window(&self) -> Option<AnyWindowHandle> {
        None
    }
    fn open_url(&self, _: &str) {}
    fn on_open_urls(&self, _: Box<dyn FnMut(Vec<String>)>) {}
    fn register_url_scheme(&self, _: &str) -> Task<Result<()>> {
        unavailable()
    }
    fn prompt_for_paths(
        &self,
        _: PathPromptOptions,
    ) -> oneshot::Receiver<Result<Option<Vec<PathBuf>>>> {
        oneshot::channel().1
    }
    fn prompt_for_new_path(
        &self,
        _: &Path,
        _: Option<&str>,
    ) -> oneshot::Receiver<Result<Option<PathBuf>>> {
        oneshot::channel().1
    }
    fn can_select_mixed_files_and_dirs(&self) -> bool {
        false
    }
    fn reveal_path(&self, _: &Path) {}
    fn open_with_system(&self, _: &Path) {}
    fn on_quit(&self, _: Box<dyn FnMut() -> bool>) {}
    fn on_reopen(&self, _: Box<dyn FnMut()>) {}
    fn on_system_sleep(&self, _: Box<dyn FnMut()>) {}
    fn on_system_wake(&self, _: Box<dyn FnMut()>) {}
    fn set_menus(&self, _: Vec<Menu>, _: &Keymap) {}
    fn set_dock_menu(&self, _: Vec<MenuItem>, _: &Keymap) {}
    fn on_app_menu_action(&self, _: Box<dyn FnMut(&dyn Action)>) {}
    fn on_will_open_app_menu(&self, _: Box<dyn FnMut()>) {}
    fn on_validate_app_menu_command(&self, _: Box<dyn FnMut(&dyn Action) -> bool>) {}
    fn thermal_state(&self) -> ThermalState {
        ThermalState::Nominal
    }
    fn on_thermal_state_change(&self, _: Box<dyn FnMut()>) {}
    fn prevent_idle_sleep(&self, _: &str) -> Task<Result<ActivityGuard>> {
        unavailable()
    }
    fn app_path(&self) -> Result<PathBuf> {
        Err(anyhow!("no application bundle"))
    }
    fn path_for_auxiliary_executable(&self, _: &str) -> Result<PathBuf> {
        Err(anyhow!("no auxiliary executable"))
    }
    fn hide_cursor_until_mouse_moves(&self) {}
    fn is_cursor_visible(&self) -> bool {
        true
    }
    fn should_auto_hide_scrollbars(&self) -> bool {
        true
    }
    fn read_from_clipboard(&self) -> Option<ClipboardItem> {
        None
    }
    fn write_to_clipboard(&self, _: ClipboardItem) {}
    #[cfg(target_os = "macos")]
    fn read_from_find_pasteboard(&self) -> Option<ClipboardItem> {
        None
    }
    #[cfg(target_os = "macos")]
    fn write_to_find_pasteboard(&self, _: ClipboardItem) {}
    #[cfg(target_os = "linux")]
    fn read_from_primary(&self) -> Option<ClipboardItem> {
        None
    }
    #[cfg(target_os = "linux")]
    fn write_to_primary(&self, _: ClipboardItem) {}
    fn write_credentials(&self, _: &str, _: &str, _: &[u8]) -> Task<Result<()>> {
        unavailable()
    }
    fn read_credentials(&self, _: &str) -> Task<Result<Option<(String, Vec<u8>)>>> {
        unavailable()
    }
    fn delete_credentials(&self, _: &str) -> Task<Result<()>> {
        unavailable()
    }
    fn keyboard_layout(&self) -> Box<dyn PlatformKeyboardLayout> {
        Box::new(Keyboard)
    }
    fn keyboard_mapper(&self) -> Rc<dyn PlatformKeyboardMapper> {
        Rc::new(DummyKeyboardMapper)
    }
    fn on_keyboard_layout_change(&self, _: Box<dyn FnMut()>) {}
}
