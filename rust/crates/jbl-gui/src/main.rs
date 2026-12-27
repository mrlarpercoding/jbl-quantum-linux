// JBL Quantum GUI — tray icon + control window.
//
// Architecture: own the winit event loop (`EventLoop<eframe::UserEvent>`) and drive eframe
// through `create_native`, wrapped in `JblHandler` (an `ApplicationHandler`) so we can:
//   * exit on `WindowEvent::CloseRequested` (the compositor owns window mapping on Wayland:
//     winit's `set_visible` is a no-op and `is_visible()` always returns `None`, so
//     hide-to-tray is impossible here — closing the window quits the process),
//   * poll the tray-icon channels in `about_to_wait` and route Show/Quit,
//   * keep a wake floor so tray clicks are noticed while the UI is idle.
// Tray backend: tray-icon "ksni" (pure D-Bus worker thread, no GTK/libappindicator).

mod app;
mod eq;
mod logo;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::{CreationContext, NativeOptions};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIconBuilder, TrayIconEvent};
use winit::application::ApplicationHandler;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

/// How often we wake to poll tray events (ms). Tray clicks are user-initiated and rare, so a
/// small floor keeps the app responsive while idle/hidden without busy-spinning.
const TRAY_POLL_MS: u64 = 150;

fn main() -> eframe::Result {
    // --- tray icon (KSNI) ---------------------------------------------------
    let (rgba, w, h) = logo::decode_logo();
    let icon = Icon::from_rgba(rgba, w as u32, h as u32).map_err(|e| einto("tray icon", e))?;

    let menu = Menu::new();
    let show_item = MenuItem::with_id("show_hide", "Show / Hide", true, None);
    let quit_item = MenuItem::with_id("quit", "Quit", true, None);
    menu.append_items(&[&show_item, &quit_item])
        .map_err(|e| einto("menu", e))?;

    let _tray = TrayIconBuilder::new()
        .with_tooltip("JBL Quantum")
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false) // left-click toggles the window; right-click opens the menu
        .with_menu_on_right_click(true)
        .build()
        .map_err(|e| einto("tray build", e))?;
    // Keep `_tray` alive for the process lifetime (dropping it removes the icon).

    // --- event loop + shared state -----------------------------------------
    let event_loop = EventLoop::<eframe::UserEvent>::with_user_event().build()?;

    // The real winit window, captured when eframe creates it, so the handler can
    // hide/show it for the tray and close->tray.
    let window_slot: Arc<Mutex<Option<Arc<Window>>>> = Arc::new(Mutex::new(None));
    let quit = Arc::new(AtomicBool::new(false));
    let close_to_tray = Arc::new(AtomicBool::new(app::load_close_to_tray()));

    let ws = window_slot.clone();
    let quit_for_app = quit.clone();
    let ctt_for_app = close_to_tray.clone();
    let app_creator = Box::new(move |cc: &CreationContext<'_>| {
        if let Some(win) = cc.winit_window() {
            *ws.lock().expect("window slot") = Some(win.clone());
        }
        Ok(Box::new(app::JblApp::new(
            cc,
            quit_for_app.clone(),
            ctt_for_app.clone(),
        )) as Box<dyn eframe::App>)
    });

    // Same logo for the window/taskbar icon (tray already uses it).
    let (icon_rgba, icon_w, icon_h) = logo::decode_logo();
    let inner = eframe::create_native(
        "JBL Quantum",
        NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_title("JBL Quantum")
                .with_icon(eframe::egui::IconData {
                    rgba: icon_rgba,
                    width: icon_w as u32,
                    height: icon_h as u32,
                })
                .with_inner_size([760.0, 600.0])
                .with_min_inner_size([640.0, 480.0]),
            ..Default::default()
        },
        app_creator,
        &event_loop,
    );

    let mut handler = JblHandler {
        inner,
        window_slot,
        quit,
        close_to_tray,
    };

    event_loop.run_app(&mut handler)?;
    Ok(())
}

/// Wraps eframe's application handler. Everything is delegated to eframe except:
/// close (we hide instead of exit) and tray polling (added to `about_to_wait`).
struct JblHandler {
    inner: eframe::EframeWinitApplication<'static>,
    window_slot: Arc<Mutex<Option<Arc<Window>>>>,
    quit: Arc<AtomicBool>,
    close_to_tray: Arc<AtomicBool>,
}

impl ApplicationHandler<eframe::UserEvent> for JblHandler {
    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        self.inner.new_events(event_loop, cause);
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.inner.resumed(event_loop);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        // X button: quit, unless "Close to tray" is enabled. On Wayland winit
        // cannot hide/unmap a window (`set_visible` is a no-op,
        // `is_visible()` returns `None`), so hiding only takes effect on X11;
        // on Wayland the process stays alive and the tray icon re-focuses the
        // window. Exit directly instead of forwarding when quitting: eframe's
        // destroy path is not needed for a clean shutdown.
        if matches!(event, WindowEvent::CloseRequested) {
            if self.close_to_tray.load(Ordering::Relaxed) {
                if let Some(win) = self.window_slot.lock().expect("window slot").as_ref() {
                    win.set_visible(false);
                }
                return;
            }
            self.quit.store(true, Ordering::Relaxed);
            event_loop.exit();
            return;
        }
        self.inner.window_event(event_loop, window_id, event);
    }

    fn device_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        device_id: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        self.inner.device_event(event_loop, device_id, event);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: eframe::UserEvent) {
        self.inner.user_event(event_loop, event);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // In-window Quit button sets this flag; exit even if eframe's own
        // close handling is still draining.
        if self.quit.load(Ordering::Relaxed) {
            event_loop.exit();
            return;
        }
        self.inner.about_to_wait(event_loop);
        self.poll_tray(event_loop);
        // Wake floor: notice tray clicks even when the window is hidden or the UI is idle.
        event_loop.set_control_flow(ControlFlow::WaitUntil(
            Instant::now() + Duration::from_millis(TRAY_POLL_MS),
        ));
    }

    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        self.inner.suspended(event_loop);
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        self.inner.exiting(event_loop);
    }

    fn memory_warning(&mut self, event_loop: &ActiveEventLoop) {
        self.inner.memory_warning(event_loop);
    }
}

impl JblHandler {
    fn poll_tray(&self, event_loop: &ActiveEventLoop) {
        // Tray icon clicks (left-click = show/focus the window). There is no
        // hide branch: Wayland cannot unmap the window from here.
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click { button, .. } = ev {
                if button == tray_icon::MouseButton::Left {
                    self.show_window();
                }
            }
        }
        // Tray menu items.
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            match ev.id().0.as_str() {
                "show_hide" => self.show_window(),
                "quit" => {
                    self.quit.store(true, Ordering::Relaxed);
                    event_loop.exit();
                }
                _ => {}
            }
        }
    }

    fn show_window(&self) {
        if let Some(win) = self.window_slot.lock().expect("window slot").as_ref() {
            win.set_visible(true);
            win.focus_window();
            win.request_redraw();
        }
    }
}

fn einto(context: &str, e: impl std::fmt::Display) -> eframe::Error {
    eframe::Error::AppCreation(format!("{context}: {e}").into())
}