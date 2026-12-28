use image::{Rgba, RgbaImage};
use mockupcraft::{
    ArtworkCoverage, Audience, JobDetails, JobSnapshot, Studio, reverse_tuck_reference,
};

#[test]
fn asymmetric_net_keeps_orientation_and_excludes_supplier_tooling() {
    let mut scene = Studio {
        coverage: ArtworkCoverage::FullNet,
        diecut: Some(reverse_tuck_reference(100., 60., 160.).unwrap()),
        ..Default::default()
    };
    scene.diecut.as_mut().unwrap().visible = false;
    scene.place(
        0,
        RgbaImage::from_fn(320, 280, |x, y| {
            Rgba([
                (x / 2) as u8,
                (y / 2) as u8,
                if x == y { 255 } else { 0 },
                255,
            ])
        }),
    );
    let job = JobSnapshot::capture(
        &scene,
        "Main",
        JobDetails {
            name: "Test".into(),
            sku: "42".into(),
            revision: "03".into(),
            audience: Audience::Printer,
            native_confirmed: true,
            ..Default::default()
        },
    )
    .unwrap();
    let files = job.proof_files().unwrap();
    assert_eq!(files.len(), 4);
    assert!(!files.iter().any(|(path, _)| path.starts_with("structure/")));
    let pdf = &files
        .iter()
        .find(|(path, _)| path == "proof/artwork-proof.pdf")
        .unwrap()
        .1;
    let doc = lopdf::Document::load_mem(pdf).unwrap();
    assert_eq!(doc.get_pages().len(), 1);
    let img = doc
        .objects
        .values()
        .filter_map(|o| o.as_stream().ok())
        .find(|s| s.dict.has(b"Width"))
        .unwrap();
    let width = img.dict.get(b"Width").unwrap().as_i64().unwrap() as usize;
    let height = img.dict.get(b"Height").unwrap().as_i64().unwrap() as usize;
    let pixels = img.get_plain_content().unwrap();
    // The flat sheet is centred in the page, with one millimetre scale on both axes.
    let px = width / 360;
    for (x, y) in [
        (30, 120),
        (100, 100),
        (200, 120),
        (300, 120),
        (110, 25),
        (110, 250),
    ] {
        let i = ((height / 2 + (y * px) - 140 * px) * width + width / 2 + x * px - 160 * px) * 3;
        assert_eq!(&pixels[i..i + 2], &[(x / 2) as u8, (y / 2) as u8]);
    }
}

#[test]
fn calibration_bar_measures_100mm() {
    let scene = Studio {
        dimensions: [142., 139.75, 137.],
        ..Studio::sample()
    };
    let job = JobSnapshot::capture(
        &scene,
        "Main",
        JobDetails {
            name: "Test".into(),
            sku: "42".into(),
            revision: "03".into(),
            audience: Audience::Client,
            ..Default::default()
        },
    )
    .unwrap();
    let files = job.proof_files().unwrap();
    let pdf = &files
        .iter()
        .find(|(path, _)| path == "proof/artwork-proof.pdf")
        .unwrap()
        .1;
    let doc = lopdf::Document::load_mem(pdf).unwrap();
    let pages = doc.get_pages();
    let (_, page_id) = pages.iter().next().unwrap();
    let page = doc.get_object(*page_id).unwrap().as_dict().unwrap();
    let media = page.get(b"MediaBox").unwrap().as_array().unwrap();
    let page_mm = media[2].as_float().unwrap() as f64 * 25.4 / 72.;
    let img = doc
        .objects
        .values()
        .filter_map(|o| o.as_stream().ok())
        .find(|s| s.dict.has(b"Width"))
        .unwrap();
    let width = img.dict.get(b"Width").unwrap().as_i64().unwrap() as usize;
    let height = img.dict.get(b"Height").unwrap().as_i64().unwrap() as usize;
    let pixels = img.get_plain_content().unwrap();
    let mut longest = 0usize;
    for y in height * 8 / 10..height {
        let row = &pixels[y * width * 3..(y + 1) * width * 3];
        let mut run = 0usize;
        for x in 0..width {
            if row[x * 3..x * 3 + 3].iter().all(|v| *v < 10) {
                run += 1;
                longest = longest.max(run);
            } else {
                run = 0;
            }
        }
    }
    let measured = longest as f64 * page_mm / width as f64;
    assert!(
        (measured - 100.).abs() <= 0.05,
        "measured {measured} mm from {longest} px"
    );
}
