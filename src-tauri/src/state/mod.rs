use crate::guide::GuideFile;
use serde::Serialize;

#[derive(Debug)]
pub enum StateError {
    InvalidChapterIndex,
    InvalidStepIndex,
}

#[derive(Clone, Debug, Serialize)]
pub struct OverlayViewModel {
    pub chapter_name: String,
    pub step_text: String,
    pub step_index: usize,
    pub total_steps: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum NavigationStatus {
    Moved,
    AtFirstStep,
    AtLastStep,
}

#[derive(Clone, Debug, Serialize)]
pub struct NavigationResult {
    pub view: OverlayViewModel,
    pub status: NavigationStatus,
}

#[cfg(test)]
mod tests {
    use super::{NavigationStatus, OverlayState};
    use crate::guide::{GuideChapter, GuideFile};

    fn sample_guide() -> GuideFile {
        GuideFile {
            title: "Campaign".into(),
            chapters: vec![
                GuideChapter {
                    id: "act-1".into(),
                    name: "第一章".into(),
                    steps: vec!["step 1".into(), "step 2".into()],
                },
                GuideChapter {
                    id: "act-2".into(),
                    name: "第二章".into(),
                    steps: vec!["step 3".into()],
                },
            ],
        }
    }

    #[test]
    fn selecting_a_chapter_and_step_sets_current_view() {
        let state = OverlayState::select(sample_guide(), 0, 1).expect("valid selection");

        let current = state.current_view_model();

        assert_eq!(current.chapter_name, "第一章");
        assert_eq!(current.step_text, "step 2");
        assert_eq!(current.step_index, 1);
        assert_eq!(current.total_steps, 2);
    }

    #[test]
    fn next_step_advances_until_the_final_step() {
        let mut state = OverlayState::select(sample_guide(), 0, 0).expect("valid selection");

        let changed_once = state.next_step();
        let changed_twice = state.next_step();

        assert_eq!(changed_once.status, NavigationStatus::Moved);
        assert_eq!(changed_once.view.step_text, "step 2");
        assert_eq!(changed_twice.status, NavigationStatus::Moved);
        assert_eq!(changed_twice.view.step_text, "step 3");
        assert_eq!(changed_twice.view.step_index, 0);
        assert_eq!(changed_twice.view.total_steps, 1);
    }

    #[test]
    fn previous_step_stops_at_the_first_step() {
        let mut state = OverlayState::select(sample_guide(), 0, 1).expect("valid selection");

        let changed_once = state.previous_step();
        let changed_twice = state.previous_step();

        assert_eq!(changed_once.status, NavigationStatus::Moved);
        assert_eq!(changed_once.view.step_text, "step 1");
        assert_eq!(changed_twice.status, NavigationStatus::AtFirstStep);
        assert_eq!(changed_twice.view.step_text, "step 1");
    }

    #[test]
    fn previous_step_crosses_back_to_the_previous_chapter() {
        let mut state = OverlayState::select(sample_guide(), 1, 0).expect("valid selection");

        let changed = state.previous_step();

        assert_eq!(changed.status, NavigationStatus::Moved);
        assert_eq!(changed.view.step_text, "step 2");
        assert_eq!(changed.view.step_index, 1);
        assert_eq!(changed.view.total_steps, 2);
    }

    #[test]
    fn invalid_selection_is_rejected() {
        let result = OverlayState::select(sample_guide(), 8, 0);

        assert!(result.is_err());
    }
}

pub struct OverlayState {
    guide: GuideFile,
    chapter_index: usize,
    step_index: usize,
}

impl OverlayState {
    pub fn select(
        guide: GuideFile,
        chapter_index: usize,
        step_index: usize,
    ) -> Result<Self, StateError> {
        let chapter = guide
            .chapters
            .get(chapter_index)
            .ok_or(StateError::InvalidChapterIndex)?;

        if chapter.steps.get(step_index).is_none() {
            return Err(StateError::InvalidStepIndex);
        }

        Ok(Self {
            guide,
            chapter_index,
            step_index,
        })
    }

    pub fn next_step(&mut self) -> NavigationResult {
        let current_chapter = &self.guide.chapters[self.chapter_index];
        if self.step_index + 1 < current_chapter.steps.len() {
            self.step_index += 1;
            return NavigationResult {
                view: self.current_view_model(),
                status: NavigationStatus::Moved,
            };
        }

        if self.chapter_index + 1 >= self.guide.chapters.len() {
            return NavigationResult {
                view: self.current_view_model(),
                status: NavigationStatus::AtLastStep,
            };
        }

        self.chapter_index += 1;
        self.step_index = 0;
        NavigationResult {
            view: self.current_view_model(),
            status: NavigationStatus::Moved,
        }
    }

    pub fn previous_step(&mut self) -> NavigationResult {
        if self.step_index > 0 {
            self.step_index -= 1;
            return NavigationResult {
                view: self.current_view_model(),
                status: NavigationStatus::Moved,
            };
        }

        if self.chapter_index == 0 {
            return NavigationResult {
                view: self.current_view_model(),
                status: NavigationStatus::AtFirstStep,
            };
        }

        self.chapter_index -= 1;
        self.step_index = self.guide.chapters[self.chapter_index].steps.len() - 1;
        NavigationResult {
            view: self.current_view_model(),
            status: NavigationStatus::Moved,
        }
    }

    pub fn current_view_model(&self) -> OverlayViewModel {
        let chapter = &self.guide.chapters[self.chapter_index];

        OverlayViewModel {
            chapter_name: chapter.name.clone(),
            step_text: chapter.steps[self.step_index].clone(),
            step_index: self.step_index,
            total_steps: chapter.steps.len(),
        }
    }
}
