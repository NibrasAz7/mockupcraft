use mockupcraft::solid_cuboid_stl;

#[test]
fn cuboid_stl_is_binary_and_contains_twelve_triangles() {
    let stl = solid_cuboid_stl(100., 60., 160.).unwrap();
    assert_eq!(stl.len(), 84 + 12 * 50);
    assert_eq!(u32::from_le_bytes(stl[80..84].try_into().unwrap()), 12);
    let first_normal_z = f32::from_le_bytes(stl[92..96].try_into().unwrap());
    assert!(first_normal_z.abs() > 0.99);
    let mut volume = 0f64;
    for triangle in 0..12 {
        let start = 84 + triangle * 50 + 12;
        let mut vertices = [[0f32; 3]; 3];
        for (index, vertex) in vertices.iter_mut().enumerate() {
            for (axis, component) in vertex.iter_mut().enumerate() {
                let at = start + index * 12 + axis * 4;
                *component = f32::from_le_bytes(stl[at..at + 4].try_into().unwrap());
            }
        }
        let cross = [
            vertices[1][1] as f64 * vertices[2][2] as f64 - vertices[1][2] as f64 * vertices[2][1] as f64,
            vertices[1][2] as f64 * vertices[2][0] as f64 - vertices[1][0] as f64 * vertices[2][2] as f64,
            vertices[1][0] as f64 * vertices[2][1] as f64 - vertices[1][1] as f64 * vertices[2][0] as f64,
        ];
        volume += (0..3).map(|axis| vertices[0][axis] as f64 * cross[axis]).sum::<f64>() / 6.;
    }
    assert!((volume - 100. * 60. * 160.).abs() < 0.1);
    std::fs::write("target/carton-solid.stl", stl).unwrap();
}

#[test]
fn invalid_solid_dimensions_are_rejected() {
    assert!(solid_cuboid_stl(0., 60., 160.).is_err());
}
