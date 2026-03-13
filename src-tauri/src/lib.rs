use std::sync::Arc;

pub mod commands;
pub mod guide;
pub mod state;
pub mod windows;

pub use guide::load_guide_from_path;

pub fn run() {
    let store = Arc::new(commands::AppStore::new());

    tauri::Builder::default()
        .manage(store.clone())
        .setup(move |app| {
            windows::start_hotkey_runtime(app.handle().clone(), store.clone());

            let overlay_builder = tauri::WebviewWindowBuilder::new(
                app,
                "overlay",
                tauri::WebviewUrl::App("overlay.html".into()),
            )
            .title("PoE Overlay")
            .decorations(false)
            .always_on_top(true)
            .visible(false)
            .inner_size(460.0, 220.0);

            #[cfg(not(target_os = "macos"))]
            let overlay_builder = overlay_builder.transparent(true);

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
            commands::load_guide,
            commands::select_start_step,
            commands::get_current_step,
            commands::next_step,
            commands::previous_step,
            commands::show_overlay
        ])
        .run(tauri::generate_context!())
        .expect("tauri application should start");
}
