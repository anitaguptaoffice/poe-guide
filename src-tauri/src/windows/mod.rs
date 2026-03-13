use std::sync::Arc;

use crate::commands::AppStore;

pub const OVERLAY_STEP_CHANGED_EVENT: &str = "overlay-step-changed";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlatformFeatureStatus {
    Available,
    UnsupportedOnCurrentPlatform,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavigationCommand {
    Previous,
    Next,
}

pub fn global_hotkey_status() -> PlatformFeatureStatus {
    #[cfg(target_os = "windows")]
    {
        PlatformFeatureStatus::Available
    }

    #[cfg(not(target_os = "windows"))]
    {
        PlatformFeatureStatus::UnsupportedOnCurrentPlatform
    }
}

pub fn navigation_command_for_key_code(key_code: i32) -> Option<NavigationCommand> {
    const VK_PRIOR: i32 = 0x21;
    const VK_NEXT: i32 = 0x22;

    match key_code {
        VK_PRIOR => Some(NavigationCommand::Previous),
        VK_NEXT => Some(NavigationCommand::Next),
        _ => None,
    }
}

pub fn start_hotkey_runtime<R: tauri::Runtime>(_app: tauri::AppHandle<R>, _store: Arc<AppStore>) {
    #[cfg(target_os = "windows")]
    windows_runtime::start(_app, _store);
}

#[cfg(target_os = "windows")]
mod windows_runtime {
    use std::{thread, time::Duration};

    use tauri::Emitter;
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

    use super::{navigation_command_for_key_code, NavigationCommand, OVERLAY_STEP_CHANGED_EVENT};
    use crate::commands::AppStore;

    pub fn start<R: tauri::Runtime>(app: tauri::AppHandle<R>, store: Arc<AppStore>) {
        thread::spawn(move || {
            let mut previous_down = false;
            let mut next_down = false;

            loop {
                let is_previous_down = is_key_down(0x21);
                let is_next_down = is_key_down(0x22);

                if is_previous_down && !previous_down {
                    emit_navigation(&app, &store, NavigationCommand::Previous);
                }

                if is_next_down && !next_down {
                    emit_navigation(&app, &store, NavigationCommand::Next);
                }

                previous_down = is_previous_down;
                next_down = is_next_down;

                thread::sleep(Duration::from_millis(40));
            }
        });
    }

    fn is_key_down(key_code: i32) -> bool {
        unsafe { GetAsyncKeyState(key_code) < 0 }
    }

    fn emit_navigation<R: tauri::Runtime>(
        app: &tauri::AppHandle<R>,
        store: &Arc<AppStore>,
        command: NavigationCommand,
    ) {
        let result = match command {
            NavigationCommand::Previous => store.previous_step(),
            NavigationCommand::Next => store.next_step(),
        };

        if let Ok(view) = result {
            let _ = app.emit_to("overlay", OVERLAY_STEP_CHANGED_EVENT, view);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        global_hotkey_status, navigation_command_for_key_code, NavigationCommand,
        PlatformFeatureStatus,
    };

    #[test]
    fn reports_current_platform_hotkey_support() {
        let status = global_hotkey_status();

        #[cfg(target_os = "windows")]
        assert_eq!(status, PlatformFeatureStatus::Available);

        #[cfg(not(target_os = "windows"))]
        assert_eq!(status, PlatformFeatureStatus::UnsupportedOnCurrentPlatform);
    }

    #[test]
    fn maps_page_keys_to_navigation_commands() {
        assert_eq!(
            navigation_command_for_key_code(0x21),
            Some(NavigationCommand::Previous)
        );
        assert_eq!(
            navigation_command_for_key_code(0x22),
            Some(NavigationCommand::Next)
        );
        assert_eq!(navigation_command_for_key_code(0x41), None);
    }
}
