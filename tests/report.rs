use mockupcraft::{Audience, JobDetails, JobSnapshot, Studio, i18n::Language};

#[test]
fn mixed_script_report_preserves_values() {
    let scene = Studio {
        dimensions: [142., 139.75, 137.],
        crease_allowance: 0.25,
        ..Studio::sample()
    };
    let job = JobSnapshot::capture(
        &scene,
        "Lime",
        JobDetails {
            name: "قهوة".into(),
            sku: "SKU-42".into(),
            revision: "R03".into(),
            audience: Audience::Printer,
            native_confirmed: true,
            language: Language::Arabic,
            min_dpi: Some(600),
            ..Default::default()
        },
    )
    .unwrap();
    let files = job.report_files().unwrap();
    assert_eq!(files.len(), 2);
    for (name, data) in files {
        let doc = lopdf::Document::load_mem(&data).unwrap();
        assert!(!doc.get_pages().is_empty());
        if name.ends_with("preflight.pdf") {
            assert!(doc.get_pages().len() >= 2);
        }
        let info = doc.trailer.get(b"Info").unwrap().as_reference().unwrap();
        let title = doc
            .get_object(info)
            .unwrap()
            .as_dict()
            .unwrap()
            .get(b"Title")
            .unwrap()
            .as_str()
            .unwrap();
        assert!(String::from_utf8_lossy(title).contains("SKU-42"));
    }
}
