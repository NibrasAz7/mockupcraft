use crate::{
    Audience, Dieline, JobSnapshot,
    i18n::{Language, face_name, tr},
};

pub struct ReviewPlan {
    pub paths: Vec<&'static str>,
    pub findings: Vec<Finding>,
    pub exclusion: Option<String>,
    pub(crate) tooling: Option<Dieline>,
}

pub struct Finding {
    pub rule: &'static str,
    pub face: Option<usize>,
    pub edge: Option<usize>,
    pub measured: Option<f32>,
    pub threshold: Option<f32>,
    pub message: String,
}

impl Finding {
    pub fn label(&self, lang: Language) -> String {
        let rule = match self.rule {
            "dpi" => "Low image resolution",
            "gap" => "Uncovered margin",
            "bleed" => "Bleed",
            "empty" => "Empty face",
            "outside" => "Outside face",
            _ => "Structure",
        };
        let mut parts = vec![tr(lang, rule).to_owned()];
        if let Some(face) = self.face {
            parts.push(face_name(lang, face).into());
        }
        if let Some(edge) = self.edge {
            parts.push(
                tr(
                    lang,
                    ["Left face", "Right face", "Camera top", "Bottom edge"][edge],
                )
                .into(),
            );
        }
        if let (Some(value), Some(target)) = (self.measured, self.threshold) {
            let unit = if self.rule == "dpi" { "dpi" } else { "mm" };
            let mark = if lang.rtl() { "\u{200e}" } else { "" };
            parts.push(format!("{mark}{value:.2} / {target:.2} {unit}"));
        }
        parts.push(tr(lang, &self.message).into());
        parts.join(" | ")
    }
}

pub fn preflight(job: &JobSnapshot) -> ReviewPlan {
    let s = job.scene();
    let d = job.details();
    let mut paths = vec![
        "preview/hero.png",
        "preview/faces.png",
        "preview/folding-strip.png",
        "proof/artwork-proof.pdf",
    ];
    let mut findings = Vec::new();
    let mut tooling = None;
    let mut exclusion = None;
    if d.audience == Audience::Printer {
        paths.extend([
            "report/production-spec.pdf",
            "report/preflight.pdf",
            "manifest.json",
            "SHA256SUMS.txt",
        ]);
        if s.diecut.is_some() {
            exclusion = Some("Supplier reference attached. Native tooling excluded.".into());
        } else if !d.native_confirmed {
            exclusion = Some("Native construction not confirmed.".into());
        } else {
            match s.dieline() {
                Err(e) => exclusion = Some(e),
                Ok(die) => {
                    paths.extend([
                        "structure/native.pdf",
                        "structure/native.svg",
                        "structure/native.dxf",
                    ]);
                    for message in &die.warnings {
                        findings.push(Finding {
                            rule: "structure",
                            message: message.clone(),
                            face: None,
                            edge: None,
                            measured: None,
                            threshold: None,
                        });
                    }
                    tooling = Some(die);
                }
            }
        }
    }
    for id in 0..6 {
        if !s.construction.has_face(id) {
            continue;
        }
        let mut add = |rule, edge, measured, threshold, message: &str| {
            findings.push(Finding {
                rule,
                face: Some(id),
                edge,
                measured,
                threshold,
                message: message.into(),
            })
        };
        let Some(check) = s.artwork_print_check(id) else {
            add(
                "empty",
                None,
                None,
                None,
                "Place artwork or confirm unprinted panel.",
            );
            continue;
        };
        if let Some(min) = d.min_dpi
            && check.dpi < min as f32
        {
            add(
                "dpi",
                None,
                Some(check.dpi),
                Some(min as f32),
                "Replace image or reduce scale.",
            );
        }
        for (edge, flag) in check.flagged.into_iter().enumerate() {
            if check.insets[edge] > 0.001 {
                add(
                    "gap",
                    Some(edge),
                    Some(check.insets[edge]),
                    Some(0.),
                    "Uncovered margin. Check placement.",
                );
            } else if flag {
                add(
                    "bleed",
                    Some(edge),
                    Some((-check.insets[edge]).max(0.)),
                    Some(s.bleed as f32),
                    "Check bleed at trim.",
                );
            }
        }
        if check.insets[0] >= s.face_size(id).x
            || check.insets[1] >= s.face_size(id).x
            || check.insets[2] >= s.face_size(id).y
            || check.insets[3] >= s.face_size(id).y
        {
            add(
                "outside",
                None,
                None,
                None,
                "Artwork outside panel. Check placement.",
            );
        }
    }
    ReviewPlan {
        paths,
        findings,
        exclusion,
        tooling,
    }
}
