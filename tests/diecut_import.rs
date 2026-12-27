use mockupcraft::{DiecutReference, Dieline, ReferenceKind};

#[test]
fn svg_reference_imports_layered_geometry_in_millimetres() {
    let svg = br##"<?xml version="1.0"?>
<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="50mm" viewBox="0 0 100 50">
<g id="CUT" stroke="#ff0000"><path d="M 10 10 L 90 10 L 90 40 L 10 40 Z"/></g>
<g id="CREASE" stroke="#008f5a"><line x1="50" y1="10" x2="50" y2="40"/></g>
</svg>"##;
    let reference = DiecutReference::from_bytes("simple.svg", "svg", svg).unwrap();
    assert_eq!(reference.width, 100.);
    assert_eq!(reference.height, 50.);
    assert_eq!(reference.paths.len(), 2);
    assert_eq!(reference.paths[0].kind, ReferenceKind::Cut);
    assert_eq!(reference.paths[1].kind, ReferenceKind::Crease);
    assert!(reference.paths[0].closed);
    assert_eq!(reference.paths[0].points[0], [10., 10.]);
    assert_eq!(reference.paths[0].color, Some([255, 0, 0]));
    assert_eq!(reference.paths[1].color, Some([0, 143, 90]));
}

#[test]
fn exported_svg_can_be_reimported_as_a_reference() {
    let dieline = Dieline::straight_tuck_end(100., 60., 160., 0.35).unwrap();
    let reference =
        DiecutReference::from_bytes("carton.svg", "svg", dieline.svg().as_bytes()).unwrap();
    assert!(reference.width > 300.);
    assert!(reference.height > 200.);
    assert!(
        reference
            .paths
            .iter()
            .any(|path| path.kind == ReferenceKind::Cut)
    );
    assert!(
        reference
            .paths
            .iter()
            .any(|path| path.kind == ReferenceKind::Crease)
    );
    assert!(
        reference
            .paths
            .iter()
            .any(|path| path.kind == ReferenceKind::Safe)
    );
}

#[test]
fn exported_pdf_can_be_reimported_as_a_reference() {
    let dieline = Dieline::straight_tuck_end(100., 60., 160., 0.35).unwrap();
    let pdf = dieline.pdf();
    let reference = DiecutReference::from_bytes("carton.pdf", "pdf", &pdf).unwrap();
    assert!(reference.width > 200.);
    assert!(reference.height > 250.);
    assert!(
        reference
            .paths
            .iter()
            .any(|path| path.kind == ReferenceKind::Cut)
    );
    assert!(
        reference
            .paths
            .iter()
            .any(|path| path.kind == ReferenceKind::Crease)
    );
    assert!(
        reference
            .paths
            .iter()
            .any(|path| path.kind == ReferenceKind::Glue)
    );
    assert!(reference.paths.iter().any(|path| path.color.is_some()));
}

#[test]
fn malformed_and_empty_references_are_rejected() {
    assert!(DiecutReference::from_bytes("bad.pdf", "pdf", b"not a pdf").is_err());
    assert!(
        DiecutReference::from_bytes("empty.svg", "svg", br#"<svg width="10mm" height="10mm"/>"#)
            .is_err()
    );
    assert!(DiecutReference::from_bytes("bad.txt", "txt", b"M 0 0").is_err());
}

#[test]
fn svg_circles_and_ellipses_import_as_closed_reference_paths() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="20mm" height="20mm"><circle cx="10" cy="10" r="4" stroke="#00f"/><ellipse cx="10" cy="10" rx="5" ry="2"/></svg>"##;
    let reference = DiecutReference::from_bytes("round.svg", "svg", svg).unwrap();
    assert_eq!(reference.paths.len(), 2);
    assert!(
        reference
            .paths
            .iter()
            .all(|path| path.closed && path.points.len() == 24)
    );
    assert_eq!(reference.paths[0].color, Some([0, 0, 255]));
}

#[test]
fn exported_dxf_can_be_reimported_as_a_reference() {
    let dieline = Dieline::straight_tuck_end(100., 60., 160., 0.35).unwrap();
    let reference =
        DiecutReference::from_bytes("carton.dxf", "dxf", dieline.dxf().as_bytes()).unwrap();
    assert!(reference.width > 300.);
    assert!(reference.height > 200.);
    assert!(
        reference
            .paths
            .iter()
            .any(|path| path.kind == ReferenceKind::Cut)
    );
    assert!(
        reference
            .paths
            .iter()
            .any(|path| path.kind == ReferenceKind::Crease)
    );
    assert!(reference.paths.iter().any(|path| path.closed));
}

#[test]
fn dxf_coordinates_are_normalized_to_the_preview_space() {
    let dxf = "0
SECTION
2
ENTITIES
0
LINE
8
CUT
10
50
20
100
11
150
21
100
0
LINE
8
CUT
10
50
20
200
11
150
21
200
0
ENDSEC
0
EOF
";
    let reference = DiecutReference::from_bytes("offset.dxf", "dxf", dxf.as_bytes()).unwrap();
    assert_eq!(reference.width, 100.);
    assert_eq!(reference.height, 100.);
    assert_eq!(reference.paths[0].points[0], [0., 100.]);
    assert_eq!(reference.paths[1].points[0], [0., 0.]);
}
