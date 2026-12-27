use image::{Rgba, RgbaImage, imageops};
use mockupcraft::{ArtworkCoverage, Studio, TEMPLATES, apply_template, preview_image};

#[test]
fn template_catalog_is_traceable_and_commercially_usable() {
    assert!(TEMPLATES.len() >= 8);
    for template in TEMPLATES {
        assert!(template.source.starts_with("https://images.unsplash.com/"));
        assert!(template.license.contains("commercial"));
        assert!(!template.photo.is_empty());
        assert!(image::load_from_memory(template.photo).is_ok());
    }
}

#[test]
fn applying_full_template_coordinates_faces_without_wrap() {
    let mut scene = Studio {
        coverage: ArtworkCoverage::FrontRight,
        ..Default::default()
    };
    let name = apply_template(&mut scene, 0, 0, true, "Aster", "Roast").unwrap();
    assert_eq!(name, "Roast Ember");
    assert_eq!(scene.coverage, ArtworkCoverage::Separate);
    for face in 0..6 {
        assert!(scene.layers[face].image.is_some());
        assert_eq!(scene.layers[face].scale, 1.);
        assert_eq!(scene.layers[face].offset, [0., 0.]);
    }
    assert!(scene.artwork_dpi(0).unwrap() >= 240.);
}

#[test]
fn applying_template_to_active_face_only_leaves_other_faces_untouched() {
    let mut scene = Studio::default();
    apply_template(&mut scene, 2, 1, false, "", "",).unwrap();
    assert!(scene.layers[0].image.is_none());
    assert!(scene.layers[1].image.is_some());
    assert!(scene.layers[2].image.is_none());
}


#[test]
fn applying_template_to_wrapped_right_face_disables_wrap_so_result_is_visible() {
    let mut scene = Studio {
        coverage: ArtworkCoverage::FrontRight,
        ..Default::default()
    };
    apply_template(&mut scene, 0, 1, false, "Aster", "Roast").unwrap();
    assert_eq!(scene.coverage, ArtworkCoverage::Separate);
    assert!(scene.layers[1].image.is_some());
}


#[test]
fn applying_template_to_a_shared_face_returns_to_separate_face_artwork() {
    let mut scene = Studio {
        coverage: ArtworkCoverage::FullNet,
        ..Default::default()
    };
    apply_template(&mut scene, 0, 5, false, "Aster", "Roast").unwrap();
    assert_eq!(scene.coverage, ArtworkCoverage::Separate);
    assert!(scene.layers[5].image.is_some());
}

#[test]
fn template_previews_are_nonblank_and_contact_sheet_is_written() {
    let tile_w = 180;
    let tile_h = 260;
    let cols = 4;
    let rows = TEMPLATES.len().div_ceil(cols);
    let mut sheet = RgbaImage::from_pixel((tile_w * cols) as u32, (tile_h * rows) as u32, Rgba([31, 34, 36, 255]));
    for (i, _) in TEMPLATES.iter().enumerate() {
        let preview = preview_image(i, 280).unwrap();
        assert!(preview.width() > 100);
        let first = preview[(preview.width() / 3, preview.height() / 3)];
        let second = preview[(preview.width() * 2 / 3, preview.height() * 2 / 3)];
        assert_ne!(first, second);
        let thumb = imageops::resize(&preview, tile_w as u32, tile_h as u32, imageops::FilterType::Triangle);
        let x = ((i % cols) * tile_w) as u32;
        let y = ((i / cols) * tile_h) as u32;
        imageops::overlay(&mut sheet, &thumb, x as i64, y as i64);
    }
    std::fs::create_dir_all("target").unwrap();
    sheet.save("target/template-gallery.png").unwrap();
}

#[test]
fn templated_project_roundtrips_without_losing_coordinated_artwork() {
    let mut scene = Studio::default();
    apply_template(&mut scene, 0, 0, true, "Aster", "Roast").unwrap();
    let project = mockupcraft::Project::from_scene(scene.clone(), 0);
    let encoded = project.encode().unwrap();
    assert!(encoded.len() < 16 * 1024);
    let decoded = mockupcraft::Project::decode(&encoded).unwrap();
    let restored = decoded.current_scene();
    assert_eq!(restored.paper(0, 0.5, 0.8), scene.paper(0, 0.5, 0.8));
    assert!(restored.layers[1].image.is_some());
}
