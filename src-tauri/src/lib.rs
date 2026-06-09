use std::sync::Arc;

pub mod commands;
pub mod guide;
pub mod overlay_window;
pub mod state;
pub mod windows;

pub use guide::{load_embedded_guide, load_guide_from_path};
use overlay_window::overlay_window_options;

pub fn run() {
    let store = Arc::new(commands::AppStore::new());

    tauri::Builder::default()
        .manage(store.clone())
        .setup(move |app| {
            windows::start_hotkey_runtime(app.handle().clone(), store.clone());
            let overlay_options = overlay_window_options();

            let overlay_builder = tauri::WebviewWindowBuilder::new(
                app,
                "overlay",
                tauri::WebviewUrl::App("overlay.html".into()),
            )
            .title("PoE Overlay")
            .decorations(overlay_options.decorated)
            .always_on_top(overlay_options.always_on_top)
            .shadow(overlay_options.shadow)
            .visible(overlay_options.visible)
            .resizable(overlay_options.resizable)
            .maximizable(overlay_options.maximizable)
            .inner_size(overlay_options.width, overlay_options.height);

            let overlay_builder = if overlay_options.transparent_on_supported_platforms {
                overlay_builder.transparent(true)
            } else {
                overlay_builder
            };

            let overlay = overlay_builder.build()?;

            let app_handle = app.handle().clone();
            overlay.on_window_event(move |event| {
                if let tauri::WindowEvent::CloseRequested { .. } = event {
                    app_handle.exit(0);
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_embedded_guide,
            commands::select_start_step,
            commands::get_current_step,
            commands::next_step,
            commands::previous_step,
            commands::show_overlay,
            commands::exit_app
        ])
        .run(tauri::generate_context!())
        .expect("tauri application should start");
}
