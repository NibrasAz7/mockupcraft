use base64::{Engine as _, engine::general_purpose::STANDARD};
use image::{ImageReader, Limits};
use serde::{Deserialize, Serialize};
use std::{io::Cursor, path::Path, sync::Arc};

use crate::{ArtworkCoverage, DiecutReference, Layer, MaterialPreset, Studio};

pub const PROJECT_VERSION: u32 = 3;
const MAX_PROJECT_BYTES: usize = 384 * 1024 * 1024;
const MAX_IMAGE_SIDE: u32 = 8192;

#[derive(Clone)]
pub struct Variant {
    pub name: String,
    pub scene: Studio,
}

#[derive(Clone)]
pub struct Project {
    active_face: usize,
    current: usize,
    variants: Vec<Variant>,
}

impl Project {
    pub fn from_scene(scene: Studio, active_face: usize) -> Self {
        Self {
            active_face,
            current: 0,
            variants: vec![Variant {
                name: "Main".into(),
                scene,
            }],
        }
    }

    pub fn active_face(&self) -> usize {
        self.active_face
    }

    pub fn current_scene(&self) -> Studio {
        self.variants[self.current].scene.clone()
    }

    pub fn replace_current_scene(&mut self, scene: Studio, active_face: usize) {
        self.variants[self.current].scene = scene;
        self.active_face = active_face;
    }

    pub fn rename_current(&mut self, name: impl Into<String>) {
        self.variants[self.current].name = name.into();
    }

    pub fn duplicate_current(&mut self, name: impl Into<String>) {
        let mut copy = self.variants[self.current].clone();
        copy.name = name.into();
        self.variants.insert(self.current + 1, copy);
        self.current += 1;
    }

    pub fn select_variant(&mut self, index: usize) -> bool {
        if index >= self.variants.len() {
            return false;
        }
        self.current = index;
        true
    }

    pub fn current_variant(&self) -> usize {
        self.current
    }

    pub fn current_name(&self) -> &str {
        &self.variants[self.current].name
    }

    pub fn variant_names(&self) -> Vec<&str> {
        self.variants.iter().map(|v| v.name.as_str()).collect()
    }

    pub fn encode(&self) -> Result<String, String> {
        let data = ProjectData::from_project(self)?;
        serde_json::to_string_pretty(&data).map_err(|e| format!("Cannot encode project: {e}"))
    }

    pub fn decode(text: &str) -> Result<Self, String> {
        if text.len() > MAX_PROJECT_BYTES {
            return Err("Project file is too large.".into());
        }
        let data: ProjectData = serde_json::from_str(text)
            .map_err(|_| "This is not a readable MockupCraft project.".to_owned())?;
        if !(1..=PROJECT_VERSION).contains(&data.version) {
            return Err(format!(
                "Project version {} is not supported by this version of MockupCraft.",
                data.version
            ));
        }
        data.into_project()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        craft_atomic::atomic_write(path, self.encode()?.as_bytes())
            .map_err(|e| e.to_string())
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("Cannot open project: {e}"))?;
        if bytes.len() > MAX_PROJECT_BYTES {
            return Err("Project file is too large.".into());
        }
        let text =
            String::from_utf8(bytes).map_err(|_| "Project file is not valid text.".to_owned())?;
        Self::decode(&text)
    }
}

#[derive(Serialize, Deserialize)]
struct ProjectData {
    version: u32,
    active_face: usize,
    current: usize,
    variants: Vec<VariantData>,
}

impl ProjectData {
    fn from_project(project: &Project) -> Result<Self, String> {
        Ok(Self {
            version: PROJECT_VERSION,
            active_face: project.active_face,
            current: project.current,
            variants: project
                .variants
                .iter()
                .map(|v| {
                    Ok(VariantData {
                        name: v.name.clone(),
                        scene: StudioData::from_scene(&v.scene)?,
                    })
                })
                .collect::<Result<_, String>>()?,
        })
    }

    fn into_project(self) -> Result<Project, String> {
        if self.variants.is_empty() {
            return Err("Project contains no variants.".into());
        }
        if self.current >= self.variants.len() || self.active_face >= 6 {
            return Err("Project contains an invalid selection.".into());
        }
        let variants = self
            .variants
            .into_iter()
            .map(|v| {
                Ok(Variant {
                    name: v.name,
                    scene: v.scene.into_scene()?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Project {
            active_face: self.active_face,
            current: self.current,
            variants,
        })
    }
}

#[derive(Serialize, Deserialize)]
struct VariantData {
    name: String,
    scene: StudioData,
}



fn default_material_key() -> String {
    MaterialPreset::default().key().to_owned()
}

fn default_stock_thickness() -> f64 {
    0.35
}

fn default_bleed() -> f64 {
    3.
}

fn default_safe_margin() -> f64 {
    5.
}

fn default_fold() -> f32 {
    1.
}

fn default_flap_clearance() -> f64 {
    0.75
}

fn default_corner_radius() -> f64 {
    0.8
}


fn validate_range(name: &str, value: f64, min: f64, max: f64) -> Result<(), String> {
    if !value.is_finite() || !(min..=max).contains(&value) {
        return Err(format!(
            "Project field {name} is outside the supported range {min} to {max}."
        ));
    }
    Ok(())
}

fn validate_scene_values(data: &StudioData) -> Result<(), String> {
    validate_range("crease allowance", data.crease_allowance, -3., 3.)?;
    for (index, dimension) in data.dimensions.iter().enumerate() {
        validate_range(&format!("dimensions[{index}]"), *dimension, 5., 2000.)?;
    }
    validate_range("yaw", data.yaw as f64, -180., 180.)?;
    validate_range("pitch", data.pitch as f64, -90., 90.)?;
    validate_range("zoom", data.zoom as f64, 0.4, 2.5)?;
    if let Some([yaw, pitch, zoom]) = data.saved_view {
        validate_range("saved yaw", yaw as f64, -180., 180.)?;
        validate_range("saved pitch", pitch as f64, -90., 90.)?;
        validate_range("saved zoom", zoom as f64, 0.4, 2.5)?;
    }
    validate_range("light", data.light as f64, -90., 90.)?;
    validate_range("softness", data.softness as f64, 0., 1.)?;
    validate_range("stock thickness", data.stock_thickness, 0.1, 2.)?;
    validate_range("bleed", data.bleed, 0., 20.)?;
    validate_range("safe margin", data.safe_margin, 0., 50.)?;
    validate_range("flap clearance", data.flap_clearance, 0., 3.)?;
    validate_range("corner radius", data.corner_radius, 0., 5.)?;
    validate_range("glue flap width", data.glue_flap_width, 0., 80.)?;
    validate_range("fold", data.fold as f64, 0., 1.)?;
    if let Some(reference) = &data.diecut {
        reference.validate()?;
    }
    for (index, layer) in data.layers.iter().enumerate() {
        validate_range(&format!("artwork scale {index}"), layer.scale as f64, 0.05, 5.)?;
        for axis in layer.offset {
            validate_range("artwork offset", axis as f64, -10000., 10000.)?;
        }
        if let Some(angle) = layer.angle {
            validate_range("artwork angle", angle as f64, -3600., 3600.)?;
        }
    }
    Ok(())
}

#[derive(Serialize, Deserialize)]
struct StudioData {
    #[serde(default)]
    construction: crate::Construction,
    #[serde(default)]
    crease_allowance: f64,
    dimensions: [f64; 3],
    yaw: f32,
    pitch: f32,
    zoom: f32,
    saved_view: Option<[f32; 3]>,
    light: f32,
    softness: f32,
    satin: bool,
    background: Option<[u8; 3]>,
    shadow: bool,
    wrap: bool,
    #[serde(default)]
    coverage: String,
    #[serde(default = "default_stock_thickness")]
    stock_thickness: f64,
    #[serde(default = "default_bleed")]
    bleed: f64,
    #[serde(default = "default_safe_margin")]
    safe_margin: f64,
    #[serde(default = "default_flap_clearance")]
    flap_clearance: f64,
    #[serde(default = "default_corner_radius")]
    corner_radius: f64,
    #[serde(default)]
    glue_flap_width: f64,
    #[serde(default)]
    measure_inside: bool,
    #[serde(default = "default_fold")]
    fold: f32,
    #[serde(default = "default_material_key")]
    material: String,
    #[serde(default)]
    diecut: Option<DiecutReference>,
    layers: Vec<LayerData>,
}

impl StudioData {
    fn from_scene(scene: &Studio) -> Result<Self, String> {
        let layers = scene
            .layers
            .iter()
            .map(LayerData::from_layer)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            construction: scene.construction,
            crease_allowance: scene.crease_allowance,
            dimensions: scene.dimensions,
            yaw: scene.yaw,
            pitch: scene.pitch,
            zoom: scene.zoom,
            saved_view: scene.saved_view,
            light: scene.light,
            softness: scene.softness,
            satin: scene.satin,
            background: scene.background,
            shadow: scene.shadow,
            wrap: scene.coverage == ArtworkCoverage::FrontRight,
            coverage: scene.coverage.key().to_owned(),
            stock_thickness: scene.stock_thickness,
            bleed: scene.bleed,
            safe_margin: scene.safe_margin,
            flap_clearance: scene.flap_clearance,
            corner_radius: scene.corner_radius,
            glue_flap_width: scene.glue_flap_width,
            measure_inside: scene.measure_inside,
            fold: scene.fold,
            material: scene.material.key().to_owned(),
            diecut: scene.diecut.clone(),
            layers,
        })
    }

    fn into_scene(self) -> Result<Studio, String> {
        if self.layers.len() != 6 {
            return Err("Project does not contain six carton faces.".into());
        }
        validate_scene_values(&self)?;
        let layers = self
            .layers
            .into_iter()
            .enumerate()
            .map(|(face, layer)| layer.into_layer(face))
            .collect::<Result<Vec<_>, _>>()?
            .try_into()
            .map_err(|_| "Project does not contain six carton faces.".to_owned())?;
        let coverage = if self.coverage.is_empty() {
            if self.wrap { ArtworkCoverage::FrontRight } else { ArtworkCoverage::Separate }
        } else {
            ArtworkCoverage::from_key(&self.coverage)
                .ok_or_else(|| format!("Project contains an unknown artwork coverage: {}", self.coverage))?
        };
        Ok(Studio {
            construction: self.construction,
            crease_allowance: self.crease_allowance,
            dimensions: self.dimensions,
            layers,
            yaw: self.yaw,
            pitch: self.pitch,
            zoom: self.zoom,
            saved_view: self.saved_view,
            light: self.light,
            softness: self.softness,
            satin: self.satin,
            background: self.background,
            shadow: self.shadow,
            coverage,
            stock_thickness: self.stock_thickness,
            bleed: self.bleed,
            safe_margin: self.safe_margin,
            flap_clearance: self.flap_clearance,
            corner_radius: self.corner_radius,
            glue_flap_width: self.glue_flap_width,
            measure_inside: self.measure_inside,
            fold: self.fold,
            material: MaterialPreset::from_key(&self.material)
                .ok_or_else(|| format!("Project contains an unknown material: {}", self.material))?,
            diecut: self.diecut,
        })
    }
}

#[derive(Serialize, Deserialize)]
struct LayerData {
    template: Option<crate::TemplateLayers>,
    image_png: Option<String>,
    scale: f32,
    offset: [f32; 2],
    #[serde(default, skip_serializing)]
    turn: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    angle: Option<f32>,
}

impl LayerData {
    fn from_layer(layer: &Layer) -> Result<Self, String> {
        let image_png = layer
            .image
            .as_ref()
            .filter(|_| layer.template.is_none())
            .map(|image| {
                let mut bytes = Cursor::new(Vec::new());
                image
                    .write_to(&mut bytes, image::ImageFormat::Png)
                    .map_err(|e| format!("Cannot store artwork: {e}"))?;
                Ok::<_, String>(STANDARD.encode(bytes.into_inner()))
            })
            .transpose()?;
        Ok(Self {
            template: layer.template.clone(),
            image_png,
            scale: layer.scale,
            offset: layer.offset,
            turn: 0,
            angle: Some(layer.angle),
        })
    }

    fn into_layer(self, face: usize) -> Result<Layer, String> {
        if self.template.is_some() && self.image_png.is_some() {
            return Err("Ambiguous layer source".into());
        }
        let image = self
            .image_png
            .map(|encoded| {
                let bytes = STANDARD
                    .decode(encoded)
                    .map_err(|_| "Stored artwork is not valid encoded data.".to_owned())?;
                let mut reader = ImageReader::new(Cursor::new(bytes))
                    .with_guessed_format()
                    .map_err(|e| format!("Cannot read stored artwork: {e}"))?;
                let mut limits = Limits::default();
                limits.max_image_width = Some(MAX_IMAGE_SIDE);
                limits.max_image_height = Some(MAX_IMAGE_SIDE);
                limits.max_alloc = Some(256 * 1024 * 1024);
                reader.limits(limits);
                reader
                    .decode()
                    .map(|image| Arc::new(image.into_rgba8()))
                    .map_err(|_| "Stored artwork is missing, unsupported or too large.".to_owned())
            })
            .transpose()?;
        Ok(Layer {
            image: match &self.template {
                Some(recipe) => Some(Arc::new(recipe.render(face)?)),
                None => image,
            },
            template: self.template,
            scale: self.scale,
            offset: self.offset,
            angle: self.angle.unwrap_or(self.turn as f32 * 90.),
        })
    }
}
