use std::{
    path::Path,
    sync::{Arc, Mutex, MutexGuard},
};

use serde::Serialize;
use tauri::{Manager, State};

use crate::{
    guide::{load_guide_from_path, GuideFile},
    state::{OverlayState, OverlayViewModel, StateError},
};

#[derive(Debug)]
pub enum CommandError {
    GuideLoadFailed(String),
    NoGuideLoaded,
    NoSelection,
    InvalidSelection,
    StatePoisoned,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChapterSummary {
    pub index: usize,
    pub id: String,
    pub name: String,
    pub step_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GuideSummary {
    pub title: String,
    pub chapters: Vec<ChapterSummary>,
}

pub struct AppStore {
    guide: Mutex<Option<GuideFile>>,
    overlay: Mutex<Option<OverlayState>>,
}

impl AppStore {
    pub fn new() -> Self {
        Self {
            guide: Mutex::new(None),
            overlay: Mutex::new(None),
        }
    }

    pub fn load_guide(&self, path: &Path) -> Result<GuideSummary, CommandError> {
        let guide = load_guide_from_path(path)
            .map_err(|error| CommandError::GuideLoadFailed(error.to_string()))?;
        let summary = GuideSummary {
            title: guide.title.clone(),
            chapters: guide
                .chapters
                .iter()
                .enumerate()
                .map(|(index, chapter)| ChapterSummary {
                    index,
                    id: chapter.id.clone(),
                    name: chapter.name.clone(),
                    step_count: chapter.steps.len(),
                })
                .collect(),
        };

        *self.lock_guide()? = Some(guide);
        *self.lock_overlay()? = None;

        Ok(summary)
    }

    pub fn select_start_step(
        &self,
        chapter_index: usize,
        step_index: usize,
    ) -> Result<OverlayViewModel, CommandError> {
        let guide = self
            .lock_guide()?
            .clone()
            .ok_or(CommandError::NoGuideLoaded)?;
        let state = OverlayState::select(guide, chapter_index, step_index)
            .map_err(map_state_error)?;
        let view = state.current_view_model();

        *self.lock_overlay()? = Some(state);

        Ok(view)
    }

    pub fn current_step(&self) -> Result<OverlayViewModel, CommandError> {
        let overlay = self.lock_overlay()?;
        let state = overlay.as_ref().ok_or(CommandError::NoSelection)?;
        Ok(state.current_view_model())
    }

    pub fn next_step(&self) -> Result<OverlayViewModel, CommandError> {
        let mut overlay = self.lock_overlay()?;
        let state = overlay.as_mut().ok_or(CommandError::NoSelection)?;
        state.next_step();
        Ok(state.current_view_model())
    }

    pub fn previous_step(&self) -> Result<OverlayViewModel, CommandError> {
        let mut overlay = self.lock_overlay()?;
        let state = overlay.as_mut().ok_or(CommandError::NoSelection)?;
        state.previous_step();
        Ok(state.current_view_model())
    }

    fn lock_guide(&self) -> Result<MutexGuard<'_, Option<GuideFile>>, CommandError> {
        self.guide.lock().map_err(|_| CommandError::StatePoisoned)
    }

    fn lock_overlay(&self) -> Result<MutexGuard<'_, Option<OverlayState>>, CommandError> {
        self.overlay
            .lock()
            .map_err(|_| CommandError::StatePoisoned)
    }
}

fn map_state_error(error: StateError) -> CommandError {
    match error {
        StateError::InvalidChapterIndex | StateError::InvalidStepIndex => {
            CommandError::InvalidSelection
        }
    }
}

#[tauri::command]
pub fn load_guide(state: State<'_, Arc<AppStore>>, path: String) -> Result<GuideSummary, String> {
    state
        .load_guide(Path::new(&path))
        .map_err(command_error_message)
}

#[tauri::command]
pub fn select_start_step(
    state: State<'_, Arc<AppStore>>,
    chapter_index: usize,
    step_index: usize,
) -> Result<OverlayViewModel, String> {
    state
        .select_start_step(chapter_index, step_index)
        .map_err(command_error_message)
}

#[tauri::command]
pub fn get_current_step(state: State<'_, Arc<AppStore>>) -> Result<OverlayViewModel, String> {
    state.current_step().map_err(command_error_message)
}

#[tauri::command]
pub fn next_step(state: State<'_, Arc<AppStore>>) -> Result<OverlayViewModel, String> {
    state.next_step().map_err(command_error_message)
}

#[tauri::command]
pub fn previous_step(state: State<'_, Arc<AppStore>>) -> Result<OverlayViewModel, String> {
    state.previous_step().map_err(command_error_message)
}

#[tauri::command]
pub fn show_overlay(app: tauri::AppHandle) -> Result<(), String> {
    let main = app
        .get_webview_window("main")
        .ok_or_else(|| "main window is unavailable".to_string())?;
    let overlay = app
        .get_webview_window("overlay")
        .ok_or_else(|| "overlay window is unavailable".to_string())?;

    overlay.show().map_err(|error| error.to_string())?;
    overlay.set_focus().map_err(|error| error.to_string())?;
    main.hide().map_err(|error| error.to_string())?;

    Ok(())
}

fn command_error_message(error: CommandError) -> String {
    match error {
        CommandError::GuideLoadFailed(message) => message,
        CommandError::NoGuideLoaded => "guide file has not been loaded".into(),
        CommandError::NoSelection => "no step has been selected".into(),
        CommandError::InvalidSelection => "selected chapter or step is invalid".into(),
        CommandError::StatePoisoned => "application state is unavailable".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::{AppStore, CommandError};
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn write_temp_file(contents: &str) -> PathBuf {
        let unique = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("poe-commands-{unique}.json"));
        fs::write(&path, contents).expect("writes temp guide file");
        path
    }

    fn valid_guide_file() -> PathBuf {
        write_temp_file(
            r#"{
                "title": "Campaign",
                "chapters": [
                    {
                        "id": "act-1",
                        "name": "第一章",
                        "steps": ["step 1", "step 2"]
                    }
                ]
            }"#,
        )
    }

    #[test]
    fn returns_guide_metadata_for_the_ui() {
        let store = AppStore::new();

        let summary = store.load_guide(&valid_guide_file()).expect("guide loads");

        assert_eq!(summary.title, "Campaign");
        assert_eq!(summary.chapters.len(), 1);
        assert_eq!(summary.chapters[0].name, "第一章");
        assert_eq!(summary.chapters[0].step_count, 2);
    }

    #[test]
    fn accepts_a_valid_chapter_and_step_selection() {
        let store = AppStore::new();
        store.load_guide(&valid_guide_file()).expect("guide loads");

        let view = store.select_start_step(0, 1).expect("selection succeeds");

        assert_eq!(view.chapter_name, "第一章");
        assert_eq!(view.step_text, "step 2");
    }

    #[test]
    fn rejects_invalid_indices() {
        let store = AppStore::new();
        store.load_guide(&valid_guide_file()).expect("guide loads");

        let result = store.select_start_step(4, 0);

        assert!(matches!(result, Err(CommandError::InvalidSelection)));
    }

    #[test]
    fn next_and_previous_step_keep_state_in_bounds() {
        let store = AppStore::new();
        store.load_guide(&valid_guide_file()).expect("guide loads");
        store.select_start_step(0, 0).expect("selection succeeds");

        let moved = store.next_step().expect("moves to next");
        let stays_at_end = store.next_step().expect("stays at end");
        let back = store.previous_step().expect("moves back");
        let stays_at_start = store.previous_step().expect("stays at start");

        assert_eq!(moved.step_index, 1);
        assert_eq!(stays_at_end.step_index, 1);
        assert_eq!(back.step_index, 0);
        assert_eq!(stays_at_start.step_index, 0);
    }
}
