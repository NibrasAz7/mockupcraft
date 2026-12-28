use crate::localized_horizontal;
use eframe::egui::{self, Ui};
use mockupcraft::{
    Audience, JobDetails, JobSnapshot, ReviewPlan, Studio,
    i18n::{Language, tr},
    preflight,
};
use rfd::FileDialog;
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};

struct Export {
    cancel: Arc<AtomicBool>,
    done: mpsc::Receiver<Result<PathBuf, String>>,
}

pub(super) struct ReviewDialog {
    details: JobDetails,
    quantity: u32,
    dpi: u32,
    review: Option<(JobSnapshot, ReviewPlan)>,
    allow_without: bool,
    worker: Option<Export>,
    saved: Option<PathBuf>,
    error: String,
}

impl ReviewDialog {
    pub fn new(language: Language) -> Self {
        Self {
            details: JobDetails {
                language,
                ..Default::default()
            },
            quantity: 0,
            dpi: 0,
            review: None,
            allow_without: false,
            worker: None,
            saved: None,
            error: String::new(),
        }
    }

    pub fn busy(&self) -> bool {
        self.worker.is_some()
    }

    pub fn cancel(&self) {
        if let Some(worker) = &self.worker {
            worker.cancel.store(true, Ordering::Relaxed);
        }
    }

    fn form(&mut self, ui: &mut Ui, scene: &Studio, variant: &str) {
        let d = &mut self.details;
        let lang = d.language;
        let t = |s: &'static str| tr(lang, s);
        ui.label(format!("{}: {variant}", t("Variant")));
        localized_horizontal(ui, lang, |ui| {
            ui.selectable_value(&mut d.audience, Audience::Client, t("Client review"));
            ui.selectable_value(&mut d.audience, Audience::Printer, t("Printer review"));
        });
        for (label, value) in [
            ("Job name", &mut d.name),
            ("SKU", &mut d.sku),
            ("Revision", &mut d.revision),
        ] {
            localized_horizontal(ui, lang, |ui| {
                ui.label(t(label));
                ui.add(
                    egui::TextEdit::singleline(value)
                        .char_limit(48)
                        .desired_width(280.),
                );
            });
        }
        if d.audience == Audience::Printer {
            localized_horizontal(ui, lang, |ui| {
                ui.label(t("Quantity"));
                ui.add(egui::DragValue::new(&mut self.quantity));
                ui.label(t("Minimum DPI"));
                ui.add(egui::DragValue::new(&mut self.dpi));
            });
            ui.small(t("Zero means unspecified."));
            if scene.diecut.is_none() {
                ui.checkbox(
                    &mut d.native_confirmed,
                    t("Use the native carton as the cutting reference"),
                );
            } else {
                ui.label(t("Supplier reference attached. Native tooling excluded."));
            }
        }
        ui.separator();
        if ui.button(t("Check files")).clicked() {
            d.quantity = (self.quantity > 0).then_some(self.quantity);
            d.min_dpi = (self.dpi > 0).then_some(self.dpi);
            self.error.clear();
            match JobSnapshot::capture(scene, variant, d.clone()) {
                Ok(job) => {
                    let plan = preflight(&job);
                    self.review = Some((job, plan));
                    self.allow_without = false;
                }
                Err(e) => self.error = e,
            }
        }
    }

    fn start(&mut self) {
        let Some((job, _)) = &self.review else { return };
        let Some(mut path) = FileDialog::new()
            .add_filter("ZIP", &["zip"])
            .set_file_name(job.suggested_name())
            .save_file()
        else {
            return;
        };
        if path.extension().is_none() {
            path.set_extension("zip");
        }
        if !path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("zip"))
        {
            self.error = "Choose a ZIP file.".into();
            return;
        }
        if path.exists() {
            self.error = "File exists. Choose another name or revision.".into();
            return;
        }
        self.error.clear();
        let (job, _) = self.review.take().unwrap();
        let allow = self.allow_without;
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, done) = mpsc::channel();
        self.worker = Some(Export {
            cancel: cancel.clone(),
            done,
        });
        thread::spawn(move || {
            let result = job.export_pack(&path, allow, &cancel).map(|_| path);
            let _ = tx.send(result);
        });
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        scene: &Studio,
        variant: &str,
    ) -> (bool, Option<usize>) {
        let lang = self.details.language;
        let t = |s: &'static str| tr(lang, s);
        let mut close = false;
        let mut selected = None;
        let response = egui::Modal::new(egui::Id::unique("review_pack")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 60.).min(570.));
            ui.heading(t("Export review pack..."));
            ui.label(t("Review only - not approved for production"));
            ui.separator();
            if let Some(worker) = &self.worker {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
                ui.spinner();
                ui.label(t("Creating and checking ZIP..."));
                if ui.button(t("Cancel")).clicked() {
                    worker.cancel.store(true, Ordering::Relaxed);
                }
                match worker.done.try_recv() {
                    Ok(Ok(path)) => self.saved = Some(path),
                    Ok(Err(e)) => self.error = e,
                    Err(mpsc::TryRecvError::Empty) => return,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        self.error = "Export interrupted.".into();
                    }
                }
                self.worker = None;
                ctx.request_repaint();
                return;
            }
            if let Some(path) = &self.saved {
                ui.label(t("ZIP verified and saved"));
                ui.label(path.display().to_string());
                if ui.button(t("Open folder")).clicked()
                    && let Some(dir) = path.parent()
                {
                    let opener = if cfg!(windows) {
                        "explorer"
                    } else if cfg!(target_os = "macos") {
                        "open"
                    } else {
                        "xdg-open"
                    };
                    if let Err(e) = std::process::Command::new(opener).arg(dir).spawn() {
                        self.error = e.to_string();
                    }
                }
            } else if let Some((job, plan)) = &self.review {
                ui.strong(format!(
                    "{} | {} | {} | {}",
                    job.details().name,
                    job.details().sku,
                    job.variant(),
                    job.details().revision
                ));
                egui::ScrollArea::vertical()
                    .max_height(ctx.content_rect().height() * 0.40)
                    .show(ui, |ui| {
                        ui.heading(format!("{} ({})", t("Files"), plan.paths.len()));
                        for path in &plan.paths {
                            ui.monospace(*path);
                        }
                        ui.heading(format!("{} ({})", t("Warnings"), plan.findings.len()));
                        if job.details().min_dpi.is_none() {
                            ui.label(t("Not checked: no supplier DPI threshold."));
                        }
                        ui.label(t("Bounds only. Transparency, rotated corners and text safety not checked."));
                        for finding in &plan.findings {
                            if let Some(face) = finding.face {
                                if ui.link(finding.label(lang)).clicked() {
                                    selected = Some(face);
                                    close = true;
                                }
                            } else {
                                ui.label(finding.label(lang));
                            }
                        }
                    });
                if let Some(reason) = &plan.exclusion {
                    ui.label(tr(lang, reason));
                    ui.checkbox(&mut self.allow_without, t("Continue without cutting files"));
                }
                let allowed = plan.exclusion.is_none() || self.allow_without;
                if ui
                    .add_enabled(allowed, egui::Button::new(t("Save ZIP...")))
                    .clicked()
                {
                    self.start();
                } else if ui.button(t("Edit details")).clicked() {
                    self.review = None;
                    self.error.clear();
                }
            } else {
                self.form(ui, scene, variant);
            }
            if !self.error.is_empty() {
                ui.colored_label(ui.visuals().error_fg_color, tr(lang, &self.error));
            }
            if !self.busy() && ui.button(t("Close")).clicked() {
                close = true;
            }
        });
        ((close || response.should_close()) && !self.busy(), selected)
    }
}
