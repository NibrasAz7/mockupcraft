use eframe::egui::{Vec2, vec2};
use image::{ImageFormat, Rgba, RgbaImage, imageops};
use std::{io::Cursor, sync::Arc};

mod diecut_analysis;
mod diecut_import;
mod diecut_library;
mod dieline;
mod fold;
mod handoff;
pub mod i18n;
mod lettering;
mod material;
mod preflight;
mod production;
mod project;
mod proof;
mod report;
mod solid;
mod template;
mod update;
pub use diecut_analysis::{ArtworkSheetStructure, FlapRegion, ReverseTuckBake, ReverseTuckStructure, analyze_artwork_sheet, analyze_reverse_tuck, bake_reverse_tuck_artwork};
pub use diecut_import::{DiecutReference, MAX_REFERENCE_FILE_BYTES, ReferenceKind, ReferencePath};
pub use diecut_library::{DIECUT_LIBRARY, DiecutLibraryEntry, reverse_tuck_reference};
pub use dieline::{DiecutOptions, Dieline};
pub use fold::{FoldPanel, FoldSurface, panels_for, straight_tuck_panels};
pub use handoff::{Audience, JobDetails, JobSnapshot};
pub use material::{MaterialPreset, MaterialSpec};
pub use preflight::{Finding, ReviewPlan, preflight};
pub use production::Construction;
pub use project::Project;
pub use solid::solid_cuboid_stl;
pub use template::{
    Badge, CARTON_PRESETS, TEMPLATES, TemplateLayers, apply_template, preview_image,
};
pub use update::{
    RELEASES_URL, ReleaseAsset, ReleaseInfo, check_latest_release, checksum_for,
    download_windows_installer, newer_release, sha256_hex, windows_setup_asset,
};

pub const FACES: [&str; 6] = ["Front", "Right", "Back", "Left", "Lid", "Base"];

#[derive(Clone, PartialEq)]
pub struct Layer {
    pub template: Option<TemplateLayers>,
    pub image: Option<Arc<RgbaImage>>,
    pub scale: f32,
    pub offset: [f32; 2],
    pub angle: f32,
}
impl Default for Layer {
    fn default() -> Self {
        Self {
            template: None,
            image: None,
            scale: 1.,
            offset: [0.; 2],
            angle: 0.,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArtworkTransform {
    /// Artwork centre in millimetres on the visible face.
    pub center: [f32; 2],
    /// Top-left, top-right, bottom-right and bottom-left in the artwork's own orientation.
    pub polygon: [[f32; 2]; 4],
    pub face_size: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArtworkPrintCheck {
    /// Left, right, top, bottom. Positive means inside the trim.
    pub insets: [f32; 4],
    pub flagged: [bool; 4],
    pub dpi: f32,
    pub edge_issues: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArtworkCoverage {
    #[default]
    Separate,
    FrontRight,
    SideBand,
    FullNet,
}

impl ArtworkCoverage {
    pub const ALL: [Self; 4] = [Self::Separate, Self::FrontRight, Self::SideBand, Self::FullNet];

    pub fn key(self) -> &'static str {
        match self {
            Self::Separate => "separate",
            Self::FrontRight => "front-right",
            Self::SideBand => "side-band",
            Self::FullNet => "full-net",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "separate" => Some(Self::Separate),
            "front-right" => Some(Self::FrontRight),
            "side-band" => Some(Self::SideBand),
            "full-net" => Some(Self::FullNet),
            _ => None,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Studio {
    pub construction: Construction,
    pub crease_allowance: f64,
    pub dimensions: [f64; 3],
    pub layers: [Layer; 6],
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub saved_view: Option<[f32; 3]>,
    pub light: f32,
    pub softness: f32,
    pub satin: bool,
    pub background: Option<[u8; 3]>,
    pub shadow: bool,
    pub coverage: ArtworkCoverage,
    pub stock_thickness: f64,
    pub bleed: f64,
    pub safe_margin: f64,
    pub flap_clearance: f64,
    pub corner_radius: f64,
    pub glue_flap_width: f64,
    pub measure_inside: bool,
    pub fold: f32,
    pub material: MaterialPreset,
    pub diecut: Option<DiecutReference>,
}

impl Default for Studio {
    fn default() -> Self {
        Self {
            construction: Construction::default(),
            crease_allowance: 0.,
            dimensions: [100., 60., 160.],
            layers: Default::default(),
            yaw: 32.,
            pitch: 18.,
            zoom: 1.,
            saved_view: None,
            light: -35.,
            softness: 0.5,
            satin: false,
            background: Some([239, 236, 228]),
            shadow: true,
            coverage: ArtworkCoverage::default(),
            stock_thickness: 0.35,
            bleed: 3.,
            safe_margin: 5.,
            flap_clearance: 0.75,
            corner_radius: 0.8,
            glue_flap_width: 0.,
            measure_inside: false,
            fold: 1.,
            material: MaterialPreset::default(),
            diecut: None,
        }
    }
}

// Orthographic projection keeps every face affine. Picking and rendering
// share the inverse transform, including when viewing the back or base.
#[derive(Clone, Copy)]
pub struct Face {
    pub id: usize,
    pub origin: Vec2,
    pub across: Vec2,
    pub down: Vec2,
    brightness: f32,
}
fn cross(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

impl Face {
    pub fn corners(&self) -> [Vec2; 4] {
        [
            self.origin,
            self.origin + self.across,
            self.origin + self.across + self.down,
            self.origin + self.down,
        ]
    }
    pub fn uv(&self, p: Vec2) -> Option<Vec2> {
        let d = p - self.origin;
        let det = cross(self.across, self.down);
        let u = cross(d, self.down) / det;
        let v = cross(self.across, d) / det;
        ((-0.000001..=1.000001).contains(&u) && (-0.000001..=1.000001).contains(&v))
            .then_some(vec2(u, v))
    }
}

impl Studio {
    pub fn align(&mut self, face: usize, axis: usize, edge: f32) {
        let id = self.layer_id(face);
        let layer = &self.layers[id];
        let Some(img) = &layer.image else { return };
        let size = self.print_area(id);
        let (rotated, fit) = Self::fit(layer, img, size);
        self.layers[id].offset[axis] = (size[axis] - rotated[axis] * fit) * edge * 0.5;
    }
    pub fn reveal(&mut self, face: usize) {
        if self.fold < 0.999 || self.faces().iter().any(|f| f.id == face) {
            return;
        }
        (self.yaw, self.pitch) = [
            (0., 0.),
            (90., 0.),
            (180., 0.),
            (-90., 0.),
            (0., 90.),
            (0., -90.),
        ][face];
    }
    pub fn net_offset(&self, face: usize) -> Vec2 {
        let [w, d, h] = self.dimensions.map(|n| n as f32);
        let body_y = if self.construction.has_face(4) { d } else { 0. };
        match face {
            3 => vec2(0., body_y),
            0 => vec2(d, body_y),
            1 => vec2(d + w, body_y),
            2 => vec2(d + w + d, body_y),
            4 => vec2(d, 0.),
            _ => vec2(d, body_y + h),
        }
    }

    pub fn net_size(&self) -> Vec2 {
        let [w, d, h] = self.dimensions.map(|n| n as f32);
        let top = if self.construction.has_face(4) { d } else { 0. };
        let bottom = if self.construction.has_face(5) { d } else { 0. };
        vec2(2. * (w + d), top + h + bottom)
    }

    fn print_area(&self, id: usize) -> Vec2 {
        let [w, d, h] = self.dimensions.map(|n| n as f32);
        if id == 0 {
            match self.coverage {
                ArtworkCoverage::FrontRight => return vec2(w + d, h),
                ArtworkCoverage::SideBand => return vec2(2. * (w + d), h),
                ArtworkCoverage::FullNet => return self.net_size(),
                ArtworkCoverage::Separate => {}
            }
        }
        self.face_size(id)
    }

    fn artwork_origin(&self, face: usize) -> Vec2 {
        let [w, d, _] = self.dimensions.map(|n| n as f32);
        match self.coverage {
            ArtworkCoverage::FrontRight if face == 1 => vec2(w, 0.),
            ArtworkCoverage::SideBand if face <= 3 => match face {
                3 => vec2(0., 0.),
                0 => vec2(d, 0.),
                1 => vec2(d + w, 0.),
                _ => vec2(d + w + d, 0.),
            },
            ArtworkCoverage::FullNet => self.net_offset(face),
            _ => Vec2::ZERO,
        }
    }

    fn continuous_edges(&self, face: usize) -> [bool; 4] {
        match self.coverage {
            ArtworkCoverage::FrontRight if face == 0 => [false, true, false, false],
            ArtworkCoverage::FrontRight if face == 1 => [true, false, false, false],
            ArtworkCoverage::SideBand if face <= 3 => match face {
                3 => [false, true, false, false],
                0 | 1 => [true, true, false, false],
                _ => [true, false, false, false],
            },
            ArtworkCoverage::FullNet => match face {
                0 => [
                    true,
                    true,
                    self.construction.has_face(4),
                    self.construction.has_face(5),
                ],
                1 => [true, true, false, false],
                2 => [true, false, false, false],
                3 => [false, true, false, false],
                4 => [false, false, false, true],
                5 => [false, false, true, false],
                _ => [false; 4],
            },
            _ => [false; 4],
        }
    }
    fn fit(layer: &Layer, img: &RgbaImage, size: Vec2) -> (Vec2, f32) {
        let radians = layer.angle.to_radians();
        let (sin, cos) = radians.sin_cos();
        let size_px = vec2(img.width() as f32, img.height() as f32);
        let rotated = vec2(
            size_px.x * cos.abs() + size_px.y * sin.abs(),
            size_px.x * sin.abs() + size_px.y * cos.abs(),
        );
        (
            rotated,
            (size.x / rotated.x).min(size.y / rotated.y) * layer.scale,
        )
    }
    pub fn png(&self, size: u32) -> image::ImageResult<Vec<u8>> {
        let mut bytes = Cursor::new(Vec::new());
        self.render(size).write_to(&mut bytes, ImageFormat::Png)?;
        Ok(bytes.into_inner())
    }
    pub fn sample() -> Self {
        let mut s = Self::default();
        let images = [
            (0, 2, include_bytes!("../assets/front.png").as_slice()),
            (1, 3, include_bytes!("../assets/right.png").as_slice()),
            (4, 5, include_bytes!("../assets/lid.png").as_slice()),
        ];
        for (face, opposite, bytes) in images {
            if let Ok(img) = image::load_from_memory(bytes) {
                let img = img.into_rgba8();
                s.place(face, img.clone());
                s.place(opposite, img);
            }
        }
        s
    }
    pub fn coverage_size(&self) -> Vec2 {
        self.print_area(0)
    }

    pub fn layer_id(&self, id: usize) -> usize {
        match self.coverage {
            ArtworkCoverage::FrontRight if id == 1 => 0,
            ArtworkCoverage::SideBand if id <= 3 => 0,
            ArtworkCoverage::FullNet => 0,
            _ => id,
        }
    }

    pub fn shares_face_artwork(&self, face: usize) -> bool {
        match self.coverage {
            ArtworkCoverage::FrontRight => face <= 1,
            ArtworkCoverage::SideBand => face <= 3,
            ArtworkCoverage::FullNet => face < 6,
            ArtworkCoverage::Separate => false,
        }
    }
    pub fn artwork_dpi(&self, face: usize) -> Option<f32> {
        let id = self.layer_id(face);
        let layer = &self.layers[id];
        let image = layer.image.as_ref()?;
        let (_, fit) = Self::fit(layer, image, self.print_area(id));
        (fit > 0.).then_some(25.4 / fit)
    }
    pub fn apply_material(&mut self, material: MaterialPreset) {
        let spec = material.spec();
        self.material = material;
        self.stock_thickness = spec.thickness;
        self.flap_clearance = spec.flap_clearance;
        self.corner_radius = spec.corner_radius;
        self.satin = spec.gloss >= 0.45;
    }

    pub fn diecut_options(&self) -> DiecutOptions {
        DiecutOptions {
            stock_thickness: self.stock_thickness,
            bleed: self.bleed,
            safe_margin: self.safe_margin,
            flap_clearance: self.flap_clearance,
            corner_radius: self.corner_radius,
            glue_flap_width: self.glue_flap_width,
        }
    }
    pub fn production_dimensions(&self) -> [f64; 3] {
        let mut dimensions = self.dimensions;
        if self.measure_inside {
            for dimension in &mut dimensions {
                *dimension += self.stock_thickness * 2.;
            }
        }
        dimensions
    }
    pub fn fill_bleed(&mut self, face: usize) -> bool {
        let id = self.layer_id(face);
        let size = self.print_area(id);
        let layer = &mut self.layers[id];
        let Some(image) = &layer.image else {
            return false;
        };
        let (pixels, fit) = Self::fit(layer, image, size);
        let required = (size + Vec2::splat(2. * self.bleed as f32)) / pixels;
        let scale = required.max_elem() / (fit / layer.scale);
        if scale > 5. {
            return false;
        }
        layer.scale = scale;
        layer.offset = [0.; 2];
        true
    }

    pub fn artwork_transform(&self, face: usize) -> Option<ArtworkTransform> {
        let id = self.layer_id(face);
        let layer = &self.layers[id];
        let image = layer.image.as_ref()?;
        let print_size = self.print_area(id);
        let face_size = self.face_size(face);
        let (_, fit) = Self::fit(layer, image, print_size);
        let image_size = vec2(image.width() as f32, image.height() as f32);
        let radians = layer.angle.to_radians();
        let (sin, cos) = radians.sin_cos();
        let center = print_size * 0.5 + Vec2::from(layer.offset) - self.artwork_origin(face);
        let rotate = |q: Vec2| vec2(cos * q.x - sin * q.y, sin * q.x + cos * q.y);
        let half = image_size * fit * 0.5;
        let polygon = [
            vec2(-half.x, -half.y),
            vec2(half.x, -half.y),
            half,
            vec2(-half.x, half.y),
        ]
        .map(|q| {
            let p = center + rotate(q);
            [p.x, p.y]
        });
        Some(ArtworkTransform {
            center: [center.x, center.y],
            polygon,
            face_size: [face_size.x, face_size.y],
        })
    }
    pub fn artwork_print_check(&self, face: usize) -> Option<ArtworkPrintCheck> {
        let id = self.layer_id(face);
        let layer = &self.layers[id];
        let image = layer.image.as_ref()?;
        let print_size = self.print_area(id);
        let face_size = self.face_size(face);
        let (rotated, fit) = Self::fit(layer, image, print_size);
        let dpi = (fit > 0.).then_some(25.4 / fit)?;
        let printed = rotated * fit;
        let center = print_size * 0.5 + Vec2::from(layer.offset) - self.artwork_origin(face);
        let min = center - printed * 0.5;
        let max = center + printed * 0.5;
        let insets = [min.x, face_size.x - max.x, min.y, face_size.y - max.y];
        let mut flagged =
            insets.map(|n| n > -(self.bleed as f32) + 0.001 && n <= self.safe_margin as f32);
        for (index, continuous) in self.continuous_edges(face).into_iter().enumerate() {
            flagged[index] &= !continuous;
        }
        let edge_issues = flagged.iter().filter(|&&b| b).count();
        Some(ArtworkPrintCheck {
            dpi,
            edge_issues,
            insets,
            flagged,
        })
    }
    pub fn place(&mut self, face: usize, image: RgbaImage) {
        let id = self.layer_id(face);
        self.layers[id].template = None;
        self.layers[id].image = Some(Arc::new(image));
    }
    pub fn face_size(&self, id: usize) -> Vec2 {
        let [w, d, h] = self.dimensions.map(|n| n as f32);
        match id {
            0 | 2 => vec2(w, h),
            1 | 3 => vec2(d, h),
            _ => vec2(w, d),
        }
    }
    pub fn paper(&self, face: usize, u: f32, v: f32) -> [u8; 3] {
        let id = self.layer_id(face);
        let layer = &self.layers[id];
        let spec = self.material.spec();
        let substrate = spec.surface;
        let Some(img) = &layer.image else {
            return substrate;
        };
        let size = self.print_area(id);
        let p = vec2(u, v) * self.face_size(face) + self.artwork_origin(face);
        let image_size = vec2(img.width() as f32, img.height() as f32);
        let (_, fit) = Self::fit(layer, img, size);
        let q = (p - size * 0.5 - Vec2::from(layer.offset)) / fit;
        let radians = layer.angle.to_radians();
        let (sin, cos) = radians.sin_cos();
        // Invert the clockwise rotation used to present the artwork. Positive
        // angles therefore turn the image clockwise on the face, matching the
        // visual direction a designer sees while dragging its rotation handle.
        let src = vec2(cos * q.x + sin * q.y, -sin * q.x + cos * q.y) + image_size * 0.5;
        if src.x < 0. || src.y < 0. || src.x >= image_size.x || src.y >= image_size.y {
            return substrate;
        }
        let pixel = img[(src.x as u32, src.y as u32)];
        let alpha = pixel[3] as f32 / 255.;
        let absorb = spec.absorbency * alpha;
        let luma = 0.2126 * pixel[0] as f32 + 0.7152 * pixel[1] as f32 + 0.0722 * pixel[2] as f32;
        let printed: [f32; 3] = std::array::from_fn(|i| {
            let desaturated = pixel[i] as f32 * (1. - absorb * 0.34) + luma * absorb * 0.34;
            desaturated * (1. - absorb * 0.12)
        });
        std::array::from_fn(|i| {
            (printed[i] * alpha + substrate[i] as f32 * (1. - alpha)).round() as u8
        })
    }

    fn material_grain(&self, face: usize, uv: Vec2) -> f32 {
        let texture = self.material.spec().texture;
        if texture <= 0. {
            return 0.;
        }
        let mm = uv * self.face_size(face);
        let gx = (mm.x * 2.8).floor() as i32 as u32;
        let gy = (mm.y * 2.8).floor() as i32 as u32;
        let hash = (gx.wrapping_mul(73856093)
            ^ gy.wrapping_mul(19349663)
            ^ (face as u32).wrapping_mul(83492791))
            % 1024;
        let random = hash as f32 / 1024. - 0.5;
        let wave = |phase: f32| {
            let turn = phase.fract();
            1. - (turn * 2. - 1.).abs() - 0.5
        };
        let broad = wave(mm.y * 0.238 + face as f32 * 0.31);
        let fine = wave(mm.y * 0.071 + mm.x * 0.018 + face as f32 * 0.17);
        let fibre = (broad * 0.65 + fine * 0.35) * 0.75;
        (random * 0.65 + fibre * 0.35) * texture
    }

    pub fn faces(&self) -> Vec<Face> {
        self.projected_faces(false)
    }
    fn projected_faces(&self, interior: bool) -> Vec<Face> {
        if self.fold < 0.999 {
            return Vec::new();
        }
        let [w, d, h] = self.dimensions.map(|n| n as f32);
        let (sy, cy) = self.yaw.to_radians().sin_cos();
        let (sp, cp) = self.pitch.to_radians().sin_cos();
        let k = 0.84 * self.zoom / (w * w + d * d + h * h).sqrt();
        let x = vec2(cy, sp * sy) * w * k;
        let y = vec2(0., cp) * h * k;
        let z = vec2(-sy, sp * cy) * d * k;
        let (lx, lz) = (self.yaw + self.light).to_radians().sin_cos();
        [
            (z, x, y, lz),
            (x, -z, y, lx),
            (-z, -x, y, -lz),
            (-x, z, y, -lx),
            (-y, x, z, 1.),
            (y, x, -z, -0.7),
        ]
        .into_iter()
        .enumerate()
        .filter_map(|(id, (axis, across, down, light))| {
            let area = cross(across, down);
            (self.construction.has_face(id) && if interior { area < -1e-8 } else { area > 1e-8 })
                .then_some(Face {
                    id,
                    origin: Vec2::splat(0.5) + (axis - across - down) * 0.5,
                    across,
                    down,
                    brightness: 0.76 + 0.24 * light,
                })
        })
        .collect()
    }
    pub fn pick(&self, x: f32, y: f32) -> Option<usize> {
        self.faces()
            .into_iter()
            .find(|f| f.uv(vec2(x, y)).is_some())
            .map(|f| f.id)
    }

    pub fn render(&self, size: u32) -> RgbaImage {
        if self.fold < 0.999 {
            return fold::render_fold_preview(self, size);
        }
        let faces = self.faces();
        let n = size as f32;
        let bg = self
            .background
            .map_or(Rgba([0; 4]), |[r, g, b]| Rgba([r, g, b, 255]));
        let mut out = RgbaImage::from_pixel(size, size, bg);
        if self.shadow && self.pitch >= 0. {
            self.ground_shadow(&mut out, &faces);
        }
        let inside = if self.construction.has_face(4) {
            vec![]
        } else {
            self.projected_faces(true)
        };
        for face in inside.into_iter().chain(faces) {
            let interior = cross(face.across, face.down) < 0.;
            let corners = face.corners();
            let min = corners.into_iter().fold(Vec2::splat(1.), Vec2::min) * n;
            let max = corners.into_iter().fold(Vec2::ZERO, Vec2::max) * n;
            for y in min.y as u32..size.min(max.y.ceil() as u32) {
                for x in min.x as u32..size.min(max.x.ceil() as u32) {
                    let p = vec2(x as f32 + 0.5, y as f32 + 0.5) / n;
                    if let Some(uv) = face.uv(p) {
                        if interior {
                            // Darken the inner walls away from the open rim.
                            let depth = if face.id == 5 {
                                1.
                            } else if self.construction.has_face(5) {
                                uv.y
                            } else {
                                uv.y.min(1. - uv.y)
                            };
                            let shade = (1.45 - face.brightness) * (1. - 0.65 * depth);
                            let [r, g, b] = self.material.spec().surface.map(|c| (c as f32 * shade) as u8);
                            out[(x, y)] = Rgba([r, g, b, 255]);
                            continue;
                        }
                        let ink = self.paper(face.id, uv.x, uv.y);
                        let sheen = if self.satin {
                            35. * (1. - (uv.x + 0.3 * uv.y - 0.5 - self.light / 150.).abs() * 3.)
                                .max(0.)
                                .powi(2)
                        } else {
                            0.
                        };
                        let grain = self.material_grain(face.id, uv);
                        let shade = face.brightness * (1.035 - 0.07 * uv.y) * (1. + grain * 0.16);
                        let [r, g, b] = ink.map(|c| (c as f32 * shade + sheen).clamp(0., 255.) as u8);
                        out[(x, y)] = Rgba([r, g, b, 255]);
                    }
                }
            }
        }
        out
    }
    fn ground_shadow(&self, out: &mut RgbaImage, faces: &[Face]) {
        let n = out.width() as f32;
        let radius = 0.01 + 0.06 * self.softness;
        let shift = vec2(-self.light / 5500., 0.002);
        // A soft contact band follows each visible bottom edge.
        for face in faces.iter().filter(|f| f.id < 4) {
            let a = face.origin + face.down + shift;
            let b = a + face.across;
            let min = (a.min(b) - Vec2::splat(radius * 3.)) * n;
            let max = (a.max(b) + Vec2::splat(radius * 3.)) * n;
            for y in min.y as u32..out.height().min(max.y.ceil() as u32) {
                for x in min.x as u32..out.width().min(max.x.ceil() as u32) {
                    let delta = vec2(x as f32 + 0.5, y as f32 + 0.5) / n - a;
                    let t = (delta.dot(face.across) / face.across.length_sq()).clamp(0., 1.);
                    let dist = (delta - t * face.across).length_sq();
                    let alpha = 0.24 * (-dist / (radius * radius)).exp();
                    let pixel = &mut out[(x, y)];
                    if let Some(bg) = self.background {
                        for c in 0..3 {
                            pixel[c] = pixel[c].min((bg[c] as f32 * (1. - alpha)).round() as u8);
                        }
                    } else {
                        pixel[3] = pixel[3].max((alpha * 255.) as u8);
                    }
                }
            }
        }
    }
    /// Render four folding stages into one transparent contact sheet. This is
    /// intended as a lightweight process snapshot for designer/client review,
    /// not as a replacement for structural validation.
    pub fn fold_contact_sheet(&self, size: u32) -> RgbaImage {
        let gap = 8;
        let width = size * 4 + gap * 3;
        let mut output = RgbaImage::from_pixel(width, size, Rgba([0, 0, 0, 0]));
        for (index, fold) in [0., 1. / 3., 2. / 3., 1.].into_iter().enumerate() {
            let mut scene = self.clone();
            scene.fold = fold;
            let frame = scene.render(size);
            imageops::overlay(&mut output, &frame, index as i64 * (size + gap) as i64, 0);
        }
        output
    }
}

/// Collapses rapid adjustments into one undo step while retaining earlier states.
pub struct EditHistory<T> {
    steps: Vec<T>,
    last_change: Option<std::time::Instant>,
    limit: usize,
}

impl<T> Default for EditHistory<T> {
    fn default() -> Self {
        Self {
            steps: Vec::new(),
            last_change: None,
            limit: 100,
        }
    }
}

impl<T: Clone> EditHistory<T> {
    pub fn record(&mut self, previous: &T, now: std::time::Instant, idle: std::time::Duration) {
        let separate = self
            .last_change
            .is_none_or(|then| now.duration_since(then) > idle);
        if separate {
            if self.steps.len() == self.limit {
                self.steps.remove(0);
            }
            self.steps.push(previous.clone());
        }
        self.last_change = Some(now);
    }
    pub fn undo(&mut self) -> Option<T> {
        self.last_change = None;
        self.steps.pop()
    }
    pub fn len(&self) -> usize {
        self.steps.len()
    }
    pub fn clear(&mut self) {
        self.steps.clear();
        self.last_change = None;
    }
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transparent_export_has_paper_in_center() {
        let s = Studio {
            background: None,
            shadow: false,
            ..Default::default()
        };
        let img = s.render(128);
        assert_eq!(img[(64, 64)][3], 255);
        assert_eq!(img[(0, 0)][3], 0);
    }

    #[test]
    fn orbit_picks_correct_side() {
        let mut s = Studio {
            pitch: 0.,
            ..Default::default()
        };
        for (angle, face) in [(0., 0), (90., 1), (180., 2), (-90., 3)] {
            s.yaw = angle;
            assert_eq!(s.pick(0.5, 0.5), Some(face));
            assert_eq!(s.pick(0., 0.), None);
        }
    }

    #[test]
    fn fold_contact_sheet_contains_four_stages() {
        let sheet = Studio::default().fold_contact_sheet(64);
        assert_eq!(sheet.dimensions(), (64 * 4 + 8 * 3, 64));
        assert!(sheet.pixels().any(|pixel| pixel[3] > 0));
    }

    #[test]
    fn front_artwork_is_upright_and_not_mirrored() {
        let mut s = Studio {
            yaw: 0.,
            pitch: 0.,
            ..Default::default()
        };
        s.place(
            0,
            RgbaImage::from_fn(100, 160, |x, y| {
                Rgba([
                    if x < 50 { 255 } else { 0 },
                    if y < 80 { 255 } else { 0 },
                    0,
                    255,
                ])
            }),
        );
        let img = s.render(200);
        assert!(img[(80, 80)][0] > 140 && img[(80, 80)][1] > 140);
        assert!(img[(120, 120)][0] < 30 && img[(120, 120)][1] < 30);
    }
}
