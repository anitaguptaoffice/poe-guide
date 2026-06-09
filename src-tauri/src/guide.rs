use serde::Deserialize;
use std::{fmt, fs, path::Path};

const EMBEDDED_GUIDE_JSON: &str = include_str!("../../guide.sample.json");

#[derive(Clone, Debug, Deserialize)]
pub struct GuideFile {
    pub title: String,
    pub chapters: Vec<GuideChapter>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct GuideChapter {
    pub id: String,
    pub name: String,
    pub steps: Vec<String>,
}

#[derive(Debug)]
pub enum GuideError {
    Io(std::io::Error),
    Json(serde_json::Error),
    EmptyChapters,
    EmptySteps { chapter_name: String },
}

impl fmt::Display for GuideError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "failed to read guide file: {error}"),
            Self::Json(error) => write!(f, "failed to parse guide file: {error}"),
            Self::EmptyChapters => write!(f, "guide file must contain at least one chapter"),
            Self::EmptySteps { chapter_name } => {
                write!(f, "chapter '{chapter_name}' must contain at least one step")
            }
        }
    }
}

impl std::error::Error for GuideError {}

pub fn load_embedded_guide() -> Result<GuideFile, GuideError> {
    load_guide_from_str(EMBEDDED_GUIDE_JSON)
}

pub fn load_guide_from_path(path: &Path) -> Result<GuideFile, GuideError> {
    let contents = fs::read_to_string(path).map_err(GuideError::Io)?;
    load_guide_from_str(&contents)
}

fn load_guide_from_str(contents: &str) -> Result<GuideFile, GuideError> {
    let guide: GuideFile = serde_json::from_str(contents).map_err(GuideError::Json)?;

    if guide.chapters.is_empty() {
        return Err(GuideError::EmptyChapters);
    }

    if let Some(chapter) = guide.chapters.iter().find(|chapter| chapter.steps.is_empty()) {
        return Err(GuideError::EmptySteps {
            chapter_name: chapter.name.clone(),
        });
    }

    Ok(guide)
}

#[cfg(test)]
mod tests {
    use super::{load_embedded_guide, load_guide_from_path};
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn write_temp_file(contents: &str) -> PathBuf {
        let unique = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("poe-guide-{unique}.json"));
        fs::write(&path, contents).expect("writes temp guide file");
        path
    }

    #[test]
    fn loads_valid_guide_json() {
        let path = write_temp_file(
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
        );

        let result = load_guide_from_path(&path);

        assert!(result.is_ok());
    }

    #[test]
    fn loads_embedded_guide_json() {
        let guide = load_embedded_guide().expect("embedded guide loads");

        assert!(!guide.title.is_empty());
        assert!(!guide.chapters.is_empty());
        assert!(guide.chapters.iter().any(|chapter| {
            chapter
                .steps
                .iter()
                .any(|step| step.chars().count() > 80)
        }));
    }

    #[test]
    fn fails_when_chapters_are_missing() {
        let path = write_temp_file(r#"{ "title": "Campaign" }"#);

        let result = load_guide_from_path(&path);

        assert!(result.is_err());
    }

    #[test]
    fn fails_when_any_chapter_has_no_steps() {
        let path = write_temp_file(
            r#"{
                "title": "Campaign",
                "chapters": [
                    {
                        "id": "act-1",
                        "name": "第一章",
                        "steps": []
                    }
                ]
            }"#,
        );

        let result = load_guide_from_path(&path);

        assert!(result.is_err());
    }
}
