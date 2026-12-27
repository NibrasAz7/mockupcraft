use ab_glyph::{Font, point};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use image::{Rgba, RgbaImage, imageops};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::{ArtworkCoverage, Layer, Studio};

const PHOTO_LICENSE: &str = "Unsplash License — free for commercial use; attribution not required";
const FONT_BOLD: &[u8] = include_bytes!("../assets/fonts/Montserrat-Bold.ttf");
const FONT_REGULAR: &[u8] = include_bytes!("../assets/fonts/Montserrat-Regular.ttf");

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TemplateStyle {
    BoldBand,
    Editorial,
    Minimal,
    Nature,
}

#[derive(Clone, Copy)]
pub struct TemplateSpec {
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub photo: &'static [u8],
    pub source: &'static str,
    pub license: &'static str,
    pub primary: [u8; 3],
    pub accent: [u8; 3],
    pub paper: [u8; 3],
    pub style: TemplateStyle,
    pub fallback_brand: &'static str,
    pub fallback_product: &'static str,
}

pub const TEMPLATES: &[TemplateSpec] = &[
    TemplateSpec {
        name: "Roast Ember",
        category: "Coffee",
        description: "Dark roast coffee with a strong lower band and copper accent.",
        photo: include_bytes!("../assets/templates/coffee.jpg"),
        source: "https://images.unsplash.com/photo-1447933601403-0c6688de566e",
        license: PHOTO_LICENSE,
        primary: [30, 43, 45],
        accent: [219, 112, 55],
        paper: [244, 232, 211],
        style: TemplateStyle::BoldBand,
        fallback_brand: "SORA",
        fallback_product: "SINGLE ORIGIN",
    },
    TemplateSpec {
        name: "Golden Bloom",
        category: "Beauty",
        description: "Bright botanical carton for cosmetics, soap and wellness products.",
        photo: include_bytes!("../assets/templates/flowers.jpg"),
        source: "https://images.unsplash.com/photo-1490750967868-88aa4486c946",
        license: PHOTO_LICENSE,
        primary: [45, 73, 62],
        accent: [238, 172, 43],
        paper: [250, 244, 224],
        style: TemplateStyle::Editorial,
        fallback_brand: "BLOOM",
        fallback_product: "BOTANICAL CARE",
    },
    TemplateSpec {
        name: "Citrus Pop",
        category: "Food",
        description: "Clean blue-and-orange pack for fresh drinks, snacks and sweets.",
        photo: include_bytes!("../assets/templates/citrus.jpg"),
        source: "https://images.unsplash.com/photo-1557800636-894a64c1696f",
        license: PHOTO_LICENSE,
        primary: [21, 91, 132],
        accent: [244, 112, 40],
        paper: [242, 247, 248],
        style: TemplateStyle::Minimal,
        fallback_brand: "POP",
        fallback_product: "CITRUS SPARK",
    },
    TemplateSpec {
        name: "Alpine Harvest",
        category: "Outdoor",
        description: "Premium landscape treatment for tea, grains and outdoor goods.",
        photo: include_bytes!("../assets/templates/mountain.jpg"),
        source: "https://images.unsplash.com/photo-1506905925346-21bda4d32df4",
        license: PHOTO_LICENSE,
        primary: [29, 48, 68],
        accent: [222, 128, 88],
        paper: [239, 233, 218],
        style: TemplateStyle::Nature,
        fallback_brand: "ALPINE",
        fallback_product: "MOUNTAIN BLEND",
    },
    TemplateSpec {
        name: "Tide Mineral",
        category: "Wellness",
        description: "Airy coastal layout for mineral salts, soap and wellness products.",
        photo: include_bytes!("../assets/templates/ocean.jpg"),
        source: "https://images.unsplash.com/photo-1505118380757-91f5f5632de0",
        license: PHOTO_LICENSE,
        primary: [12, 78, 92],
        accent: [238, 244, 239],
        paper: [235, 243, 239],
        style: TemplateStyle::Minimal,
        fallback_brand: "TIDE",
        fallback_product: "MINERAL SOAK",
    },
    TemplateSpec {
        name: "Forest Reserve",
        category: "Tea",
        description: "Deep woodland layout with a quiet premium shelf presence.",
        photo: include_bytes!("../assets/templates/forest.jpg"),
        source: "https://images.unsplash.com/photo-1441974231531-c6227db76b6e",
        license: PHOTO_LICENSE,
        primary: [23, 48, 35],
        accent: [185, 142, 69],
        paper: [238, 232, 210],
        style: TemplateStyle::Nature,
        fallback_brand: "RESERVE",
        fallback_product: "FOREST TEA",
    },
    TemplateSpec {
        name: "Melon Market",
        category: "Food",
        description: "Fresh produce layout with a bright, clean market feel.",
        photo: include_bytes!("../assets/templates/melon.jpg"),
        source: "https://images.unsplash.com/photo-1587049352846-4a222e784d38",
        license: PHOTO_LICENSE,
        primary: [39, 92, 67],
        accent: [225, 67, 69],
        paper: [244, 243, 231],
        style: TemplateStyle::Editorial,
        fallback_brand: "MARKET",
        fallback_product: "SWEET MELON",
    },
    TemplateSpec {
        name: "Studio Form",
        category: "Modern",
        description: "Architectural monochrome design for stationery and modern goods.",
        photo: include_bytes!("../assets/templates/architecture.jpg"),
        source: "https://images.unsplash.com/photo-1487958449943-2429e8be8625",
        license: PHOTO_LICENSE,
        primary: [24, 28, 32],
        accent: [198, 157, 92],
        paper: [241, 240, 234],
        style: TemplateStyle::BoldBand,
        fallback_brand: "FORM",
        fallback_product: "STUDIO EDITION",
    },
];

#[derive(Clone, Copy)]
pub struct CartonPreset {
    pub name: &'static str,
    pub dimensions: [f64; 3],
}

pub const CARTON_PRESETS: &[CartonPreset] = &[
    CartonPreset { name: "Small carton", dimensions: [70., 45., 120.] },
    CartonPreset { name: "Medium carton", dimensions: [100., 60., 160.] },
    CartonPreset { name: "Tall carton", dimensions: [80., 80., 185.] },
    CartonPreset { name: "Wide carton", dimensions: [140., 55., 105.] },
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TemplateRole {
    Front,
    Side,
    Lid,
}

fn decode_photo(spec: &TemplateSpec) -> RgbaImage {
    image::load_from_memory(spec.photo)
        .map(|image| image.into_rgba8())
        .unwrap_or_else(|_| {
            RgbaImage::from_pixel(
                900,
                1200,
                Rgba([spec.primary[0], spec.primary[1], spec.primary[2], 255]),
            )
        })
}

fn dimensions_for_aspect(aspect: f32, max_side: u32) -> (u32, u32) {
    let aspect = aspect.clamp(0.15, 6.0);
    if aspect >= 1. {
        (max_side, ((max_side as f32 / aspect).round() as u32).max(48))
    } else {
        (((max_side as f32 * aspect).round() as u32).max(48), max_side)
    }
}

fn cover_resize(photo: &RgbaImage, width: u32, height: u32) -> RgbaImage {
    let scale = (width as f32 / photo.width() as f32).max(height as f32 / photo.height() as f32);
    let rw = ((photo.width() as f32 * scale).ceil() as u32).max(width);
    let rh = ((photo.height() as f32 * scale).ceil() as u32).max(height);
    let resized = imageops::resize(photo, rw, rh, imageops::FilterType::Triangle);
    let x = rw.saturating_sub(width) / 2;
    let y = rh.saturating_sub(height) / 2;
    imageops::crop_imm(&resized, x, y, width, height).to_image()
}

fn blend(img: &mut RgbaImage, x: i32, y: i32, color: [u8; 3], alpha: f32) {
    if x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 {
        return;
    }
    let alpha = alpha.clamp(0., 1.);
    let pixel = &mut img[(x as u32, y as u32)];
    for c in 0..3 {
        pixel[c] = (color[c] as f32 * alpha + pixel[c] as f32 * (1. - alpha)).round() as u8;
    }
    pixel[3] = 255;
}

fn fill_rect(img: &mut RgbaImage, x0: i32, y0: i32, x1: i32, y1: i32, color: [u8; 3], alpha: f32) {
    let x0 = x0.max(0);
    let y0 = y0.max(0);
    let x1 = x1.min(img.width() as i32);
    let y1 = y1.min(img.height() as i32);
    for y in y0..y1 {
        for x in x0..x1 {
            blend(img, x, y, color, alpha);
        }
    }
}

fn fill_circle(img: &mut RgbaImage, cx: f32, cy: f32, radius: f32, color: [u8; 3], alpha: f32) {
    let rr = radius * radius;
    for y in (cy - radius).floor() as i32..=(cy + radius).ceil() as i32 {
        for x in (cx - radius).floor() as i32..=(cx + radius).ceil() as i32 {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            if dx * dx + dy * dy <= rr {
                blend(img, x, y, color, alpha);
            }
        }
    }
}

fn shade_bottom(img: &mut RgbaImage, start: f32, color: [u8; 3], strength: f32) {
    let h = img.height() as f32;
    for y in 0..img.height() {
        let t = ((y as f32 / h - start) / (1. - start)).clamp(0., 1.);
        if t > 0. {
            for x in 0..img.width() {
                blend(img, x as i32, y as i32, color, strength * t * t);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TemplateLayers {
    pub name: String,
    pub aspect: f32,
    pub brand: String,
    pub product: String,
    pub accent: [u8; 3],
    pub primary: [u8; 3],
    pub paper: [u8; 3],
    pub badge: Badge,
    pub center: [f32; 2],
    pub radius: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Badge {
    None,
    Circle,
    Square,
}

impl TemplateLayers {
    fn new(spec: &TemplateSpec, aspect: f32, brand: &str, product: &str) -> Self {
        Self {
            name: spec.name.into(),
            aspect,
            brand: if brand.trim().is_empty() {
                spec.fallback_brand
            } else {
                brand
            }
            .into(),
            product: if product.trim().is_empty() {
                spec.fallback_product
            } else {
                product
            }
            .into(),
            accent: spec.accent,
            primary: spec.primary,
            paper: spec.paper,
            badge: Badge::None,
            center: [0.18, 0.18],
            radius: 0.09,
        }
    }

    fn spec(&self) -> Result<TemplateSpec, String> {
        let mut spec = *TEMPLATES
            .iter()
            .find(|t| t.name == self.name)
            .ok_or("Unknown template")?;
        if !(0.01..=500.).contains(&self.aspect)
            || !(0.01..=0.5).contains(&self.radius)
            || self.center.iter().any(|n| !(0.0..=1.).contains(n))
            || self.brand.len() > 512
            || self.product.len() > 512
        {
            return Err("Invalid template layer settings".into());
        }
        spec.primary = self.primary;
        spec.paper = self.paper;
        spec.accent = self.accent;
        Ok(spec)
    }

    fn badge_geometry(&self, img: &RgbaImage) -> [f32; 3] {
        [
            self.center[0] * img.width() as f32,
            self.center[1] * img.height() as f32,
            self.radius * img.width().min(img.height()) as f32,
        ]
    }

    pub fn render(&self, face: usize) -> Result<RgbaImage, String> {
        let (mut img, labels) = compose_face(
            &self.spec()?,
            self.aspect,
            role_for_face(face),
            &self.brand,
            &self.product,
            1600,
        );
        for label in labels {
            label.paint(&mut img);
        }
        let [x, y, r] = self.badge_geometry(&img);
        match self.badge {
            Badge::None => (),
            Badge::Circle => fill_circle(&mut img, x, y, r, self.accent, 1.),
            Badge::Square => fill_rect(
                &mut img,
                (x - r) as i32,
                (y - r) as i32,
                (x + r) as i32,
                (y + r) as i32,
                self.accent,
                1.,
            ),
        }
        Ok(img)
    }

    /// Source artwork, independent of placement, board and lighting.
    pub fn artwork_svg(&self, face: usize) -> Result<String, String> {
        let (img, labels) = compose_face(
            &self.spec()?,
            self.aspect,
            role_for_face(face),
            &self.brand,
            &self.product,
            1600,
        );
        let (w, h) = img.dimensions();
        let mut png = std::io::Cursor::new(Vec::new());
        img.write_to(&mut png, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        let data = STANDARD.encode(png.into_inner());
        let mut svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}"><image id="background" width="{w}" height="{h}" href="data:image/png;base64,{data}"/>"#
        );
        for label in labels {
            let text = label
                .text
                .chars()
                .filter(|c| !c.is_control())
                .collect::<String>()
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            let [red, green, blue] = label.color;
            let (id, weight) = if label.bold {
                ("brand", 700)
            } else {
                ("product", 400)
            };
            let rtl = unicode_bidi::BidiInfo::new(&text, None)
                .paragraphs
                .first()
                .is_some_and(|p| p.level.is_rtl());
            let direction = if rtl { "rtl" } else { "ltr" };
            let font = if label.bold { FONT_BOLD } else { FONT_REGULAR };
            let (_, fit) = crate::lettering::layout(
                label.text,
                font,
                label.size,
                label.tracking,
                label.max_width,
            );
            let spacing = if text.is_ascii() {
                label.tracking * fit
            } else {
                0.
            };
            let font_size = 0.82 * label.size * fit;
            svg.push_str(&format!(r#"<text id="{id}" x="{}" y="{}" text-anchor="middle" direction="{direction}" font-family="Montserrat, Noto Sans Arabic, sans-serif" font-weight="{weight}" font-size="{font_size}" letter-spacing="{spacing}" fill="rgb({red},{green},{blue})">{text}</text>"#,label.center_x,label.baseline));
        }
        let [x, y, r] = self.badge_geometry(&img);
        let [red, green, blue] = self.accent;
        let fill = format!("rgb({red},{green},{blue})");
        match self.badge {
            Badge::None => (),
            Badge::Circle => svg.push_str(&format!(
                r#"<circle id="badge" cx="{x}" cy="{y}" r="{r}" fill="{fill}"/>"#
            )),
            Badge::Square => svg.push_str(&format!(
                r#"<rect id="badge" x="{}" y="{}" width="{}" height="{}" fill="{fill}"/>"#,
                x - r,
                y - r,
                r * 2.,
                r * 2.
            )),
        }
        svg.push_str("</svg>");
        Ok(svg)
    }
}

impl Studio {
    pub fn set_template_layers(
        &mut self,
        face: usize,
        recipe: TemplateLayers,
    ) -> Result<(), String> {
        let id = self.layer_id(face);
        let image = recipe.render(id)?;
        self.layers[id].image = Some(Arc::new(image));
        self.layers[id].template = Some(recipe);
        Ok(())
    }
}

pub(crate) fn proof_label(img: &mut RgbaImage, text: &str, center_x: f32, baseline: f32, size: f32, max_width: f32) {
    Label {
        text, center_x, baseline, size, max_width,
        bold: false, tracking: 0., color: [25, 45, 58],
    }.paint(img);
}

struct Label<'a> {
    bold: bool,
    text: &'a str,
    center_x: f32,
    baseline: f32,
    size: f32,
    tracking: f32,
    max_width: f32,
    color: [u8; 3],
}

impl Label<'_> {
    fn paint(&self, img: &mut RgbaImage) {
        let Self {
            bold,
            text,
            center_x,
            baseline,
            size,
            tracking,
            max_width,
            color,
        } = *self;
        let font = if bold { FONT_BOLD } else { FONT_REGULAR };
        for (font, mut glyph) in crate::lettering::layout(text, font, size, tracking, max_width).0 {
            glyph.position += point(center_x, baseline);
            if let Some(outlined) = font.outline_glyph(glyph) {
                let bounds = outlined.px_bounds();
                outlined.draw(|gx, gy, coverage| {
                    blend(
                        img,
                        bounds.min.x as i32 + gx as i32,
                        bounds.min.y as i32 + gy as i32,
                        color,
                        coverage,
                    );
                });
            }
        }
    }
}

fn draw_centered_pair<'a>(
    img: &mut RgbaImage,
    brand: &'a str,
    product: &'a str,
    center_y: f32,
    color: [u8; 3],
    accent: [u8; 3],
) -> Vec<Label<'a>> {
    let w = img.width() as f32;
    let unit = w.min(img.height() as f32);
    fill_rect(
        img,
        (w * 0.34) as i32,
        (center_y - unit * 0.18) as i32,
        (w * 0.66) as i32,
        (center_y - unit * 0.18 + 2.5) as i32,
        accent,
        0.95,
    );
    vec![
        Label {
            bold: true,
            text: brand,
            center_x: w * 0.5,
            baseline: center_y + unit * 0.05,
            size: unit * 0.105,
            tracking: unit * 0.012,
            max_width: w * 0.82,
            color,
        },
        Label {
            bold: false,
            text: product,
            center_x: w * 0.5,
            baseline: center_y + unit * 0.18,
            size: unit * 0.04,
            tracking: unit * 0.008,
            max_width: w * 0.78,
            color,
        },
    ]
}

fn compose_face<'a>(
    spec: &TemplateSpec,
    aspect: f32,
    role: TemplateRole,
    brand_input: &'a str,
    product_input: &'a str,
    max_side: u32,
) -> (RgbaImage, Vec<Label<'a>>) {
    let (width, height) = dimensions_for_aspect(aspect, max_side);
    let photo = decode_photo(spec);
    let mut img = cover_resize(&photo, width, height);
    let w = width as f32;
    let h = height as f32;
    let unit = w.min(h);
    let brand = brand_input.trim();
    let product = product_input.trim();

    let labels = match role {
        TemplateRole::Front => match spec.style {
            TemplateStyle::BoldBand => {
                shade_bottom(&mut img, 0.42, spec.primary, 0.55);
                let band = h * 0.57;
                fill_rect(&mut img, 0, band as i32, width as i32, height as i32, spec.primary, 0.91);
                fill_rect(&mut img, 0, band as i32, width as i32, (band + unit * 0.015) as i32, spec.accent, 0.95);
                fill_circle(&mut img, w * 0.82, band, unit * 0.13, spec.accent, 0.88);
                fill_circle(&mut img, w * 0.82, band, unit * 0.085, spec.primary, 0.48);
                draw_centered_pair(&mut img, brand, product, h * 0.72, spec.paper, spec.accent)
            }
            TemplateStyle::Editorial => {
                let band = h * 0.48;
                fill_rect(&mut img, 0, band as i32, width as i32, height as i32, spec.paper, 0.98);
                fill_rect(&mut img, 0, band as i32, (w * 0.075) as i32, height as i32, spec.primary, 0.96);
                fill_circle(&mut img, w * 0.83, band, unit * 0.15, spec.accent, 0.82);
                draw_centered_pair(
                    &mut img,
                    brand,
                    product,
                    h * 0.69,
                    spec.primary,
                    spec.accent,
                )
            }
            TemplateStyle::Minimal => {
                shade_bottom(&mut img, 0.35, spec.primary, 0.38);
                let y0 = h * 0.56;
                let y1 = h * 0.86;
                fill_rect(
                    &mut img,
                    (w * 0.06) as i32,
                    y0 as i32,
                    (w * 0.94) as i32,
                    y1 as i32,
                    spec.paper,
                    0.84,
                );
                fill_rect(
                    &mut img,
                    (w * 0.06) as i32,
                    y0 as i32,
                    (w * 0.075) as i32,
                    y1 as i32,
                    spec.accent,
                    0.96,
                );
                draw_centered_pair(
                    &mut img,
                    brand,
                    product,
                    h * 0.70,
                    spec.primary,
                    spec.accent,
                )
            }
            TemplateStyle::Nature => {
                shade_bottom(&mut img, 0.28, spec.primary, 0.55);
                fill_circle(&mut img, w * 0.18, h * 0.18, unit * 0.11, spec.accent, 0.32);
                fill_circle(&mut img, w * 0.84, h * 0.28, unit * 0.07, spec.paper, 0.22);
                let band = h * 0.62;
                fill_rect(&mut img, 0, band as i32, width as i32, height as i32, spec.primary, 0.72);
                fill_rect(&mut img, 0, band as i32, width as i32, (band + unit * 0.012) as i32, spec.accent, 0.92);
                draw_centered_pair(&mut img, brand, product, h * 0.76, spec.paper, spec.accent)
            }
        },
        TemplateRole::Side => {
            fill_rect(&mut img, 0, 0, width as i32, height as i32, spec.primary, 0.72);
            fill_rect(&mut img, 0, 0, (w * 0.13).max(4.) as i32, height as i32, spec.accent, 0.95);
            fill_rect(&mut img, (w * 0.78) as i32, 0, width as i32, height as i32, spec.primary, 0.34);
            fill_rect(&mut img, (w * 0.30) as i32, (h * 0.84) as i32, (w * 0.70) as i32, (h * 0.84 + unit * 0.015) as i32, spec.accent, 0.9);
            vec![
                Label {
                    bold: true,
                    text: brand,
                    center_x: w * 0.55,
                    baseline: h * 0.18,
                    size: unit * 0.11,
                    tracking: unit * 0.008,
                    max_width: w * 0.75,
                    color: spec.paper,
                },
                Label {
                    bold: false,
                    text: product,
                    center_x: w * 0.55,
                    baseline: h * 0.29,
                    size: unit * 0.048,
                    tracking: unit * 0.006,
                    max_width: w * 0.72,
                    color: spec.paper,
                },
            ]
        }
        TemplateRole::Lid => {
            fill_rect(&mut img, 0, 0, width as i32, height as i32, spec.paper, 0.78);
            fill_circle(&mut img, w * 0.50, h * 0.50, unit * 0.34, spec.accent, 0.76);
            fill_circle(
                &mut img,
                w * 0.50,
                h * 0.50,
                unit * 0.24,
                spec.primary,
                0.80,
            );
            vec![Label {
                bold: true,
                text: brand,
                center_x: w * 0.5,
                baseline: h * 0.54,
                size: unit * 0.11,
                tracking: unit * 0.01,
                max_width: w * 0.72,
                color: spec.paper,
            }]
        }
    };
    (img, labels)
}

fn role_for_face(face: usize) -> TemplateRole {
    match face {
        1 | 3 => TemplateRole::Side,
        4 | 5 => TemplateRole::Lid,
        _ => TemplateRole::Front,
    }
}

fn aspect_for_face(scene: &Studio, face: usize) -> f32 {
    let size = scene.face_size(face);
    (size.x / size.y.max(0.001)).max(0.05)
}

pub fn apply_template(
    scene: &mut Studio,
    template_index: usize,
    active_face: usize,
    full_carton: bool,
    brand: &str,
    product: &str,
) -> Option<&'static str> {
    let spec = TEMPLATES.get(template_index)?;
    if !full_carton && !scene.construction.has_face(active_face) {
        return None;
    }
    if !full_carton && scene.shares_face_artwork(active_face) {
        scene.coverage = ArtworkCoverage::Separate;
    }
    let faces: &[usize] = if full_carton { &[0, 1, 2, 3, 4, 5] } else { &[active_face] };
    for &face in faces {
        if !scene.construction.has_face(face) {
            continue;
        }
        let recipe = TemplateLayers::new(spec, aspect_for_face(scene, face), brand, product);
        let image = recipe.render(face).ok()?;
        scene.layers[face] = Layer {
            template: Some(recipe),
            image: Some(Arc::new(image)),
            ..Default::default()
        };
    }
    if full_carton {
        scene.coverage = ArtworkCoverage::Separate;
    }
    Some(spec.name)
}

pub fn preview_image(template_index: usize, max_side: u32) -> Option<RgbaImage> {
    let spec = TEMPLATES.get(template_index)?;
    let (mut image, labels) = compose_face(
        spec,
        0.68,
        TemplateRole::Front,
        spec.fallback_brand,
        spec.fallback_product,
        max_side,
    );
    for label in labels {
        label.paint(&mut image);
    }
    Some(image)
}
