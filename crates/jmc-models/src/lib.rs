//! Shared academic content types for JMC Academics.
//!
//! These types mirror the JSON Schemas in `schemas/`. The schemas remain the
//! authoritative validation contract (the validator runs them directly so it
//! produces detailed errors), while these typed structs are used by the build
//! tooling once a document has been validated.

use serde::{Deserialize, Serialize};

/// The kind of academic resource a content file represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceType {
    Notes,
    WorkedExamples,
    Tutorial,
    Quiz,
    PastPaper,
    Reference,
    Video,
    Download,
}

impl ResourceType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Notes => "notes",
            Self::WorkedExamples => "worked_examples",
            Self::Tutorial => "tutorial",
            Self::Quiz => "quiz",
            Self::PastPaper => "past_paper",
            Self::Reference => "reference",
            Self::Video => "video",
            Self::Download => "download",
        }
    }

    /// URL section for resources that have a page in Phase 1.
    pub fn url_section(self) -> Option<&'static str> {
        match self {
            Self::Notes | Self::WorkedExamples | Self::Reference => Some("notes"),
            Self::Tutorial => Some("tutorials"),
            Self::Quiz | Self::PastPaper | Self::Video | Self::Download => None,
        }
    }

    /// Human-facing label used in page metadata and the library list.
    pub fn label(self) -> &'static str {
        match self {
            Self::Notes => "Notes",
            Self::WorkedExamples => "Worked examples",
            Self::Tutorial => "Tutorial",
            Self::Quiz => "Quiz",
            Self::PastPaper => "Past paper",
            Self::Reference => "Reference",
            Self::Video => "Video",
            Self::Download => "Download",
        }
    }
}

/// Publication status of a content file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Draft,
    Reviewed,
    Published,
}

/// Attribution category for an author.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthorType {
    Editorial,
    Community,
    Individual,
}

/// Author block in YAML front matter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Author {
    pub name: String,
    #[serde(rename = "type")]
    pub author_type: AuthorType,
}

/// YAML front matter of a content Markdown file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrontMatter {
    pub id: String,
    pub title: String,
    pub subject: String,
    pub topic: String,
    pub resource_type: ResourceType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub academic_level: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<Author>,
    pub status: Status,
    pub language: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<u32>,
    #[serde(default)]
    pub related: Vec<String>,
}

impl FrontMatter {
    /// Splits `id` into `(subject, topic, slug)` when it has exactly three parts.
    pub fn id_parts(&self) -> Option<(&str, &str, &str)> {
        let mut parts = self.id.split('.');
        let subject = parts.next()?;
        let topic = parts.next()?;
        let slug = parts.next()?;
        if parts.next().is_some() {
            return None;
        }
        Some((subject, topic, slug))
    }

    /// The public page path (without the base URL) for resources built in Phase 1.
    pub fn page_path(&self) -> Option<String> {
        let section = self.resource_type.url_section()?;
        let (subject, topic, slug) = self.id_parts()?;
        Some(format!("/{section}/{subject}/{topic}/{slug}/"))
    }
}

/// Tolerance for a numeric quiz answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tolerance {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub absolute: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relative: Option<f64>,
}

/// A left/right pair for matching questions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatchingPair {
    pub left: String,
    pub right: String,
}

/// Question type of a quiz block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QuizType {
    SingleChoice,
    MultipleSelect,
    TrueFalse,
    Numeric,
    ShortText,
    Matching,
}

/// A single quiz question parsed from a fenced `quiz` YAML block.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuizQuestion {
    pub id: String,
    #[serde(rename = "type")]
    pub question_type: QuizType,
    pub question: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<Tolerance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub case_sensitive: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pairs: Option<Vec<MatchingPair>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<f64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_matter_deserializes_and_derives_page_path() {
        let json = r#"{
            "id": "mathematics.calculus.introduction-to-differentiation",
            "title": "Introduction to Differentiation",
            "subject": "mathematics",
            "topic": "calculus",
            "resource_type": "notes",
            "academic_level": "undergraduate",
            "author": { "name": "JMC Academics", "type": "editorial" },
            "status": "published",
            "language": "en",
            "tags": ["derivatives"],
            "description": "What a derivative measures.",
            "order": 1
        }"#;
        let fm: FrontMatter = serde_json::from_str(json).expect("valid front matter");
        assert_eq!(fm.order, Some(1));
        assert_eq!(
            fm.page_path().as_deref(),
            Some("/notes/mathematics/calculus/introduction-to-differentiation/")
        );
    }

    #[test]
    fn unknown_front_matter_fields_are_rejected() {
        let json = r#"{
            "id": "mathematics.calculus.sample",
            "title": "Sample",
            "subject": "mathematics",
            "topic": "calculus",
            "resource_type": "notes",
            "status": "draft",
            "language": "en",
            "description": "A long enough description.",
            "descripton": "typo"
        }"#;
        assert!(serde_json::from_str::<FrontMatter>(json).is_err());
    }

    #[test]
    fn quiz_types_use_kebab_case() {
        let json = r#"{ "id": "q1", "type": "single-choice", "question": "Pick one", "options": ["a", "b"], "answer": 2 }"#;
        let q: QuizQuestion = serde_json::from_str(json).expect("valid quiz");
        assert_eq!(q.question_type, QuizType::SingleChoice);
    }
}
