pub fn solid_cuboid_stl(width: f64, depth: f64, height: f64) -> Result<Vec<u8>, String> {
    if !(1.0..=2000.0).contains(&width)
        || !(1.0..=2000.0).contains(&depth)
        || !(1.0..=2000.0).contains(&height)
    {
        return Err("Solid dimensions must be between 1 and 2000 mm.".into());
    }
    let (w, d, h) = (width as f32, depth as f32, height as f32);
    let mut triangles = Vec::new();
    push_quad(
        &mut triangles,
        [[0., 0., 0.], [w, 0., 0.], [w, h, 0.], [0., h, 0.]],
        [0., 0., -1.],
    );
    push_quad(
        &mut triangles,
        [[0., 0., d], [w, 0., d], [w, h, d], [0., h, d]],
        [0., 0., 1.],
    );
    push_quad(
        &mut triangles,
        [[0., 0., 0.], [0., 0., d], [0., h, d], [0., h, 0.]],
        [-1., 0., 0.],
    );
    push_quad(
        &mut triangles,
        [[w, 0., 0.], [w, 0., d], [w, h, d], [w, h, 0.]],
        [1., 0., 0.],
    );
    push_quad(
        &mut triangles,
        [[0., 0., 0.], [w, 0., 0.], [w, 0., d], [0., 0., d]],
        [0., -1., 0.],
    );
    push_quad(
        &mut triangles,
        [[0., h, 0.], [w, h, 0.], [w, h, d], [0., h, d]],
        [0., 1., 0.],
    );

    let mut out = vec![0u8; 80];
    out.extend_from_slice(&(triangles.len() as u32).to_le_bytes());
    for (normal, vertices) in triangles {
        for value in normal.into_iter().chain(vertices.into_iter().flatten()) {
            out.extend_from_slice(&value.to_le_bytes());
        }
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    Ok(out)
}

fn push_quad(
    triangles: &mut Vec<([f32; 3], [[f32; 3]; 3])>,
    mut corners: [[f32; 3]; 4],
    direction: [f32; 3],
) {
    let normal = cross(
        subtract(corners[1], corners[0]),
        subtract(corners[2], corners[0]),
    );
    if dot(normal, direction) < 0. {
        corners.swap(1, 3);
    }
    let normal = normalize(cross(
        subtract(corners[1], corners[0]),
        subtract(corners[2], corners[0]),
    ));
    triangles.push((normal, [corners[0], corners[1], corners[2]]));
    triangles.push((normal, [corners[0], corners[2], corners[3]]));
}

fn subtract(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let length = dot(v, v).sqrt();
    [v[0] / length, v[1] / length, v[2] / length]
}
