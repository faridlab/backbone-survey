use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use super::AuditMetadata;

/// Strongly-typed ID for SurveyQuestionTriggeringAnswer
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SurveyQuestionTriggeringAnswerId(pub Uuid);

impl SurveyQuestionTriggeringAnswerId {
    pub fn new(id: Uuid) -> Self { Self(id) }
    pub fn generate() -> Self { Self(Uuid::new_v4()) }
    pub fn into_inner(self) -> Uuid { self.0 }
}

impl std::fmt::Display for SurveyQuestionTriggeringAnswerId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for SurveyQuestionTriggeringAnswerId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for SurveyQuestionTriggeringAnswerId {
    fn from(id: Uuid) -> Self { Self(id) }
}

impl From<SurveyQuestionTriggeringAnswerId> for Uuid {
    fn from(id: SurveyQuestionTriggeringAnswerId) -> Self { id.0 }
}

impl AsRef<Uuid> for SurveyQuestionTriggeringAnswerId {
    fn as_ref(&self) -> &Uuid { &self.0 }
}

impl std::ops::Deref for SurveyQuestionTriggeringAnswerId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target { &self.0 }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SurveyQuestionTriggeringAnswer {
    pub id: Uuid,
    pub question_id: Uuid,
    pub suggested_answer_id: Uuid,
    #[serde(default)]
    #[sqlx(json)]
    pub metadata: AuditMetadata,
}

impl SurveyQuestionTriggeringAnswer {
    /// Create a builder for SurveyQuestionTriggeringAnswer
    pub fn builder() -> SurveyQuestionTriggeringAnswerBuilder {
        <SurveyQuestionTriggeringAnswerBuilder as Default>::default()
    }

    /// Create a new SurveyQuestionTriggeringAnswer with required fields
    pub fn new(question_id: Uuid, suggested_answer_id: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            question_id,
            suggested_answer_id,
            metadata: AuditMetadata::default(),
        }
    }

    /// Get the entity's unique identifier
    pub fn id(&self) -> &Uuid {
        &self.id
    }

    /// Get a strongly-typed ID for this entity
    pub fn typed_id(&self) -> SurveyQuestionTriggeringAnswerId {
        SurveyQuestionTriggeringAnswerId(self.id)
    }

    /// Get when this entity was created
    pub fn created_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.created_at.as_ref()
    }

    /// Get when this entity was last updated
    pub fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.updated_at.as_ref()
    }

    /// Check if this entity is soft deleted
    pub fn is_deleted(&self) -> bool {
        self.metadata.deleted_at.is_some()
    }

    /// Check if this entity is active (not deleted)
    pub fn is_active(&self) -> bool {
        self.metadata.deleted_at.is_none()
    }

    /// Get when this entity was deleted
    pub fn deleted_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.deleted_at.as_ref()
    }

    /// Get who created this entity
    pub fn created_by(&self) -> Option<&Uuid> {
        self.metadata.created_by.as_ref()
    }

    /// Get who last updated this entity
    pub fn updated_by(&self) -> Option<&Uuid> {
        self.metadata.updated_by.as_ref()
    }

    /// Get who deleted this entity
    pub fn deleted_by(&self) -> Option<&Uuid> {
        self.metadata.deleted_by.as_ref()
    }


    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "question_id" => {
                    if let Ok(v) = serde_json::from_value(value) { self.question_id = v; }
                }
                "suggested_answer_id" => {
                    if let Ok(v) = serde_json::from_value(value) { self.suggested_answer_id = v; }
                }
                _ => {} // ignore unknown fields
            }
        }
    }

}

impl super::Entity for SurveyQuestionTriggeringAnswer {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "SurveyQuestionTriggeringAnswer"
    }
}

impl backbone_core::PersistentEntity for SurveyQuestionTriggeringAnswer {
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[
            backbone_core::Reference::new("question_id", "survey.survey_questions", "id"),
            backbone_core::Reference::new("suggested_answer_id", "survey.survey_question_answers", "id"),
        ];
        REFERENCES
    }
    fn entity_id(&self) -> String {
        self.id.to_string()
    }
    fn set_entity_id(&mut self, id: String) {
        if let Ok(uuid) = uuid::Uuid::parse_str(&id) {
            self.id = uuid;
        }
    }
    fn created_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.created_at
    }
    fn set_created_at(&mut self, ts: chrono::DateTime<chrono::Utc>) {
        self.metadata.created_at = Some(ts);
    }
    fn updated_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.updated_at
    }
    fn set_updated_at(&mut self, ts: chrono::DateTime<chrono::Utc>) {
        self.metadata.updated_at = Some(ts);
    }
    fn deleted_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.deleted_at
    }
    fn set_deleted_at(&mut self, ts: Option<chrono::DateTime<chrono::Utc>>) {
        self.metadata.deleted_at = ts;
    }
}

impl backbone_orm::EntityRepoMeta for SurveyQuestionTriggeringAnswer {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("question_id".to_string(), "uuid".to_string());
        m.insert("suggested_answer_id".to_string(), "uuid".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &[]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[("question", "survey_questions", "questionId"), ("suggestedAnswer", "survey_question_answers", "suggestedAnswerId")]
    }
}

/// Builder for SurveyQuestionTriggeringAnswer entity
///
/// Provides a fluent API for constructing SurveyQuestionTriggeringAnswer instances.
/// System fields (id, metadata, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct SurveyQuestionTriggeringAnswerBuilder {
    question_id: Option<Uuid>,
    suggested_answer_id: Option<Uuid>,
}

impl SurveyQuestionTriggeringAnswerBuilder {
    /// Set the question_id field (required)
    pub fn question_id(mut self, value: Uuid) -> Self {
        self.question_id = Some(value);
        self
    }

    /// Set the suggested_answer_id field (required)
    pub fn suggested_answer_id(mut self, value: Uuid) -> Self {
        self.suggested_answer_id = Some(value);
        self
    }

    /// Build the SurveyQuestionTriggeringAnswer entity
    ///
    /// Returns Err if any required field without a default is missing.
    pub fn build(self) -> Result<SurveyQuestionTriggeringAnswer, String> {
        let question_id = self.question_id.ok_or_else(|| "question_id is required".to_string())?;
        let suggested_answer_id = self.suggested_answer_id.ok_or_else(|| "suggested_answer_id is required".to_string())?;

        Ok(SurveyQuestionTriggeringAnswer {
            id: Uuid::new_v4(),
            question_id,
            suggested_answer_id,
            metadata: AuditMetadata::default(),
        })
    }
}
