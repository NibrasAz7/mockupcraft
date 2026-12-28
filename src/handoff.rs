use crate::{
    Studio,
    i18n::{Language, tr},
    preflight,
    proof::proof_files,
    report::report_files,
    sha256_hex,
};
use std::{
    io::{Read, Write},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::SystemTime,
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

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
    pub fn suggested_name(&self) -> String {
        let d = &self.details;
        let audience = match d.audience {
            Audience::Client => "client",
            Audience::Printer => "printer",
        };
        let safe = |s: &str| {
            s.chars()
                .take(32)
                .map(|c| {
                    if c.is_alphanumeric() || c == '-' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect::<String>()
        };
        format!(
            "{}_{}_{}_{}.zip",
            safe(&d.name),
            safe(&d.sku),
            safe(&d.revision),
            audience
        )
    }

    pub fn export_pack(
        &self,
        path: &Path,
        allow_without_tooling: bool,
        cancel: &AtomicBool,
    ) -> Result<(), String> {
        let d = &self.details;
        if path.try_exists().map_err(|e| e.to_string())? {
            return Err("File exists. Choose another name or revision.".into());
        }
        let plan = preflight(self);
        if plan.exclusion.is_some() && !allow_without_tooling {
            return Err("Confirm export without tooling.".into());
        }
        check_cancel(cancel)?;
        let mut files = proof_files(self, &plan)?;
        check_cancel(cancel)?;
        files.extend(report_files(self, &plan)?);
        if d.audience == Audience::Printer {
            let stamp = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map_err(|e| e.to_string())?;
            let manifest = serde_json::json!({
                "application_version":env!("CARGO_PKG_VERSION"),"exported_unix_seconds":stamp.as_secs(),"timezone":"UTC",
                "job":d.name,"sku":d.sku,"revision":d.revision,"variant":self.variant,
                "locale":if d.language.rtl() {"ar"} else {"en"},
                "geometry":if self.scene.diecut.is_some() {"supplier-reference"} else if d.native_confirmed {"native"} else {"unconfirmed"},
                "tooling_exclusion":plan.exclusion.as_deref().map(|s|tr(d.language,s)),
                "files":plan.paths
            });
            files.push((
                "manifest.json".into(),
                serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?,
            ));
            let sums: String = files
                .iter()
                .map(|(name, data)| format!("{}  {name}\n", sha256_hex(data)))
                .collect();
            files.push(("SHA256SUMS.txt".into(), sums.into_bytes()));
        }
        if files.len() != plan.paths.len()
            || plan.paths.iter().any(|p| {
                files
                    .iter()
                    .filter(|(name, data)| name == p && !data.is_empty())
                    .count()
                    != 1
            })
        {
            return Err("Review files do not match preflight.".into());
        }
        write_pack(path, &files, cancel).map_err(|e| e.to_string())
    }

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

fn check_cancel(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        Err("Export cancelled.".into())
    } else {
        Ok(())
    }
}

fn write_pack(
    path: &Path,
    files: &[(String, Vec<u8>)],
    cancel: &AtomicBool,
) -> Result<(), Box<dyn std::error::Error>> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut stage = tempfile::NamedTempFile::new_in(parent)?;
    let mut writer = ZipWriter::new(stage.as_file_mut());
    for (name, bytes) in files {
        check_cancel(cancel)?;
        writer.start_file(
            name,
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
        )?;
        writer.write_all(bytes)?;
    }
    writer.finish()?.sync_all()?;
    let mut archive = ZipArchive::new(stage.reopen()?)?;
    if archive.len() != files.len() {
        return Err("Incomplete review archive.".into());
    }
    for (name, expected) in files {
        check_cancel(cancel)?;
        let mut actual = Vec::new();
        archive
            .by_name(name)?
            .take(expected.len() as u64 + 1)
            .read_to_end(&mut actual)?;
        if actual != *expected {
            return Err(format!("Verification failed: {name}").into());
        }
    }
    drop(archive);
    check_cancel(cancel)?;
    stage.persist_noclobber(path)?;
    Ok(())
}
