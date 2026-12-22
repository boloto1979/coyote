use gtk::prelude::{GtkWindowExt, WidgetExt};
use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use app_core::product;

const LABEL: &str = "main";
const WIDTH: i32 = 380;
const HEIGHT: i32 = 600;
const MARGIN: i32 = 8;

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

pub fn toggle(app: &AppHandle) {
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
    for edge in [Edge::Top, Edge::Right] {
        surface.set_anchor(edge, true);
        surface.set_layer_shell_margin(edge, MARGIN);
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
