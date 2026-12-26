use mockupcraft::{FoldSurface, Studio, straight_tuck_panels};

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn assert_vec_close(actual: [f32; 3], expected: [f32; 3]) {
    for axis in 0..3 {
        assert!(
            (actual[axis] - expected[axis]).abs() < 0.01,
            "axis {axis}: {actual:?} != {expected:?}"
        );
    }
}

#[test]
fn straight_tuck_tube_normals_and_closure_are_physically_consistent() {
    let panels = straight_tuck_panels(100., 60., 160., 0.35, 1.);
    let frame = |id| {
        panels
            .iter()
            .find(|panel| panel.surface == FoldSurface::Face(id))
            .unwrap()
            .frame
    };
    let normal = |id| {
        let frame = frame(id);
        cross(frame.u, frame.v)
    };
    assert_vec_close(normal(0), [0., 0., 1.]);
    assert_vec_close(normal(1), [1., 0., 0.]);
    assert_vec_close(normal(2), [0., 0., -1.]);
    assert_vec_close(normal(3), [-1., 0., 0.]);

    assert_vec_close(frame(0).origin, [-50., -80., 30.]);
    assert_vec_close(frame(1).origin, [50., -80., 30.]);
    assert_vec_close(frame(2).origin, [50., -80., -30.]);
    assert_vec_close(frame(3).origin, [-50., -80., -30.]);

    let glue = panels
        .iter()
        .find(|panel| panel.surface == FoldSurface::Glue)
        .unwrap();
    assert!((glue.frame.origin[0] + 50.).abs() < 0.01);
    assert!(glue.frame.origin[2] < 30., "glue flap is inside the front panel");
}


#[test]
fn fold_preview_uses_material_colour_for_blank_paper() {
    let white = mockupcraft::Studio {
        fold: 0.35,
        background: Some([20, 20, 20]),
        ..Default::default()
    };
    let mut black = white.clone();
    black.apply_material(mockupcraft::MaterialPreset::PremiumBlack);
    let bright_pixels = |scene: &mockupcraft::Studio| {
        scene
            .render(256)
            .pixels()
            .filter(|pixel| pixel[0] > 200 && pixel[1] > 200 && pixel[2] > 200)
            .count()
    };
    assert!(bright_pixels(&black) < bright_pixels(&white) / 3);
}

#[test]
fn fold_positions_change_gradually_and_render_nonblank_intermediate_states() {
    let flat = straight_tuck_panels(100., 60., 160., 0.35, 0.);
    let half = straight_tuck_panels(100., 60., 160., 0.35, 0.5);
    let closed = straight_tuck_panels(100., 60., 160., 0.35, 1.);
    let right = |panels: &[mockupcraft::FoldPanel]| {
        panels
            .iter()
            .find(|panel| panel.surface == FoldSurface::Face(1))
            .unwrap()
            .frame
            .u
    };
    assert_vec_close(right(&flat), [1., 0., 0.]);
    assert!(right(&half)[0] > 0.65 && right(&half)[2] < -0.65);
    assert_vec_close(right(&closed), [0., 0., -1.]);

    let scene = Studio {
        fold: 0.5,
        background: Some([255, 255, 255]),
        ..Default::default()
    };
    let image = scene.render(256);
    let nonwhite = image
        .pixels()
        .filter(|pixel| pixel.0[..3] != [255, 255, 255])
        .count();
    assert!(nonwhite > 1000, "intermediate folding preview is blank");
    let open = Studio {
        fold: 0.18,
        background: Some([239, 236, 228]),
        ..Default::default()
    };
    std::fs::write(
        "target/fold-open.png",
        open.png(768).unwrap(),
    )
    .unwrap();
    std::fs::write("target/fold-half.png", scene.png(768).unwrap()).unwrap();
    let mut sample = Studio::sample();
    sample.fold = 0.55;
    sample.background = Some([239, 236, 228]);
    std::fs::write("target/fold-sample.png", sample.png(768).unwrap()).unwrap();
    sample.fold = 0.92;
    std::fs::write("target/fold-nearly-closed.png", sample.png(768).unwrap()).unwrap();
}
