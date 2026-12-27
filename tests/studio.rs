use image::{Rgba, RgbaImage};
use mockupcraft::{ArtworkCoverage, MaterialPreset, Studio};




#[test]
fn positive_artwork_angle_turns_the_image_clockwise() {
    let mut image = RgbaImage::new(20, 10);
    for x in 0..20 {
        for y in 0..10 {
            image.put_pixel(x, y, Rgba(if x < 10 { [255, 0, 0, 255] } else { [0, 0, 255, 255] }));
        }
    }
    let mut scene = Studio::default();
    scene.place(0, image);
    scene.layers[0].angle = 90.;
    assert_eq!(scene.paper(0, 0.5, 0.51), [0, 0, 255]);
    assert_eq!(scene.paper(0, 0.5, 0.49), [255, 0, 0]);
}

#[test]
fn artwork_transform_reports_clockwise_rotated_bounds_in_face_millimetres() {
    let mut scene = Studio::default();
    scene.place(0, RgbaImage::from_pixel(20, 10, Rgba([255, 0, 0, 255])));
    scene.layers[0].angle = 90.;
    let transform = scene.artwork_transform(0).unwrap();
    assert_eq!(transform.face_size, [100., 160.]);
    assert!((transform.center[0] - 50.).abs() < 0.001);
    assert!((transform.center[1] - 80.).abs() < 0.001);
    assert!(transform.polygon[1][1] > transform.center[1]);
    assert!(transform.polygon[0][0] > transform.center[0]);
}

#[test]
fn artwork_transform_uses_wrapped_right_face_coordinates() {
    let mut scene = Studio { coverage: ArtworkCoverage::FrontRight, ..Default::default() };
    scene.place(0, RgbaImage::from_pixel(20, 10, Rgba([255, 0, 0, 255])));
    let transform = scene.artwork_transform(1).unwrap();
    assert!((transform.center[0] + 20.).abs() < 0.001);
    assert_eq!(transform.face_size, [60., 160.]);
}

#[test]
fn material_presets_apply_visual_and_production_defaults() {
    let mut scene = Studio::default();
    scene.apply_material(MaterialPreset::KraftNatural);
    let kraft = MaterialPreset::KraftNatural.spec();
    assert_eq!(scene.stock_thickness, kraft.thickness);
    assert_eq!(scene.flap_clearance, kraft.flap_clearance);
    assert_eq!(scene.corner_radius, kraft.corner_radius);
    assert!(!scene.satin);
    assert_eq!(scene.paper(0, 0.5, 0.5), kraft.surface);

    scene.apply_material(MaterialPreset::PremiumBlack);
    assert_eq!(scene.material, MaterialPreset::PremiumBlack);
    assert!(scene.satin);
    assert_eq!(scene.paper(0, 0.5, 0.5), [37, 40, 43]);
}

#[test]
fn uncoated_material_mutes_artwork_more_than_coated_whiteboard() {
    let art = RgbaImage::from_pixel(100, 160, Rgba([255, 0, 0, 255]));
    let mut white = Studio::default();
    white.place(0, art.clone());
    let mut kraft = Studio::default();
    kraft.apply_material(MaterialPreset::KraftNatural);
    kraft.place(0, art);
    let coated = white.paper(0, 0.5, 0.5);
    let natural = kraft.paper(0, 0.5, 0.5);
    assert!(natural[0] < coated[0]);
    assert!(natural[1] > coated[1]);
}

#[test]
fn every_material_preset_produces_valid_default_diecut_geometry() {
    for material in MaterialPreset::ALL {
        let mut scene = Studio::default();
        scene.apply_material(material);
        let dimensions = scene.production_dimensions();
        let dieline = mockupcraft::Dieline::straight_tuck_end_with_options(
            dimensions[0],
            dimensions[1],
            dimensions[2],
            scene.diecut_options(),
        );
        assert!(dieline.is_ok(), "{} failed", material.spec().name);
    }
}


#[test]
fn material_gallery_is_written_and_presets_are_visually_distinct() {
    use image::imageops;
    let tile = 300;
    let cols = MaterialPreset::ALL.len();
    let mut sheet = RgbaImage::from_pixel(
        tile * cols as u32,
        tile * 2,
        Rgba([239, 236, 228, 255]),
    );
    let mut centers = Vec::new();
    for (i, material) in MaterialPreset::ALL.into_iter().enumerate() {
        let mut blank = Studio::default();
        blank.apply_material(material);
        let blank_render = blank.render(tile);
        centers.push(blank_render[(tile / 2, tile / 2)]);
        imageops::overlay(&mut sheet, &blank_render, (i as u32 * tile) as i64, 0);

        let mut printed = Studio::sample();
        printed.apply_material(material);
        let printed_render = printed.render(tile);
        imageops::overlay(&mut sheet, &printed_render, (i as u32 * tile) as i64, tile as i64);
    }
    for i in 0..centers.len() {
        for j in i + 1..centers.len() {
            assert_ne!(centers[i], centers[j], "materials {i} and {j} look identical");
        }
    }
    std::fs::create_dir_all("target").unwrap();
    sheet.save("target/material-gallery.png").unwrap();
}

#[test]
fn rotated_art_can_be_aligned_to_a_physical_edge() {
    let mut s = Studio::default();
    s.place(0, RgbaImage::from_pixel(20, 40, Rgba([80, 100, 120, 255])));
    s.layers[0].angle = 90.;
    s.align(0, 1, 1.);
    // 2:1 artwork on 100 x 160 mm face is 50 mm high after fitting.
    assert_eq!(s.layers[0].offset, [0., 55.]);
    assert_eq!(s.paper(0, 0.5, 0.99), [80, 100, 120]);
    assert_ne!(s.paper(0, 0.5, 0.6), [80, 100, 120]);
}

#[test]
fn selecting_hidden_face_makes_it_visible_without_moving_visible_faces() {
    let mut s = Studio::default();
    let camera = (s.yaw, s.pitch);
    s.reveal(1);
    assert_eq!(camera, (s.yaw, s.pitch));
    for id in [2, 4, 5, 3, 0] {
        s.reveal(id);
        assert!(s.faces().iter().any(|face| face.id == id));
    }
}

#[test]
fn png_preserves_exact_backdrop_and_alpha() {
    let mut s = Studio {
        background: Some([5, 21, 40]),
        ..Default::default()
    };
    let bytes = s.png(256).unwrap();
    let frame = image::load_from_memory(&bytes).unwrap().to_rgba8();
    assert_eq!(frame.dimensions(), (256, 256));
    assert_eq!(frame[(0, 0)], Rgba([5, 21, 40, 255]));
    s.background = None;
    let clear = image::load_from_memory(&s.png(256).unwrap())
        .unwrap()
        .to_rgba8();
    assert_eq!(clear[(0, 0)][3], 0);
    assert_eq!(clear[(128, 128)], frame[(128, 128)]);
}

#[test]
fn wrap_continues_at_the_right_edge_without_restarting() {
    let mut s = Studio {
        coverage: ArtworkCoverage::FrontRight,
        ..Default::default()
    };
    s.place(
        0,
        RgbaImage::from_fn(160, 160, |x, _| Rgba([x as u8, 0, 0, 255])),
    );
    assert_eq!(s.paper(0, 0.995, 0.5)[0], 99);
    assert_eq!(s.paper(1, 0.01, 0.5)[0], 100);
    assert_eq!(s.paper(1, 0.99, 0.5)[0], 159);
}


#[test]
fn side_band_uses_one_continuous_strip_across_all_vertical_faces() {
    let mut image = RgbaImage::from_pixel(320, 160, Rgba([0, 0, 0, 255]));
    for (x, _y, pixel) in image.enumerate_pixels_mut() {
        *pixel = Rgba(match x {
            0..=59 => [210, 30, 30, 255],
            60..=159 => [30, 180, 60, 255],
            160..=219 => [40, 80, 220, 255],
            _ => [230, 200, 30, 255],
        });
    }
    let mut scene = Studio {
        coverage: ArtworkCoverage::SideBand,
        ..Default::default()
    };
    scene.place(0, image);
    assert_eq!(scene.paper(3, 0.5, 0.5), [210, 30, 30]);
    assert_eq!(scene.paper(0, 0.5, 0.5), [30, 180, 60]);
    assert_eq!(scene.paper(1, 0.5, 0.5), [40, 80, 220]);
    assert_eq!(scene.paper(2, 0.5, 0.5), [230, 200, 30]);
}

#[test]
fn full_net_maps_one_artwork_sheet_to_all_six_faces() {
    let mut image = RgbaImage::from_pixel(320, 280, Rgba([0, 0, 0, 255]));
    let fill = |image: &mut RgbaImage, x0: u32, x1: u32, y0: u32, y1: u32, color: [u8; 4]| {
        for x in x0..x1 {
            for y in y0..y1 {
                image.put_pixel(x, y, Rgba(color));
            }
        }
    };
    fill(&mut image, 0, 60, 60, 220, [210, 30, 30, 255]);
    fill(&mut image, 60, 160, 60, 220, [30, 180, 60, 255]);
    fill(&mut image, 160, 220, 60, 220, [40, 80, 220, 255]);
    fill(&mut image, 220, 320, 60, 220, [230, 200, 30, 255]);
    fill(&mut image, 60, 160, 0, 60, [30, 200, 220, 255]);
    fill(&mut image, 60, 160, 220, 280, [210, 30, 200, 255]);
    let mut scene = Studio {
        coverage: ArtworkCoverage::FullNet,
        ..Default::default()
    };
    scene.place(0, image);
    assert_eq!(scene.paper(3, 0.5, 0.5), [210, 30, 30]);
    assert_eq!(scene.paper(0, 0.5, 0.5), [30, 180, 60]);
    assert_eq!(scene.paper(1, 0.5, 0.5), [40, 80, 220]);
    assert_eq!(scene.paper(2, 0.5, 0.5), [230, 200, 30]);
    assert_eq!(scene.paper(4, 0.5, 0.5), [30, 200, 220]);
    assert_eq!(scene.paper(5, 0.5, 0.5), [210, 30, 200]);
}


#[test]
fn full_net_compacts_missing_top_and_base_panels() {
    let mut sleeve_image = RgbaImage::from_pixel(320, 160, Rgba([0, 0, 0, 255]));
    for x in 60..160 {
        for y in 0..160 {
            sleeve_image.put_pixel(x, y, Rgba([30, 180, 60, 255]));
        }
    }
    let mut sleeve = Studio {
        construction: mockupcraft::Construction::Sleeve,
        coverage: ArtworkCoverage::FullNet,
        ..Default::default()
    };
    sleeve.place(0, sleeve_image);
    assert_eq!(sleeve.net_size().y, 160.);
    assert_eq!(sleeve.paper(0, 0.5, 0.5), [30, 180, 60]);

    let mut open_top_image = RgbaImage::from_pixel(320, 220, Rgba([0, 0, 0, 255]));
    for x in 60..160 {
        for y in 160..220 {
            open_top_image.put_pixel(x, y, Rgba([210, 30, 200, 255]));
        }
    }
    let mut open_top = Studio {
        construction: mockupcraft::Construction::OpenTop,
        coverage: ArtworkCoverage::FullNet,
        ..Default::default()
    };
    open_top.place(0, open_top_image);
    assert_eq!(open_top.net_size().y, 220.);
    assert_eq!(open_top.paper(5, 0.5, 0.5), [210, 30, 200]);
}

#[test]
fn legacy_wrapped_project_migrates_to_front_right_coverage() {
    let scene = Studio {
        coverage: ArtworkCoverage::FrontRight,
        ..Default::default()
    };
    let encoded = mockupcraft::Project::from_scene(scene, 0).encode().unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    for variant in value["variants"].as_array_mut().unwrap() {
        variant["scene"].as_object_mut().unwrap().remove("coverage");
    }
    let migrated = serde_json::to_string(&value).unwrap();
    let decoded = mockupcraft::Project::decode(&migrated).unwrap();
    assert_eq!(decoded.current_scene().coverage, ArtworkCoverage::FrontRight);
}


#[test]
fn continuous_coverage_does_not_flag_fold_edges_as_trim() {
    let image = RgbaImage::from_pixel(320, 160, Rgba([50, 80, 120, 255]));
    let mut side = Studio {
        coverage: ArtworkCoverage::SideBand,
        ..Default::default()
    };
    side.place(0, image);
    let front = side.artwork_print_check(0).unwrap();
    assert!(!front.flagged[0]);
    assert!(!front.flagged[1]);
    assert!(front.flagged[2]);
    assert!(front.flagged[3]);

    side.layers[0].scale = 0.5;
    side.layers[0].offset[0] = -78.;
    assert!(side.artwork_print_check(3).unwrap().flagged[0]);
    side.layers[0].offset[0] = 78.;
    assert!(side.artwork_print_check(2).unwrap().flagged[1]);

    let image = RgbaImage::from_pixel(320, 280, Rgba([50, 80, 120, 255]));
    let mut net = Studio {
        coverage: ArtworkCoverage::FullNet,
        ..Default::default()
    };
    net.place(0, image);
    assert!(net.artwork_print_check(0).unwrap().flagged.iter().all(|flag| !flag));
    let lid = net.artwork_print_check(4).unwrap();
    assert!(!lid.flagged[3]);
    assert!(lid.flagged[2]);

    net.layers[0].scale = 0.5;
    net.layers[0].offset[0] = -78.;
    assert!(net.artwork_print_check(3).unwrap().flagged[0]);
    net.layers[0].offset[0] = 78.;
    assert!(net.artwork_print_check(2).unwrap().flagged[1]);
}

#[test]
fn coverage_choice_roundtrips_in_projects() {
    let scene = Studio {
        coverage: ArtworkCoverage::SideBand,
        ..Default::default()
    };
    let encoded = mockupcraft::Project::from_scene(scene, 0).encode().unwrap();
    let decoded = mockupcraft::Project::decode(&encoded).unwrap();
    assert_eq!(decoded.current_scene().coverage, ArtworkCoverage::SideBand);
}


#[test]
fn sample_carton_covers_all_six_faces() {
    let mut scene = Studio::sample();
    assert!(scene.layers.iter().all(|layer| layer.image.is_some()));
    let tile = 320;
    let mut sheet = RgbaImage::from_pixel(tile * 4, tile, Rgba([239, 236, 228, 255]));
    for (index, (yaw, pitch)) in [(32., 18.), (-32., 18.), (180., 18.), (32., -58.)].into_iter().enumerate() {
        scene.yaw = yaw;
        scene.pitch = pitch;
        image::imageops::overlay(&mut sheet, &scene.render(tile), index as i64 * tile as i64, 0);
    }
    sheet.save("target/sample-six-face-preview.png").unwrap();
}


#[test]
fn full_net_preview_contact_sheet_is_written() {
    let mut image = RgbaImage::from_pixel(320, 280, Rgba([240, 236, 224, 255]));
    let fill = |image: &mut RgbaImage, x0: u32, x1: u32, y0: u32, y1: u32, color: [u8; 4]| {
        for x in x0..x1 {
            for y in y0..y1 {
                image.put_pixel(x, y, Rgba(color));
            }
        }
    };
    fill(&mut image, 0, 60, 60, 220, [154, 52, 48, 255]);
    fill(&mut image, 60, 160, 60, 220, [226, 111, 55, 255]);
    fill(&mut image, 160, 220, 60, 220, [238, 181, 64, 255]);
    fill(&mut image, 220, 320, 60, 220, [66, 125, 104, 255]);
    fill(&mut image, 60, 160, 0, 60, [36, 71, 83, 255]);
    fill(&mut image, 60, 160, 220, 280, [74, 48, 82, 255]);
    let mut scene = Studio {
        coverage: ArtworkCoverage::FullNet,
        ..Default::default()
    };
    scene.place(0, image);
    let tile = 384;
    let mut sheet = RgbaImage::from_pixel(tile * 4, tile, Rgba([239, 236, 228, 255]));
    for (index, (yaw, pitch)) in [(32., 18.), (-32., 18.), (180., 18.), (32., -58.)].into_iter().enumerate() {
        scene.yaw = yaw;
        scene.pitch = pitch;
        image::imageops::overlay(&mut sheet, &scene.render(tile), index as i64 * tile as i64, 0);
    }
    std::fs::create_dir_all("target").unwrap();
    sheet.save("target/fullnet-preview.png").unwrap();
}

#[test]
fn demo_exports_a_full_size_product_shot() {
    let studio = Studio::sample();
    let shot = studio.png(2048).unwrap();
    assert_eq!(image::load_from_memory(&shot).unwrap().width(), 2048);
    std::fs::write("target/carton-preview.png", shot).unwrap();
}

#[test]
fn undo_groups_a_continuous_adjustment_into_one_step() {
    use std::time::{Duration, Instant};
    let mut history = mockupcraft::EditHistory::default();
    let start = Instant::now();
    history.record(&1, start, Duration::from_millis(500));
    history.record(
        &2,
        start + Duration::from_millis(100),
        Duration::from_millis(500),
    );
    history.record(
        &3,
        start + Duration::from_millis(200),
        Duration::from_millis(500),
    );
    assert_eq!(history.len(), 1);
    assert_eq!(history.undo(), Some(1));
    assert_eq!(history.undo(), None);
}

#[test]
fn undo_starts_a_new_step_after_an_idle_gap() {
    use std::time::{Duration, Instant};
    let mut history = mockupcraft::EditHistory::default();
    let start = Instant::now();
    history.record(&1, start, Duration::from_millis(500));
    history.record(
        &2,
        start + Duration::from_millis(501),
        Duration::from_millis(500),
    );
    assert_eq!(history.len(), 2);
    assert_eq!(history.undo(), Some(2));
    assert_eq!(history.undo(), Some(1));
}

#[test]
fn project_roundtrip_preserves_scene_variants_and_artwork() {
    let mut scene = Studio::sample();
    scene.dimensions = [110., 65., 170.];
    scene.yaw = -24.;
    scene.pitch = 31.;
    scene.zoom = 1.4;
    scene.saved_view = Some([32., 18., 1.]);
    scene.stock_thickness = 0.5;
    scene.bleed = 4.;
    scene.safe_margin = 6.;
    scene.flap_clearance = 1.1;
    scene.corner_radius = 1.4;
    scene.glue_flap_width = 19.;
    scene.measure_inside = true;
    scene.fold = 0.35;
    scene.material = MaterialPreset::RecycledGrey;
    let mut project = mockupcraft::Project::from_scene(scene.clone(), 0);
    project.rename_current("Coffee A");
    project.duplicate_current("Coffee B");
    project.select_variant(0);
    project.replace_current_scene(scene.clone(), 0);
    let encoded = project.encode().unwrap();
    let decoded = mockupcraft::Project::decode(&encoded).unwrap();
    assert_eq!(decoded.variant_names(), vec!["Coffee A", "Coffee B"]);
    let restored = decoded.current_scene();
    assert_eq!(restored.dimensions, [110., 65., 170.]);
    assert_eq!(restored.yaw, -24.);
    assert_eq!(restored.saved_view, Some([32., 18., 1.]));
    assert_eq!(restored.stock_thickness, 0.5);
    assert_eq!(restored.bleed, 4.);
    assert_eq!(restored.safe_margin, 6.);
    assert_eq!(restored.flap_clearance, 1.1);
    assert_eq!(restored.corner_radius, 1.4);
    assert_eq!(restored.glue_flap_width, 19.);
    assert!(restored.measure_inside);
    assert_eq!(restored.fold, 0.35);
    assert_eq!(restored.material, MaterialPreset::RecycledGrey);
    assert_eq!(restored.paper(0, 0.5, 0.5), scene.paper(0, 0.5, 0.5));
}


#[test]
fn projects_saved_before_materials_default_to_coated_whiteboard() {
    let project = mockupcraft::Project::from_scene(Studio::default(), 0);
    let encoded = project.encode().unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    for variant in value["variants"].as_array_mut().unwrap() {
        variant["scene"].as_object_mut().unwrap().remove("material");
        variant["scene"]
            .as_object_mut()
            .unwrap()
            .remove("construction");
        variant["scene"]
            .as_object_mut()
            .unwrap()
            .remove("crease_allowance");
        for layer in variant["scene"]["layers"].as_array_mut().unwrap() {
            layer.as_object_mut().unwrap().remove("template");
        }
    }
    value["version"] = 1.into();
    let decoded = mockupcraft::Project::decode(&value.to_string()).unwrap();
    assert_eq!(decoded.current_scene().material, MaterialPreset::SbsWhite);
}



#[test]
fn diecut_reference_roundtrips_and_invalid_project_references_are_rejected() {
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="50mm" viewBox="0 0 100 50"><path d="M 0 0 L 100 0 L 100 50"/></svg>"#;
    let reference = mockupcraft::DiecutReference::from_bytes("reference.svg", "svg", svg).unwrap();
    let scene = Studio { diecut: Some(reference.clone()), ..Default::default() };
    let encoded = mockupcraft::Project::from_scene(scene, 0).encode().unwrap();
    let decoded = mockupcraft::Project::decode(&encoded).unwrap();
    assert_eq!(decoded.current_scene().diecut, Some(reference));

    let mut invalid: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    invalid["variants"][0]["scene"]["diecut"]["scale"] = serde_json::json!(0.0);
    assert!(mockupcraft::Project::decode(&invalid.to_string()).is_err());
}

#[test]
fn arbitrary_artwork_angles_roundtrip_and_legacy_quarter_turns_still_load() {
    let mut scene = Studio::default();
    scene.place(0, RgbaImage::from_pixel(2, 2, Rgba([1, 2, 3, 255])));
    scene.layers[0].angle = 37.5;
    let encoded = mockupcraft::Project::from_scene(scene, 0).encode().unwrap();
    let decoded = mockupcraft::Project::decode(&encoded).unwrap();
    assert_eq!(decoded.current_scene().layers[0].angle, 37.5);

    let mut legacy: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    let layer = &mut legacy["variants"][0]["scene"]["layers"][0];
    layer.as_object_mut().unwrap().remove("angle");
    layer["turn"] = 1.into();
    let decoded = mockupcraft::Project::decode(&legacy.to_string()).unwrap();
    assert_eq!(decoded.current_scene().layers[0].angle, 90.);
}

#[test]
fn project_decode_rejects_newer_versions_and_empty_variant_lists() {
    let mut scene = Studio::default();
    scene.place(0, RgbaImage::from_pixel(2, 2, Rgba([1, 2, 3, 255])));
    let project = mockupcraft::Project::from_scene(scene, 0);
    let encoded = project.encode().unwrap();
    let mut newer_value: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    newer_value["version"] = 99.into();
    assert!(mockupcraft::Project::decode(&newer_value.to_string()).is_err());
    let mut value: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    value["variants"] = serde_json::json!([]);
    assert!(mockupcraft::Project::decode(&value.to_string()).is_err());
}


#[test]
fn project_decode_rejects_nonfinite_or_out_of_range_scene_values() {
    let project = mockupcraft::Project::from_scene(Studio::default(), 0);
    let encoded = project.encode().unwrap();
    for (path, value) in [
        (vec!["dimensions", "0"], serde_json::json!(-10.0)),
        (vec!["zoom"], serde_json::json!(20.0)),
        (vec!["stock_thickness"], serde_json::json!(0.0)),
    ] {
        let mut scene_value: serde_json::Value = serde_json::from_str(&encoded).unwrap();
        let mut scene = &mut scene_value["variants"][0]["scene"];
        for key in &path {
            scene = if key.parse::<usize>().is_ok() {
                &mut scene[key.parse::<usize>().unwrap()]
            } else {
                &mut scene[*key]
            };
        }
        *scene = value;
        assert!(mockupcraft::Project::decode(&scene_value.to_string()).is_err());
    }

    let mut scene_value: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    scene_value["variants"][0]["scene"]["layers"][0]["scale"] = serde_json::json!(0.0);
    assert!(mockupcraft::Project::decode(&scene_value.to_string()).is_err());

    let mut scene_value: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    scene_value["variants"][0]["scene"]["material"] = serde_json::json!("unobtainium");
    assert!(mockupcraft::Project::decode(&scene_value.to_string()).is_err());
}

#[test]
fn project_file_roundtrip_uses_atomic_compatible_bytes() {
    let scene = Studio::sample();
    let mut project = mockupcraft::Project::from_scene(scene, 2);
    project.rename_current("Stored variant");
    let path = std::env::temp_dir().join(format!("mockupcraft-test-{}.mcproj", std::process::id()));
    project.save(&path).unwrap();
    let loaded = mockupcraft::Project::load(&path).unwrap();
    assert_eq!(loaded.active_face(), 2);
    assert_eq!(loaded.variant_names(), vec!["Stored variant"]);
    assert!(path.metadata().unwrap().len() > 1000);
    let _ = std::fs::remove_file(path);
}

#[test]
fn variant_switching_retains_independent_scene_edits() {
    let first = Studio::default();
    let second = Studio {
        dimensions: [120., 70., 180.],
        ..Default::default()
    };
    let mut project = mockupcraft::Project::from_scene(first.clone(), 0);
    project.replace_current_scene(first, 0);
    project.duplicate_current("Second");
    project.replace_current_scene(second.clone(), 1);
    assert_eq!(project.current_scene().dimensions, second.dimensions);
    assert!(project.select_variant(0));
    assert_eq!(project.current_scene().dimensions, [100., 60., 160.]);
    assert!(project.select_variant(1));
    assert_eq!(project.current_scene().dimensions, second.dimensions);
}

#[test]
fn project_exposes_current_variant_name_and_history_can_be_cleared() {
    let scene = Studio::default();
    let mut project = mockupcraft::Project::from_scene(scene, 0);
    project.rename_current("Edition");
    assert_eq!(project.current_name(), "Edition");
    let mut history = mockupcraft::EditHistory::default();
    history.record(&1, std::time::Instant::now(), std::time::Duration::ZERO);
    assert_eq!(history.len(), 1);
    history.clear();
    assert!(history.is_empty());
}

#[test]
fn artwork_resolution_is_reported_at_physical_print_size() {
    let mut scene = Studio::default();
    scene.place(0, RgbaImage::from_pixel(100, 160, Rgba([1, 2, 3, 255])));
    let dpi = scene.artwork_dpi(0).unwrap();
    assert!((dpi - 25.4).abs() < 0.01);
    assert!(scene.artwork_dpi(1).is_none());
}

#[test]
fn artwork_print_check_counts_close_edges_and_missing_bleed() {
    let mut scene = Studio::default();
    scene.place(0, RgbaImage::from_pixel(100, 160, Rgba([1, 2, 3, 255])));
    assert_eq!(scene.artwork_print_check(0).unwrap().edge_issues, 4);

    scene.layers[0].scale = 0.8;
    assert_eq!(scene.artwork_print_check(0).unwrap().edge_issues, 0);

    scene.layers[0].scale = 0.95;
    assert_eq!(scene.artwork_print_check(0).unwrap().edge_issues, 4);

    scene.layers[0].scale = 1.1;
    assert_eq!(scene.artwork_print_check(0).unwrap().edge_issues, 0);
}

#[test]
fn inside_measurements_add_two_stock_thicknesses_for_production() {
    let mut scene = Studio::default();
    assert_eq!(scene.production_dimensions(), [100., 60., 160.]);
    scene.measure_inside = true;
    scene.stock_thickness = 0.5;
    assert_eq!(scene.production_dimensions(), [101., 61., 161.]);
}
