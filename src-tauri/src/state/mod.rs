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

#[cfg(test)]
mod tests {
    use super::OverlayState;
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

        assert!(changed_once);
        assert!(!changed_twice);
        assert_eq!(state.current_view_model().step_text, "step 2");
    }

    #[test]
    fn previous_step_stops_at_the_first_step() {
        let mut state = OverlayState::select(sample_guide(), 0, 1).expect("valid selection");

        let changed_once = state.previous_step();
        let changed_twice = state.previous_step();

        assert!(changed_once);
        assert!(!changed_twice);
        assert_eq!(state.current_view_model().step_text, "step 1");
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

    pub fn next_step(&mut self) -> bool {
        let total_steps = self.guide.chapters[self.chapter_index].steps.len();
        if self.step_index + 1 >= total_steps {
            return false;
        }

        self.step_index += 1;
        true
    }

    pub fn previous_step(&mut self) -> bool {
        if self.step_index == 0 {
            return false;
        }

        self.step_index -= 1;
        true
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
