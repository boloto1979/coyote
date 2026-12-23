use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use gtk::prelude::{GtkWindowExt, WidgetExt};
use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use app_core::product;

const LABEL: &str = "main";
const WIDTH: i32 = 392;
const HEIGHT: i32 = 580;
const TOP_MARGIN: i32 = 8;
const RIGHT_MARGIN: i32 = 48;
const RESERVED_HEIGHT: i32 = 72;
const DISMISSAL_GRACE: Duration = Duration::from_millis(400);

#[derive(Default)]
pub struct Dismissal(Mutex<Option<Instant>>);

impl Dismissal {
    fn record(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
    }

    fn is_recent(&self) -> bool {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some_and(|moment| moment.elapsed() < DISMISSAL_GRACE)
    }
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .title(product::NAME)
        .inner_size(f64::from(WIDTH), f64::from(HEIGHT))
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .skip_taskbar(true)
        .visible(false)
        .build()?;
    if gtk_layer_shell::is_supported() {
        anchor(&window)?;
    }
    Ok(())
}

pub fn show(app: &AppHandle) {
    on_main(app, |window| {
        window.show()?;
        window.set_focus()
    });
}

pub fn hide(app: &AppHandle) {
    on_main(app, WebviewWindow::hide);
}

pub fn dismiss(app: &AppHandle) {
    let handle = app.clone();
    on_main(app, move |window| {
        if window.is_visible()? {
            handle.state::<Dismissal>().record();
            window.hide()?;
        }
        Ok(())
    });
}

pub fn resize(app: &AppHandle, height: i32) {
    on_main(app, move |window| {
        let available = window.current_monitor()?.map_or(height, |monitor| {
            let size = monitor.size().to_logical::<i32>(monitor.scale_factor());
            size.height - RESERVED_HEIGHT
        });
        let height = height.min(available);
        let surface = window.gtk_window()?;
        surface.set_size_request(WIDTH, height);
        surface.resize(WIDTH, height);
        Ok(())
    });
}

pub fn toggle(app: &AppHandle) {
    if app.state::<Dismissal>().is_recent() {
        return;
    }
    on_main(app, |window| {
        if window.is_visible()? {
            window.hide()
        } else {
            window.show()?;
            window.set_focus()
        }
    });
}

fn anchor(window: &WebviewWindow) -> tauri::Result<()> {
    let surface = window.gtk_window()?;
    surface.unrealize();
    surface.init_layer_shell();
    surface.set_namespace(product::SLUG);
    surface.set_layer(Layer::Top);
    surface.set_keyboard_mode(KeyboardMode::OnDemand);
    for (edge, margin) in [(Edge::Top, TOP_MARGIN), (Edge::Right, RIGHT_MARGIN)] {
        surface.set_anchor(edge, true);
        surface.set_layer_shell_margin(edge, margin);
    }
    surface.set_default_size(WIDTH, HEIGHT);
    surface.set_size_request(WIDTH, HEIGHT);
    Ok(())
}

fn on_main(
    app: &AppHandle,
    action: impl FnOnce(&WebviewWindow) -> tauri::Result<()> + Send + 'static,
) {
    let handle = app.clone();
    let scheduled = app.run_on_main_thread(move || {
        if let Some(window) = handle.get_webview_window(LABEL)
            && let Err(error) = action(&window)
        {
            eprintln!("window action failed: {error}");
        }
    });
    if let Err(error) = scheduled {
        eprintln!("window action not scheduled: {error}");
    }
}
