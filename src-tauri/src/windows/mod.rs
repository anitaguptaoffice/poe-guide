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

pub fn navigation_command_for_hotkey_id(hotkey_id: i32) -> Option<NavigationCommand> {
    match hotkey_id {
        1 => Some(NavigationCommand::Previous),
        2 => Some(NavigationCommand::Next),
        _ => None,
    }
}

pub fn start_hotkey_runtime<R: tauri::Runtime>(_app: tauri::AppHandle<R>, _store: Arc<AppStore>) {
    #[cfg(target_os = "windows")]
    windows_runtime::start(_app, _store);
}

#[cfg(target_os = "windows")]
mod windows_runtime {
    use std::{sync::Arc, thread, time::Duration};

    use tauri::Emitter;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_NEXT, VK_PRIOR};

    use super::{NavigationCommand, OVERLAY_STEP_CHANGED_EVENT};
    use crate::commands::AppStore;

    pub fn start<R: tauri::Runtime>(app: tauri::AppHandle<R>, store: Arc<AppStore>) {
        thread::spawn(move || {
            loop {
                let command = if key_was_pressed(VK_PRIOR.0 as i32) {
                    Some(NavigationCommand::Previous)
                } else if key_was_pressed(VK_NEXT.0 as i32) {
                    Some(NavigationCommand::Next)
                } else {
                    None
                };

                if let Some(command) = command {
                    emit_navigation(&app, &store, command);
                }

                thread::sleep(Duration::from_millis(50));
            }
        });
    }

    fn key_was_pressed(key_code: i32) -> bool {
        unsafe { (GetAsyncKeyState(key_code) as u16 & 0x0001) != 0 }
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

        if let Ok(navigation) = result {
            let _ = app.emit_to("overlay", OVERLAY_STEP_CHANGED_EVENT, navigation);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        global_hotkey_status, navigation_command_for_hotkey_id, navigation_command_for_key_code,
        NavigationCommand,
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

    #[test]
    fn maps_hotkey_ids_to_navigation_commands() {
        assert_eq!(navigation_command_for_hotkey_id(1), Some(NavigationCommand::Previous));
        assert_eq!(navigation_command_for_hotkey_id(2), Some(NavigationCommand::Next));
        assert_eq!(navigation_command_for_hotkey_id(99), None);
    }
}
