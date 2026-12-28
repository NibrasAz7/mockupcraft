use image::{Rgba, RgbaImage};
use mockupcraft::{
    ArtworkCoverage, Audience, Construction, JobDetails, JobSnapshot, Studio, preflight,
    reverse_tuck_reference,
};

fn job(s: &Studio, audience: Audience, confirmed: bool, dpi: u32) -> JobSnapshot {
    JobSnapshot::capture(
        s,
        "Main",
        JobDetails {
            name: "Coffee".into(),
            sku: "01".into(),
            revision: "A".into(),
            audience,
            native_confirmed: confirmed,
            min_dpi: Some(dpi),
            ..Default::default()
        },
    )
    .unwrap()
}

#[test]
fn exact_file_lists_follow_provenance() {
    let mut s = Studio::default();
    let visuals = [
        "preview/hero.png",
        "preview/faces.png",
        "preview/folding-strip.png",
        "proof/artwork-proof.pdf",
    ];
    let mut reports = visuals.to_vec();
    reports.extend([
        "report/production-spec.pdf",
        "report/preflight.pdf",
        "manifest.json",
        "SHA256SUMS.txt",
    ]);
    let mut native = reports.clone();
    native.extend([
        "structure/native.pdf",
        "structure/native.svg",
        "structure/native.dxf",
    ]);
    let paths = |s: &Studio, audience, confirmed| preflight(&job(s, audience, confirmed, 300)).paths;
    assert_eq!(paths(&s, Audience::Client, true), visuals);
    assert_eq!(paths(&s, Audience::Printer, true), native);
    assert_eq!(paths(&s, Audience::Printer, false), reports);
    let mut reference = reverse_tuck_reference(100., 60., 160.).unwrap();
    reference.visible = false;
    s.diecut = Some(reference);
    assert_eq!(paths(&s, Audience::Printer, true), reports);
    s.diecut = None;
    s.dimensions[0] = 1.;
    assert_eq!(paths(&s, Audience::Printer, true), reports);
}

#[test]
fn checks_only_visible_panels_and_real_trim() {
    let mut s = Studio {
        construction: Construction::Sleeve,
        dimensions: [100., 60., 100.],
        ..Default::default()
    };
    let issues =
        |scene: &Studio, dpi| preflight(&job(scene, Audience::Client, false, dpi)).findings;
    assert!(
        issues(&s, 300)
            .iter()
            .any(|f| f.rule == "empty" && f.face == Some(0))
    );
    s.place(0, RgbaImage::new(1000, 1000));
    let low = issues(&s, 300);
    assert!(
        low.iter()
            .any(|f| f.rule == "dpi" && f.measured == Some(254.))
    );
    assert!(low.iter().all(|f| f.face.is_none_or(|n| n < 4)));
    assert!(!issues(&s, 250).iter().any(|f| f.rule == "dpi"));
    s.layers[0].scale = 0.5;
    assert!(
        issues(&s, 250)
            .iter()
            .any(|f| f.rule == "gap" && f.measured == Some(25.))
    );
    s.layers[0].scale = 1.;
    s.coverage = ArtworkCoverage::SideBand;
    s.place(0, RgbaImage::from_pixel(320, 100, Rgba([1, 2, 3, 255])));
    let edges: Vec<_> = issues(&s, 250)
        .into_iter()
        .filter(|f| f.rule == "bleed" && f.edge.unwrap() < 2)
        .map(|f| (f.face.unwrap(), f.edge.unwrap()))
        .collect();
    assert_eq!(edges, [(2, 1), (3, 0)]);
}
