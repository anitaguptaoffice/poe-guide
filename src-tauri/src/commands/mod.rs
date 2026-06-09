use std::sync::{Arc, Mutex, MutexGuard};

use serde::Serialize;
use tauri::{Emitter, Manager, State};

use crate::{
    guide::{load_embedded_guide, GuideFile},
    state::{NavigationResult, NavigationStatus, OverlayState, OverlayViewModel, StateError},
};

#[derive(Debug)]
pub enum CommandError {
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
    pub steps: Vec<String>,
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
        let guide = load_embedded_guide().expect("embedded guide should be valid");

        Self {
            guide: Mutex::new(Some(guide)),
            overlay: Mutex::new(None),
        }
    }

    pub fn embedded_guide_summary(&self) -> Result<GuideSummary, CommandError> {
        let guide = self
            .lock_guide()?
            .clone()
            .ok_or(CommandError::NoGuideLoaded)?;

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
                    steps: chapter.steps.clone(),
                })
                .collect(),
        };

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

    pub fn next_step(&self) -> Result<NavigationResult, CommandError> {
        let mut overlay = self.lock_overlay()?;
        let state = overlay.as_mut().ok_or(CommandError::NoSelection)?;
        Ok(state.next_step())
    }

    pub fn previous_step(&self) -> Result<NavigationResult, CommandError> {
        let mut overlay = self.lock_overlay()?;
        let state = overlay.as_mut().ok_or(CommandError::NoSelection)?;
        Ok(state.previous_step())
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
pub fn get_embedded_guide(state: State<'_, Arc<AppStore>>) -> Result<GuideSummary, String> {
    state.embedded_guide_summary().map_err(command_error_message)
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
pub fn next_step(state: State<'_, Arc<AppStore>>) -> Result<NavigationResult, String> {
    state.next_step().map_err(command_error_message)
}

#[tauri::command]
pub fn previous_step(state: State<'_, Arc<AppStore>>) -> Result<NavigationResult, String> {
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

    if let Ok(current) = app.state::<Arc<AppStore>>().current_step() {
        let _ = app.emit_to(
            "overlay",
            crate::windows::OVERLAY_STEP_CHANGED_EVENT,
            NavigationResult {
                view: current,
                status: NavigationStatus::Moved,
            },
        );
    }

    Ok(())
}

#[tauri::command]
pub fn exit_app(app: tauri::AppHandle) {
    app.exit(0);
}

fn command_error_message(error: CommandError) -> String {
    match error {
        CommandError::NoGuideLoaded => "embedded guide is unavailable".into(),
        CommandError::NoSelection => "no step has been selected".into(),
        CommandError::InvalidSelection => "selected chapter or step is invalid".into(),
        CommandError::StatePoisoned => "application state is unavailable".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::{AppStore, CommandError};
    use crate::state::NavigationStatus;

    #[test]
    fn returns_embedded_guide_metadata_for_the_ui() {
        let store = AppStore::new();

        let summary = store
            .embedded_guide_summary()
            .expect("embedded guide summary loads");

        assert!(!summary.title.is_empty());
        assert!(!summary.chapters.is_empty());
        assert!(!summary.chapters[0].steps.is_empty());
    }

    #[test]
    fn accepts_a_valid_chapter_and_step_selection() {
        let store = AppStore::new();

        let view = store.select_start_step(0, 1).expect("selection succeeds");

        assert!(!view.chapter_name.is_empty());
        assert!(!view.step_text.is_empty());
    }

    #[test]
    fn rejects_invalid_indices() {
        let store = AppStore::new();

        let result = store.select_start_step(99, 0);

        assert!(matches!(result, Err(CommandError::InvalidSelection)));
    }

    #[test]
    fn next_and_previous_step_keep_state_in_bounds() {
        let store = AppStore::new();
        let summary = store
            .embedded_guide_summary()
            .expect("embedded guide summary loads");
        let first_chapter_last_step_index = summary.chapters[0].step_count - 1;
        let last_chapter_index = summary.chapters.len() - 1;
        let last_step_index = summary.chapters[last_chapter_index].step_count - 1;

        store
            .select_start_step(0, first_chapter_last_step_index - 1)
            .expect("selection succeeds");

        let moved = store.next_step().expect("moves to final step of first chapter");
        let moved_to_next_chapter = store.next_step().expect("crosses chapter boundary");
        store
            .select_start_step(1, 0)
            .expect("selects start of second chapter");
        let moved_to_previous_chapter = store.previous_step().expect("crosses back to prior chapter");
        store.select_start_step(0, 0).expect("selects very first step");
        let stays_at_start = store.previous_step().expect("stays at start");
        store
            .select_start_step(last_chapter_index, last_step_index)
            .expect("selects very last step");
        let stays_at_end = store.next_step().expect("stays at end");

        assert_eq!(moved.status, NavigationStatus::Moved);
        assert_eq!(moved_to_next_chapter.status, NavigationStatus::Moved);
        assert_eq!(moved_to_next_chapter.view.step_index, 0);
        assert_eq!(moved_to_previous_chapter.status, NavigationStatus::Moved);
        assert_eq!(
            moved_to_previous_chapter.view.step_index,
            first_chapter_last_step_index
        );
        assert_eq!(stays_at_end.status, NavigationStatus::AtLastStep);
        assert_eq!(stays_at_start.status, NavigationStatus::AtFirstStep);
    }

    #[test]
    fn selected_start_step_is_available_for_overlay_refresh() {
        let store = AppStore::new();

        let selected = store
            .select_start_step(1, 2)
            .expect("selection succeeds");
        let current = store.current_step().expect("overlay can read current step");

        assert_eq!(current.chapter_name, selected.chapter_name);
        assert_eq!(current.step_text, selected.step_text);
        assert_eq!(current.step_index, selected.step_index);
        assert_eq!(current.total_steps, selected.total_steps);
    }
}
