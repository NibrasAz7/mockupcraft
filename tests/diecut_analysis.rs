use image::{Rgba, RgbaImage};
use mockupcraft::{
    DiecutReference, ReferencePath, analyze_artwork_sheet, analyze_reverse_tuck,
    bake_reverse_tuck_artwork,
};

fn reference() -> DiecutReference {
    let mut paths = Vec::new();
    for x in [30., 172., 312., 454.] {
        paths.push(ReferencePath {
            points: vec![[x, 192.5], [x, 329.5]],
            closed: false,
            kind: Default::default(),
            color: None,
        });
    }
    paths.push(ReferencePath {
        points: vec![
            [10., 196.5],
            [30., 192.5],
            [30., 52.],
            [166., 52.],
            [172., 192.5],
            [593.5, 192.5],
            [593.5, 329.5],
            [454., 329.5],
            [454., 469.5],
            [312., 469.5],
            [312., 329.5],
            [30., 329.5],
            [30., 192.5],
            [10., 196.5],
        ],
        closed: true,
        kind: Default::default(),
        color: None,
    });
    DiecutReference {
        name: "reverse.svg".into(),
        width: 603.5,
        height: 500.,
        paths,
        visible: true,
        scale: 1.,
        offset: [0., 0.],
    }
}

fn fill(image: &mut RgbaImage, x0: u32, y0: u32, x1: u32, y1: u32, color: [u8; 4]) {
    for y in y0..y1 {
        for x in x0..x1 {
            image.put_pixel(x, y, Rgba(color));
        }
    }
}

fn sheet() -> RgbaImage {
    let mut image = RgbaImage::from_pixel(1200, 1000, Rgba([255, 255, 255, 255]));
    // Glue + four body panels: 20 + 250 + 210 + 250 + 210 = 940 px.
    fill(&mut image, 50, 300, 990, 700, [15, 15, 15, 255]);
    // Upper and lower main tuck rectangles. Their centre separation encodes
    // one broad plus one narrow panel: 250 + 210 = 460 px.
    fill(&mut image, 90, 100, 340, 300, [20, 20, 20, 255]);
    fill(&mut image, 550, 700, 800, 900, [20, 20, 20, 255]);
    image
}

#[test]
fn detects_reverse_tuck_vector_structure() {
    let analysis = analyze_reverse_tuck(&reference()).unwrap();
    assert_eq!(analysis.front_panel, 2);
    assert!(analysis.glue_left);
    assert!((analysis.glue_width - 20.).abs() < 0.2);
    assert!((analysis.panel_widths[0] - 142.).abs() < 0.2);
    assert!((analysis.panel_widths[1] - 140.).abs() < 0.2);
    assert!((analysis.body_height - 137.).abs() < 0.2);
}

#[test]
fn detects_flattened_reverse_tuck_artwork_grid() {
    let analysis = analyze_artwork_sheet(&sheet()).unwrap();
    assert!((analysis.body_x - 50.).abs() < 0.1);
    assert!((analysis.body_y - 300.).abs() < 0.1);
    assert!((analysis.body_width - 940.).abs() < 1.);
    assert!((analysis.body_height - 400.).abs() < 1.);
    assert!((analysis.glue_width - 20.).abs() < 1.);
    assert!((analysis.panel_widths[0] - 250.).abs() < 1.);
    assert!((analysis.panel_widths[1] - 210.).abs() < 1.);
}

#[test]
fn bakes_flattened_artwork_into_physical_faces() {
    let bake = bake_reverse_tuck_artwork(&reference(), &sheet()).unwrap();
    assert!((bake.dimensions[0] - 142.).abs() < 0.2);
    assert!((bake.dimensions[1] - 140.).abs() < 0.3);
    assert!((bake.dimensions[2] - 137.).abs() < 0.2);
    assert_eq!(bake.faces.len(), 6);
    let front = bake.faces.iter().find(|(face, _)| *face == 0).unwrap();
    assert_eq!(front.1.width(), 852);
    assert_eq!(front.1.height(), 822);
    assert!(bake.faces.iter().any(|(face, _)| *face == 2));
    assert!(bake.faces.iter().any(|(face, _)| *face == 4));
    assert!(bake.faces.iter().any(|(face, _)| *face == 5));
}

fn colored_sheet_right_glue() -> RgbaImage {
    let mut image = RgbaImage::from_pixel(1200, 1000, Rgba([255, 255, 255, 255]));
    fill(&mut image, 50, 300, 990, 700, [15, 15, 15, 255]);
    fill(&mut image, 50, 100, 300, 300, [20, 20, 20, 255]);
    fill(&mut image, 510, 700, 760, 900, [20, 20, 20, 255]);
    // Glue-right body panels from left to right: back, right, front, left.
    fill(&mut image, 50, 300, 300, 700, [180, 20, 20, 255]);
    fill(&mut image, 300, 300, 510, 700, [20, 180, 20, 255]);
    fill(&mut image, 510, 300, 760, 700, [20, 20, 180, 255]);
    fill(&mut image, 760, 300, 970, 700, [180, 180, 20, 255]);
    image
}

fn glue_right_reference() -> DiecutReference {
    let mut paths = Vec::new();
    for x in [172., 312., 454., 593.5] {
        paths.push(ReferencePath {
            points: vec![[x, 192.5], [x, 329.5]],
            closed: false,
            kind: Default::default(),
            color: None,
        });
    }
    paths.push(ReferencePath {
        points: vec![
            [30., 192.5],
            [30., 52.],
            [166., 52.],
            [172., 192.5],
            [593.5, 192.5],
            [613.5, 196.5],
            [613.5, 325.5],
            [593.5, 329.5],
            [454., 329.5],
            [454., 469.5],
            [312., 469.5],
            [312., 329.5],
            [30., 329.5],
            [30., 192.5],
        ],
        closed: true,
        kind: Default::default(),
        color: None,
    });
    DiecutReference {
        name: "reverse-right.svg".into(),
        width: 623.5,
        height: 500.,
        paths,
        visible: true,
        scale: 1.,
        offset: [0., 0.],
    }
}

#[test]
fn glue_right_reverse_tuck_starts_panels_at_the_left_body_edge() {
    let analysis = analyze_reverse_tuck(&glue_right_reference()).unwrap();
    assert!(!analysis.glue_left);
    let bake =
        bake_reverse_tuck_artwork(&glue_right_reference(), &colored_sheet_right_glue()).unwrap();
    let front = bake.faces.iter().find(|(face, _)| *face == 0).unwrap();
    let near_right = front
        .1
        .get_pixel(front.1.width() - 5, front.1.height() / 2)
        .0;
    assert!(
        near_right[2] > 120,
        "front right edge should remain blue, got {near_right:?}"
    );
    assert!(
        near_right[1] < 100,
        "glue-right crop shifted into the left panel: {near_right:?}"
    );
}

#[test]
fn sparse_artwork_is_rejected_instead_of_guessing() {
    let mut image = RgbaImage::from_pixel(1200, 1000, Rgba([255, 255, 255, 255]));
    fill(&mut image, 500, 450, 700, 550, [0, 0, 0, 255]);
    assert!(analyze_artwork_sheet(&image).is_err());
}

#[test]
fn library_reverse_tuck_reference_is_analyzable() {
    let reference = mockupcraft::reverse_tuck_reference(100., 60., 120.).unwrap();
    let analysis = analyze_reverse_tuck(&reference).unwrap();
    assert_eq!(analysis.front_panel, 2);
    assert!((analysis.panel_widths[0] - 100.).abs() < 0.1);
    assert!((analysis.panel_widths[1] - 60.).abs() < 0.1);
    assert!((analysis.body_height - 120.).abs() < 0.1);
}
