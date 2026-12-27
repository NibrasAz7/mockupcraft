use image::{Rgba, RgbaImage};
use mockupcraft::{
    ArtworkCoverage, Badge, Construction, MaterialPreset, Project, Studio, apply_template, panels_for,
};

#[test]
fn open_ends_have_no_ghost_panels_or_creases() {
    for (construction, folds, height) in [
        (Construction::Sleeve, 4, 184.),
        (Construction::OpenTop, 8, 216.3),
        (Construction::StraightTuck, 12, 248.6),
    ] {
        let scene = Studio {
            construction,
            ..Default::default()
        };
        let die = scene.dieline().unwrap();
        if construction == Construction::Sleeve {
            scene.render(640).save("target/sleeve-proof.png").unwrap();
            let overhead = Studio {
                pitch: 90.,
                background: None,
                shadow: false,
                ..scene.clone()
            };
            assert_eq!(overhead.render(128)[(64, 64)][3], 0);
        }
        assert_eq!(die.fold_lines.len(), folds);
        assert_eq!(panels_for(&scene).len(), folds + 1);
        assert!((die.height - height).abs() < 1e-6);
        assert_eq!(die.cut_paths[0].first(), die.cut_paths[0].last());
        assert!(die.svg().contains(construction.name()));
        assert!(die.dxf().contains(construction.name()));
        assert!(die.pdf().starts_with(b"%PDF"));
        assert_eq!(
            scene.faces().iter().any(|f| f.id == 4),
            construction.has_face(4)
        );
    }
}

#[test]
fn printer_profile_changes_four_pitches_but_not_finished_size() {
    let mut scene = Studio {
        construction: Construction::Sleeve,
        ..Default::default()
    };
    let width = scene.dieline().unwrap().width;
    let mut supplier = Studio::default();
    supplier.apply_material(MaterialPreset::KraftNatural);
    supplier.crease_allowance = 0.25;
    let profile = supplier.printer_profile().unwrap();
    scene.load_printer_profile(&profile).unwrap();
    assert_eq!(scene.material, MaterialPreset::KraftNatural);
    assert_eq!(scene.dimensions, [100., 60., 160.]);
    assert_eq!(scene.dieline().unwrap().width, width + 1.);
    let original = scene.clone();
    let mut bad: serde_json::Value = serde_json::from_slice(&profile).unwrap();
    bad["crease_allowance"] = 300.into();
    assert!(
        scene
            .load_printer_profile(bad.to_string().as_bytes())
            .is_err()
    );
    assert!(scene == original);
    let encoded = Project::from_scene(scene, 0).encode().unwrap();
    assert!(Project::decode(&encoded).unwrap().current_scene() == original);
}

#[test]
fn wrapped_seam_is_not_a_trim_edge() {
    let mut scene = Studio {
        coverage: ArtworkCoverage::FrontRight,
        ..Default::default()
    };
    scene.place(0, RgbaImage::from_pixel(160, 160, Rgba([0, 0, 0, 255])));
    scene.layers[0].offset = [1., -2.];
    let right = scene.artwork_print_check(1).unwrap();
    assert_eq!(right.insets, [-99., -1., -2., 2.]);
    assert_eq!(right.flagged, [false, true, true, true]);
    scene.layers[0].scale = 0.5;
    scene.layers[0].offset = [-20., 0.];
    assert!(!scene.artwork_print_check(0).unwrap().flagged[1]);
    scene.layers[0].angle = 90.;
    assert!(scene.fill_bleed(1));
    for id in [0, 1] {
        let check = scene.artwork_print_check(id).unwrap();
        assert_eq!(check.edge_issues, 0);
        assert!(check.insets.iter().all(|&n| n <= -2.999));
    }
}

#[test]
fn arabic_template_stays_editable_and_import_replaces_recipe() {
    let mut scene = Studio::default();
    apply_template(&mut scene, 0, 0, false, "قهوة", "صنعاء 250 g").unwrap();
    let mut recipe = scene.layers[0].template.clone().unwrap();
    recipe.badge = Badge::Circle;
    recipe.center = [0.5, 0.5];
    recipe.accent = [255, 0, 0];
    recipe.brand = "البن العربي".into();
    scene.set_template_layers(0, recipe.clone()).unwrap();
    assert_eq!(scene.paper(0, 0.5, 0.5), [255, 0, 0]);
    let encoded = Project::from_scene(scene.clone(), 0).encode().unwrap();
    assert!(encoded.len() < 10_000);
    let restored = Project::decode(&encoded).unwrap().current_scene();
    assert!(scene == restored);
    assert_eq!(restored.layers[0].template.as_ref(), Some(&recipe));
    recipe.product = "A & B <250>".into();
    let svg = recipe.artwork_svg(0).unwrap();
    assert!(svg.contains("البن العربي</text>"));
    assert!(svg.contains("A &amp; B &lt;250&gt;</text>"));
    assert!(svg.contains("<circle id=\"badge\""));
    std::fs::write("target/editable-proof.svg", svg).unwrap();
    restored.layers[0]
        .image
        .as_ref()
        .unwrap()
        .save("target/arabic-proof.png")
        .unwrap();
    scene.place(0, RgbaImage::new(10, 10));
    assert!(scene.layers[0].template.is_none());
    let encoded = Project::from_scene(scene.clone(), 0).encode().unwrap();
    assert!(Project::decode(&encoded).unwrap().current_scene() == scene);
}
