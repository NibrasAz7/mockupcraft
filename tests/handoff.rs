use image::{Rgba, RgbaImage};
use mockupcraft::{Audience, JobDetails, JobSnapshot, Project, Studio, i18n::Language, sha256_hex};
use std::{fs, io::Read, sync::atomic::AtomicBool};
use zip::ZipArchive;

#[test]
fn snapshot_keeps_selected_variant() {
    let mut project = Project::from_scene(Studio::default(), 0);
    project.duplicate_current("Lime");
    let mut live = project.current_scene();
    live.place(0, RgbaImage::from_pixel(10, 16, Rgba([2, 200, 3, 255])));
    let before = project.encode().unwrap();
    let mut details = JobDetails {
        name: "Drinks".into(),
        sku: "SKU-42".into(),
        revision: " ".into(),
        ..Default::default()
    };
    assert!(JobSnapshot::capture(&live, project.current_name(), details.clone()).is_err());
    details.revision = "03".into();
    let job = JobSnapshot::capture(&live, project.current_name(), details).unwrap();
    assert_eq!(before, project.encode().unwrap());
    project.select_variant(0);
    live.layers[0].image = None;
    assert_eq!(job.variant(), "Lime");
    assert_eq!(job.details().revision, "03");
    assert_eq!(job.scene().paper(0, 0.5, 0.5), [2, 200, 3]);
}

#[test]
fn printer_and_client_packs_are_distinct_and_verified() {
    let dir = tempfile::tempdir().unwrap();
    let mut details = JobDetails {
        name: "قهوة".into(),
        sku: "SKU-42".into(),
        revision: "R03".into(),
        audience: Audience::Printer,
        language: Language::Arabic,
        native_confirmed: true,
        min_dpi: Some(300),
        ..Default::default()
    };
    let scene = Studio {
        dimensions: [142., 139.75, 137.],
        crease_allowance: 0.25,
        ..Studio::sample()
    };
    let cancel = AtomicBool::new(false);
    for (audience, count) in [(Audience::Printer, 11), (Audience::Client, 4)] {
        details.audience = audience;
        let job = JobSnapshot::capture(&scene, "Lime", details.clone()).unwrap();
        let path = dir.path().join(job.suggested_name());
        job.export_pack(&path, false, &cancel).unwrap();
        let bytes = fs::read(&path).unwrap();
        let mut archive = ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        assert_eq!(archive.len(), count);
        assert!(
            archive
                .file_names()
                .all(|n| !n.contains("mcproj") && !n.contains("SKU"))
        );
        if audience == Audience::Printer {
            let mut sums = String::new();
            archive
                .by_name("SHA256SUMS.txt")
                .unwrap()
                .read_to_string(&mut sums)
                .unwrap();
            assert_eq!(sums.lines().count(), 10);
            for line in sums.lines() {
                let (hash, name) = line.split_once("  ").unwrap();
                let mut body = vec![];
                archive
                    .by_name(name)
                    .unwrap()
                    .read_to_end(&mut body)
                    .unwrap();
                assert_eq!(hash, sha256_hex(&body));
                body[0] ^= 1;
                assert_ne!(hash, sha256_hex(&body));
            }
        } else {
            assert!(
                archive
                    .file_names()
                    .all(|n| n.starts_with("preview/") || n.starts_with("proof/"))
            );
        }
        if let Ok(out) = std::env::var("MOCKUPCRAFT_TEST_DIR") {
            fs::copy(&path, std::path::Path::new(&out).join(job.suggested_name())).unwrap();
        }
        assert!(job.export_pack(&path, false, &cancel).is_err());
        assert_eq!(bytes, fs::read(path).unwrap());
    }
}

#[test]
fn no_silent_downgrade_or_partial_archive() {
    let dir = tempfile::tempdir().unwrap();
    let job = JobSnapshot::capture(
        &Studio::default(),
        "Main",
        JobDetails {
            name: "../test".into(),
            sku: "X:Y".into(),
            revision: "01".into(),
            audience: Audience::Printer,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!job.suggested_name().contains(['/', ':', '\\']));
    let path = dir.path().join("job.zip");
    assert!(
        job.export_pack(&path, false, &AtomicBool::new(false))
            .is_err()
    );
    assert!(
        job.export_pack(&path, true, &AtomicBool::new(true))
            .is_err()
    );
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    let not_a_directory = dir.path().join("not-a-directory");
    fs::write(&not_a_directory, b"occupied").unwrap();
    assert!(
        job.export_pack(
            &not_a_directory.join("job.zip"),
            true,
            &AtomicBool::new(false)
        )
        .is_err()
    );
    fs::remove_file(not_a_directory).unwrap();
    job.export_pack(&path, true, &AtomicBool::new(false))
        .unwrap();
    let zip = ZipArchive::new(fs::File::open(path).unwrap()).unwrap();
    assert_eq!(zip.len(), 8);
    assert!(!zip.file_names().any(|n| n.starts_with("structure/")));
}
