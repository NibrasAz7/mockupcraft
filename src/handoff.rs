use crate::{Studio, i18n::Language};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Audience {
    #[default]
    Client,
    Printer,
}

#[derive(Clone)]
pub struct JobDetails {
    pub name: String,
    pub sku: String,
    pub revision: String,
    pub audience: Audience,
    pub language: Language,
    pub native_confirmed: bool,
    pub min_dpi: Option<u32>,
    pub quantity: Option<u32>,
}

impl Default for JobDetails {
    fn default() -> Self {
        Self {
            name: String::new(),
            sku: String::new(),
            revision: String::new(),
            audience: Audience::Client,
            language: Language::English,
            native_confirmed: false,
            min_dpi: None,
            quantity: None,
        }
    }
}

pub struct JobSnapshot {
    scene: Studio,
    variant: String,
    details: JobDetails,
}

impl JobSnapshot {
    pub fn capture(scene: &Studio, variant: &str, details: JobDetails) -> Result<Self, String> {
        for label in [&details.name[..], &details.sku, &details.revision, variant] {
            if label.trim().is_empty() || label.chars().any(char::is_control) {
                return Err("Enter a job, SKU, revision and variant on single lines.".into());
            }
        }
        Ok(Self {
            scene: scene.clone(),
            variant: variant.to_owned(),
            details,
        })
    }

    pub fn scene(&self) -> &Studio {
        &self.scene
    }
    pub fn variant(&self) -> &str {
        &self.variant
    }
    pub fn details(&self) -> &JobDetails {
        &self.details
    }
}
