use crate::{
    Audience, JobSnapshot, ReviewPlan,
    i18n::tr,
    preflight,
    proof::{Files, pdf},
    template::proof_label,
};
use image::{Rgba, RgbaImage};

impl JobSnapshot {
    pub fn report_files(&self) -> Result<Files, String> {
        report_files(self, &preflight(self))
    }
}

#[test]
fn arabic_readout_keeps_dimension_and_sign_order() {
    let scene = crate::Studio {
        dimensions: [142., 139.75, 137.],
        crease_allowance: 0.25,
        ..Default::default()
    };
    let job = JobSnapshot::capture(
        &scene,
        "Main",
        crate::JobDetails {
            name: "Test".into(),
            sku: "SKU-42".into(),
            revision: "03".into(),
            language: crate::i18n::Language::Arabic,
            ..Default::default()
        },
    )
    .unwrap();
    let lines = specification(&job, &preflight(&job));
    for expected in ["142 x 139.75 x 137 mm", "+0.25 mm"] {
        let line = lines.iter().find(|l| l.contains(expected)).unwrap();
        let bidi = unicode_bidi::BidiInfo::new(line, None);
        assert!(
            bidi.reorder_line(&bidi.paragraphs[0], 0..line.len())
                .contains(expected)
        );
    }
}

fn pages(job: &JobSnapshot, title: &str, lines: &[String]) -> Result<Vec<u8>, String> {
    let chunks = lines.chunks(18);
    let count = chunks.len();
    let pages = chunks.enumerate().map(|(i, rows)| {
        let mut img = RgbaImage::from_pixel(1260, 1782, Rgba([255; 4]));
        proof_label(&mut img, title, 630., 104., 54., 1140.);
        proof_label(&mut img, &job.identity(), 630., 182., 36., 1140.);
        for (j, line) in rows.iter().enumerate() {
            proof_label(&mut img, line, 630., 288. + j as f32 * 78., 34., 1140.);
        }
        proof_label(
            &mut img,
            &format!(
                "{}    |    \u{200e}{} / {count}",
                tr(
                    job.details().language,
                    "Review only - not approved for production"
                ),
                i + 1
            ),
            630.,
            1710.,
            31.,
            1140.,
        );
        img
    });
    pdf(job, pages, 6.)
}

fn specification(job: &JobSnapshot, plan: &ReviewPlan) -> Vec<String> {
    let s = job.scene();
    let d = job.details();
    let t = |key: &'static str| tr(d.language, key);
    let [w, depth, h] = s.dimensions;
    let [ow, od, oh] = s.production_dimensions();
    let blank = if let Some(die) = &plan.tooling {
        // The exported page also contains annotations and margins outside the blank.
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        for p in die.cut_paths.iter().flatten() {
            for axis in 0..2 {
                min[axis] = min[axis].min(p[axis]);
                max[axis] = max[axis].max(p[axis]);
            }
        }
        format!("{:.2} x {:.2} mm", max[0] - min[0], max[1] - min[1])
    } else {
        t("Unconfirmed").into()
    };
    let qty = d
        .quantity
        .map_or_else(|| t("Unconfirmed").to_string(), |v| v.to_string());
    let glue = if s.glue_flap_width == 0. {
        t("Auto").into()
    } else {
        format!("{} mm", s.glue_flap_width)
    };
    let mut lines = vec![
        format!(
            "{}: {}",
            t("Visual construction"),
            tr(d.language, s.construction.name())
        ),
        format!(
            "{}: {}",
            t("Geometry"),
            plan.exclusion
                .as_deref()
                .map_or(t("Native carton"), |v| tr(d.language, v))
        ),
        format!("{}: {qty}", t("Quantity")),
        format!(
            "{}: {w} x {depth} x {h} mm",
            if s.measure_inside {
                t("Inside W x D x H")
            } else {
                t("Outside W x D x H")
            }
        ),
        format!("{}: {ow:.2} x {od:.2} x {oh:.2} mm", t("Finished outside")),
        format!("{}: {blank}", t("Cut blank")),
        format!(
            "{}: {} | {} mm | {}",
            t("Board"),
            tr(d.language, s.material.spec().name),
            s.stock_thickness,
            t(if s.satin { "Satin" } else { "Matte" })
        ),
        format!(
            "{}: {}",
            t("Coverage"),
            t(match s.coverage {
                crate::ArtworkCoverage::Separate => "Separate faces",
                crate::ArtworkCoverage::FrontRight => "Front + right",
                crate::ArtworkCoverage::SideBand => "Side band",
                crate::ArtworkCoverage::FullNet => "Six-face net",
            })
        ),
        format!(
            "{}: {} / {} mm",
            t("Bleed / safe margin"),
            s.bleed,
            s.safe_margin
        ),
        format!("{}: {glue}", t("Glue flap")),
        format!(
            "{}: {:+.2} mm",
            t("Correction per panel"),
            s.crease_allowance
        ),
        t("Exterior visual only. Confirm print side and grain with printer.").into(),
        t("Preview: appearance | Proof: flat layout | Structure: native tooling if included")
            .into(),
        format!("{}: {}", t("Warnings"), plan.findings.len()),
    ];
    if plan.tooling.is_some() {
        lines.push(t("CUT: knife | CREASE: fold | GLUE: adhesive").into());
    }
    if d.language.rtl() {
        for line in &mut lines {
            if let Some((_, value)) = line.split_once(": ")
                && value.is_ascii()
            {
                line.insert(line.len() - value.len(), '\u{200e}');
            }
        }
    }
    lines
}

pub(crate) fn report_files(job: &JobSnapshot, plan: &ReviewPlan) -> Result<Files, String> {
    let d = job.details();
    if d.audience == Audience::Client {
        return Ok(Vec::new());
    }
    let t = |key: &'static str| tr(d.language, key);
    let mut lines = vec![format!(
        "{}: {} | {}",
        t("Warnings"),
        plan.findings.len(),
        t("Measured / requested")
    )];
    if let Some(reason) = &plan.exclusion {
        lines.push(format!("{}: {}", t("No tooling"), tr(d.language, reason)));
    }
    if d.min_dpi.is_none() {
        lines.push(t("Not checked: no supplier DPI threshold.").into());
    }
    lines.extend(plan.findings.iter().map(|f| f.label(d.language)));
    lines.push(t("Bounds only. Transparency, rotated corners and text safety not checked.").into());
    lines.push(t("Manual checks: copy, barcode scan, colour, scale and physical fold.").into());
    Ok(vec![
        (
            "report/production-spec.pdf".into(),
            pages(
                job,
                t("Production specification"),
                &specification(job, plan),
            )?,
        ),
        (
            "report/preflight.pdf".into(),
            pages(job, t("Preflight"), &lines)?,
        ),
    ])
}
