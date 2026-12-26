use mockupcraft::{DiecutOptions, Dieline};

#[test]
fn straight_tuck_end_has_expected_sheet_size_and_separate_layers() {
    let d = Dieline::straight_tuck_end(100., 60., 160., 0.35).unwrap();
    let glue = (60.0_f64 * 0.35).clamp(12., 22.);
    let tuck = (60.0_f64 * 0.55 - 0.7).max(12.);
    let dust = (tuck * 0.85).max(10.);
    let flap_depth = tuck.max(dust);
    assert!((d.width - (2. * (100. + 60.) + glue + 24.)).abs() < 0.001);
    assert!((d.height - (160. + flap_depth * 2. + 24.)).abs() < 0.001);
    assert_eq!(d.fold_lines.len(), 12);
    assert_eq!(d.glue_paths.len(), 1);
    assert_eq!(d.bleed_guides.len(), 4);
    assert_eq!(d.safe_guides.len(), 4);
    assert_eq!(d.cut_paths.len(), 1);
    assert_eq!(d.cut_paths[0].first(), d.cut_paths[0].last());
    assert!(!d.dimension_lines.is_empty());
    assert!(d.annotations.iter().any(|a| a.text.contains("Board 0.35 mm")));
    assert!(d.cut_paths.iter().flatten().all(|p| p[0] >= 0. && p[1] >= 0.));
    assert!(d.fold_lines.iter().all(|(a, b)| a[0] >= 0. && a[1] >= 0. && b[0] >= 0. && b[1] >= 0.));
    assert!(d.cut_paths.iter().all(|path| {
        path.windows(2).all(|pair| {
            (pair[0][0] - pair[1][0]).abs() > 0.0001 || (pair[0][1] - pair[1][1]).abs() > 0.0001
        })
    }));
}

#[test]
fn svg_and_dxf_encode_cut_fold_and_glue_separately() {
    let d = Dieline::straight_tuck_end(100., 60., 160., 0.35).unwrap();
    let svg = d.svg();
    assert!(svg.contains("width=\"365.000mm\""));
    assert!(svg.contains("id=\"CUT\""));
    assert!(svg.contains("id=\"CREASE\""));
    assert!(svg.contains("id=\"GLUE\""));
    assert!(svg.contains("id=\"DIMENSIONS\""));
    assert!(svg.contains("Board 0.35 mm"));
    assert!(svg.contains("stroke-dasharray"));
    let dxf = d.dxf();
    assert!(dxf.contains("2\nCUT"));
    assert!(dxf.contains("2\nCREASE"));
    assert!(dxf.contains("2\nGLUE"));
    assert!(dxf.contains("2\nDIMENSIONS"));
    assert!(dxf.contains("0\nTEXT"));
    assert!(dxf.contains("LWPOLYLINE"));
    assert!(dxf.contains("LINE"));
    std::fs::write("target/carton-dieline.svg", svg).unwrap();
    std::fs::write("target/carton-dieline.dxf", dxf).unwrap();
}

#[test]
fn invalid_physical_dimensions_are_rejected() {
    assert!(Dieline::straight_tuck_end(0., 60., 160., 0.35).is_err());
    assert!(Dieline::straight_tuck_end(100., 60., 160., 0.).is_err());
}

#[test]
fn manufacturing_options_change_geometry_and_are_validated() {
    let sharp = Dieline::straight_tuck_end_with_options(
        100.,
        60.,
        160.,
        DiecutOptions {
            corner_radius: 0.,
            ..DiecutOptions::default()
        },
    )
    .unwrap();
    let rounded = Dieline::straight_tuck_end(100., 60., 160., 0.35).unwrap();
    assert!(rounded.cut_paths[0].len() > sharp.cut_paths[0].len());

    let manual_glue = Dieline::straight_tuck_end_with_options(
        100.,
        60.,
        160.,
        DiecutOptions {
            glue_flap_width: 24.,
            ..DiecutOptions::default()
        },
    )
    .unwrap();
    assert!((manual_glue.width - (rounded.width + 3.)).abs() < 0.001);

    for bad in [
        DiecutOptions { flap_clearance: -0.1, ..DiecutOptions::default() },
        DiecutOptions { corner_radius: 5.1, ..DiecutOptions::default() },
        DiecutOptions { glue_flap_width: 7.9, ..DiecutOptions::default() },
    ] {
        assert!(Dieline::straight_tuck_end_with_options(100., 60., 160., bad).is_err());
    }
}

#[test]
fn representative_carton_sizes_produce_valid_closed_contours() {
    for (width, depth, height) in [
        (100., 60., 160.),
        (40., 30., 80.),
        (200., 120., 100.),
        (150., 20., 180.),
    ] {
        let d = Dieline::straight_tuck_end(width, depth, height, 0.35).unwrap();
        assert_eq!(d.cut_paths.len(), 1);
        assert_eq!(d.cut_paths[0].first(), d.cut_paths[0].last());
        assert!(d.cut_paths[0].len() > 30);
    }
}

#[test]
fn pdf_is_tiled_at_actual_size_and_has_valid_xref_offset() {
    let d = Dieline::straight_tuck_end(100., 60., 160., 0.35).unwrap();
    let pdf = d.pdf();
    assert!(pdf.starts_with(b"%PDF-1.4"));
    assert!(pdf.ends_with(b"%%EOF
"));
    let text = String::from_utf8_lossy(&pdf);
    assert!(text.contains("/Count 2"));
    assert!(text.contains("50 mm scale check"));
    assert!(text.contains("/MediaBox [0 0 595.276 841.890]"));
    assert!(text.contains("/OCProperties"));
    assert!(text.contains("/Type /OCG"));
    assert!(text.contains("/Name (CUT)"));
    assert!(text.contains("/OC /CREASE BDC"));
    let marker = text.rfind("startxref").unwrap();
    let offset: usize = text[marker + 9..]
        .trim()
        .lines()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(pdf[offset..].starts_with(b"xref"));
    std::fs::write("target/carton-dieline.pdf", pdf).unwrap();
}
