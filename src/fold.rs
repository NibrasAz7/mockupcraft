use eframe::egui::{Vec2, vec2};
use image::{Rgba, RgbaImage};

use crate::Studio;

pub type Vec3 = [f32; 3];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FoldSurface {
    Face(usize),
    Paper,
    Glue,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub origin: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FoldPanel {
    pub surface: FoldSurface,
    pub frame: Frame,
    pub polygon: Vec<[f32; 2]>,
}

pub fn straight_tuck_panels(
    width: f64,
    depth: f64,
    height: f64,
    stock_thickness: f64,
    amount: f32,
) -> Vec<FoldPanel> {
    panels_for(&Studio {
        dimensions: [width, depth, height],
        stock_thickness,
        fold: amount,
        ..Default::default()
    })
}

pub fn panels_for(studio: &Studio) -> Vec<FoldPanel> {
    let [width, depth, height] = studio.dimensions;
    let amount = studio.fold;
    let stock_thickness = studio.stock_thickness;
    let (w, d, h) = (width as f32, depth as f32, height as f32);
    let glue = if studio.glue_flap_width == 0. {
        (d * 0.35).clamp(12., 22.)
    } else {
        studio.glue_flap_width as f32
    };
    let tuck = (d * 0.55 - 2. * stock_thickness as f32).max(12.);
    let dust = (tuck * 0.85).max(10.);
    let tube_angle = amount * 90f32.to_radians();
    let top_angle = -tube_angle;
    let bottom_angle = tube_angle;

    let front = Frame {
        origin: [-w * 0.5, -h * 0.5, d * 0.5],
        u: [1., 0., 0.],
        v: [0., 1., 0.],
        width: w,
        height: h,
    };
    let right = right_child(front, d, h, tube_angle);
    let back = right_child(right, w, h, tube_angle);
    let left = right_child(back, d, h, tube_angle);
    let mut glue_frame = right_child(left, glue, h, tube_angle);
    let glue_normal = normalize(cross(glue_frame.u, glue_frame.v));
    glue_frame.origin = add(
        glue_frame.origin,
        scale(glue_normal, -(stock_thickness as f32 * 1.2).max(0.2)),
    );
    let tube = [
        (front, FoldSurface::Face(0)),
        (right, FoldSurface::Face(1)),
        (back, FoldSurface::Face(2)),
        (left, FoldSurface::Face(3)),
    ];

    let mut panels = Vec::new();
    for (index, (frame, surface)) in tube.into_iter().enumerate() {
        panels.push(FoldPanel {
            surface,
            frame,
            polygon: rectangle(frame.width, frame.height),
        });
        let flap_depth = if index % 2 == 0 { tuck } else { dust };
        let inset = if index % 2 == 0 {
            (frame.width * 0.12).min(flap_depth * 0.6)
        } else {
            (frame.width * 0.22).min(flap_depth * 0.6)
        };
        if studio.construction.has_face(4) {
            panels.push(FoldPanel {
                surface: FoldSurface::Paper,
                frame: top_child(frame, flap_depth, top_angle),
                polygon: trapezoid(frame.width, flap_depth, inset, true),
            });
        }
        if !studio.construction.has_face(5) {
            continue;
        }
        let bottom = bottom_child(frame, flap_depth, bottom_angle);
        panels.push(FoldPanel {
            surface: FoldSurface::Paper,
            frame: bottom,
            polygon: trapezoid(frame.width, flap_depth, inset, false),
        });
    }
    panels.push(FoldPanel {
        surface: FoldSurface::Glue,
        frame: glue_frame,
        polygon: rectangle(glue, h),
    });
    panels
}

pub fn render_fold_preview(studio: &Studio, size: u32) -> RgbaImage {
    let panels = panels_for(studio);
    let camera = camera(studio.yaw, studio.pitch);
    let mut projected = Vec::new();
    let mut min = Vec2::splat(f32::INFINITY);
    let mut max = Vec2::splat(f32::NEG_INFINITY);
    for panel in &panels {
        let mut points = Vec::new();
        let mut depth = 0.;
        for point in &panel.polygon {
            let world = local_point(panel.frame, point[0], point[1]);
            let (screen, z) = project(world, camera);
            min = min.min(screen);
            max = max.max(screen);
            depth += z;
            points.push((screen, z));
        }
        projected.push((panel, points, depth / panel.polygon.len() as f32));
    }
    if !min.is_finite() || !max.is_finite() {
        return RgbaImage::new(size, size);
    }
    let span = (max.x - min.x).max(max.y - min.y).max(1.);
    let scale = 0.82 * studio.zoom / span;
    let center = (min + max) * 0.5;
    projected.sort_by(|a, b| a.2.total_cmp(&b.2));

    let background = studio
        .background
        .map_or(Rgba([0; 4]), |[r, g, b]| Rgba([r, g, b, 255]));
    let substrate = studio.material.spec().surface;
    let inside = substrate.map(|c| (c as f32 * 0.88).round() as u8);
    let mut out = RgbaImage::from_pixel(size, size, background);
    let n = size as f32;
    for (panel, points, _) in projected {
        let points = points
            .into_iter()
            .map(|(p, _)| (p - center) * scale + Vec2::splat(0.5))
            .collect::<Vec<_>>();
        let raw00 = project(local_point(panel.frame, 0., 0.), camera).0;
        let rawu = project(local_point(panel.frame, 1., 0.), camera).0;
        let rawv = project(local_point(panel.frame, 0., 1.), camera).0;
        let p00 = (raw00 - center) * scale + Vec2::splat(0.5);
        let su = (rawu - raw00) * scale;
        let sv = (rawv - raw00) * scale;
        let bounds_min = points.iter().fold(Vec2::splat(1.), |a, p| a.min(*p)) * n;
        let bounds_max = points.iter().fold(Vec2::ZERO, |a, p| a.max(*p)) * n;
        let normal = normalize(cross(panel.frame.u, panel.frame.v));
        let visibility = dot(normal, camera.direction);
        let brightness = 0.68 + 0.32 * visibility.abs();
        for y in bounds_min.y as u32..size.min(bounds_max.y.ceil() as u32) {
            for x in bounds_min.x as u32..size.min(bounds_max.x.ceil() as u32) {
                let screen = vec2(x as f32 + 0.5, y as f32 + 0.5) / n;
                let delta = screen - p00;
                let det = cross2(su, sv);
                if det.abs() < 0.0000001 {
                    continue;
                }
                let lx = cross2(delta, sv) / det;
                let ly = cross2(su, delta) / det;
                if !inside_polygon([lx, ly], &panel.polygon) {
                    continue;
                }
                let mut ink = if visibility > 0. {
                    match panel.surface {
                        FoldSurface::Face(id) => studio.paper(
                            id,
                            (lx / panel.frame.width).clamp(0., 1.),
                            (ly / panel.frame.height).clamp(0., 1.),
                        ),
                        FoldSurface::Paper => substrate,
                        FoldSurface::Glue => [174, 205, 240],
                    }
                } else {
                    inside
                };
                if panel.surface == FoldSurface::Glue && visibility <= 0. {
                    ink = [190, 205, 220];
                }
                let shaded = ink.map(|c| (c as f32 * brightness).round() as u8);
                out[(x, y)] = Rgba([shaded[0], shaded[1], shaded[2], 255]);
            }
        }
    }
    out
}

fn rectangle(width: f32, height: f32) -> Vec<[f32; 2]> {
    vec![[0., 0.], [width, 0.], [width, height], [0., height]]
}

fn trapezoid(width: f32, height: f32, inset: f32, top: bool) -> Vec<[f32; 2]> {
    if top {
        vec![
            [0., 0.],
            [width, 0.],
            [width - inset, height],
            [inset, height],
        ]
    } else {
        vec![
            [inset, 0.],
            [width - inset, 0.],
            [width, height],
            [0., height],
        ]
    }
}

fn right_child(parent: Frame, width: f32, height: f32, angle: f32) -> Frame {
    let axis = parent.v;
    Frame {
        origin: add(parent.origin, scale(parent.u, parent.width)),
        u: rotate(parent.u, axis, angle),
        v: rotate(parent.v, axis, angle),
        width,
        height,
    }
}

fn top_child(parent: Frame, height: f32, angle: f32) -> Frame {
    let axis = parent.u;
    Frame {
        origin: add(parent.origin, scale(parent.v, parent.height)),
        u: rotate(parent.u, axis, angle),
        v: rotate(parent.v, axis, angle),
        width: parent.width,
        height,
    }
}

fn bottom_child(parent: Frame, height: f32, angle: f32) -> Frame {
    let axis = parent.u;
    let hinge = parent.origin;
    let outward = scale(parent.v, -height);
    Frame {
        origin: add(hinge, rotate(outward, axis, angle)),
        u: rotate(parent.u, axis, angle),
        v: rotate(parent.v, axis, angle),
        width: parent.width,
        height,
    }
}

fn local_point(frame: Frame, x: f32, y: f32) -> Vec3 {
    add(frame.origin, add(scale(frame.u, x), scale(frame.v, y)))
}

#[derive(Clone, Copy)]
struct Camera {
    yaw: f32,
    pitch: f32,
    direction: Vec3,
}

fn camera(yaw: f32, pitch: f32) -> Camera {
    let (sy, cy) = yaw.to_radians().sin_cos();
    let (sp, cp) = pitch.to_radians().sin_cos();
    Camera {
        yaw,
        pitch,
        direction: normalize([cp * sy, -sp, cp * cy]),
    }
}

fn project(p: Vec3, camera: Camera) -> (Vec2, f32) {
    let (sy, cy) = camera.yaw.to_radians().sin_cos();
    let (sp, cp) = camera.pitch.to_radians().sin_cos();
    let screen = vec2(
        p[0] * cy - p[2] * sy,
        p[0] * sp * sy + p[1] * cp + p[2] * sp * cy,
    );
    let depth = dot(p, camera.direction);
    (screen, depth)
}

fn inside_polygon(point: [f32; 2], polygon: &[[f32; 2]]) -> bool {
    let mut inside = false;
    let mut previous = polygon.len() - 1;
    for current in 0..polygon.len() {
        let a = polygon[current];
        let b = polygon[previous];
        if (a[1] > point[1]) != (b[1] > point[1])
            && point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0]
        {
            inside = !inside;
        }
        previous = current;
    }
    inside
}

fn rotate(v: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let axis = normalize(axis);
    let (sin, cos) = angle.sin_cos();
    add(
        add(scale(v, cos), scale(cross(axis, v), sin)),
        scale(axis, dot(axis, v) * (1. - cos)),
    )
}

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: Vec3, value: f32) -> Vec3 {
    [a[0] * value, a[1] * value, a[2] * value]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normalize(v: Vec3) -> Vec3 {
    let length = dot(v, v).sqrt().max(0.000001);
    scale(v, 1. / length)
}

fn cross2(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}
