use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use image::{Rgba, RgbaImage, imageops};
use std::sync::Arc;

use crate::{Layer, Studio};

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

fn fonts() -> Option<(FontRef<'static>, FontRef<'static>)> {
    Some((
        FontRef::try_from_slice(FONT_BOLD).ok()?,
        FontRef::try_from_slice(FONT_REGULAR).ok()?,
    ))
}

fn clean_label(input: &str, fallback: &str, max_chars: usize) -> String {
    let value = input.trim();
    let value = if value.is_empty() || !value.is_ascii() { fallback } else { value };
    value
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '&' | '-' | '+' | '.'))
        .take(max_chars)
        .collect::<String>()
        .to_uppercase()
}

fn measure(font: &FontRef<'_>, size: f32, text: &str, tracking: f32) -> f32 {
    let scaled = font.as_scaled(PxScale::from(size));
    let mut width = 0.;
    for c in text.chars() {
        width += scaled.h_advance(font.glyph_id(c)) + tracking;
    }
    (width - tracking).max(0.)
}

#[allow(clippy::too_many_arguments)]
fn draw_text(
    img: &mut RgbaImage,
    font: &FontRef<'_>,
    text: &str,
    center_x: f32,
    baseline: f32,
    size: f32,
    tracking: f32,
    max_width: f32,
    color: [u8; 3],
) {
    if text.is_empty() {
        return;
    }
    let mut size = size;
    for _ in 0..8 {
        if measure(font, size, text, tracking) <= max_width || size < 8. {
            break;
        }
        size *= 0.9;
    }
    let scaled = font.as_scaled(PxScale::from(size));
    let mut x = center_x - measure(font, size, text, tracking) * 0.5;
    for c in text.chars() {
        let id = font.glyph_id(c);
        let glyph = id.with_scale_and_position(PxScale::from(size), point(x, baseline));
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
        x += scaled.h_advance(id) + tracking;
    }
}

fn draw_centered_pair(
    img: &mut RgbaImage,
    brand: &str,
    product: &str,
    center_y: f32,
    color: [u8; 3],
    accent: [u8; 3],
) {
    let Some((bold, regular)) = fonts() else { return };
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
    draw_text(img, &bold, brand, w * 0.5, center_y + unit * 0.05, unit * 0.105, unit * 0.012, w * 0.82, color);
    draw_text(img, &regular, product, w * 0.5, center_y + unit * 0.18, unit * 0.04, unit * 0.008, w * 0.78, color);
}

pub fn compose_face(
    spec: &TemplateSpec,
    aspect: f32,
    role: TemplateRole,
    brand_input: &str,
    product_input: &str,
    max_side: u32,
) -> RgbaImage {
    let (width, height) = dimensions_for_aspect(aspect, max_side);
    let photo = decode_photo(spec);
    let mut img = cover_resize(&photo, width, height);
    let w = width as f32;
    let h = height as f32;
    let unit = w.min(h);
    let brand = clean_label(brand_input, spec.fallback_brand, 14);
    let product = clean_label(product_input, spec.fallback_product, 24);

    match role {
        TemplateRole::Front => match spec.style {
            TemplateStyle::BoldBand => {
                shade_bottom(&mut img, 0.42, spec.primary, 0.55);
                let band = h * 0.57;
                fill_rect(&mut img, 0, band as i32, width as i32, height as i32, spec.primary, 0.91);
                fill_rect(&mut img, 0, band as i32, width as i32, (band + unit * 0.015) as i32, spec.accent, 0.95);
                fill_circle(&mut img, w * 0.82, band, unit * 0.13, spec.accent, 0.88);
                fill_circle(&mut img, w * 0.82, band, unit * 0.085, spec.primary, 0.48);
                draw_centered_pair(&mut img, &brand, &product, h * 0.72, spec.paper, spec.accent);
            }
            TemplateStyle::Editorial => {
                let band = h * 0.48;
                fill_rect(&mut img, 0, band as i32, width as i32, height as i32, spec.paper, 0.98);
                fill_rect(&mut img, 0, band as i32, (w * 0.075) as i32, height as i32, spec.primary, 0.96);
                fill_circle(&mut img, w * 0.83, band, unit * 0.15, spec.accent, 0.82);
                draw_centered_pair(&mut img, &brand, &product, h * 0.69, spec.primary, spec.accent);
            }
            TemplateStyle::Minimal => {
                shade_bottom(&mut img, 0.35, spec.primary, 0.38);
                let y0 = h * 0.56;
                let y1 = h * 0.86;
                fill_rect(&mut img, (w * 0.06) as i32, y0 as i32, (w * 0.94) as i32, y1 as i32, spec.paper, 0.84);
                fill_rect(&mut img, (w * 0.06) as i32, y0 as i32, (w * 0.075) as i32, y1 as i32, spec.accent, 0.96);
                draw_centered_pair(&mut img, &brand, &product, h * 0.70, spec.primary, spec.accent);
            }
            TemplateStyle::Nature => {
                shade_bottom(&mut img, 0.28, spec.primary, 0.55);
                fill_circle(&mut img, w * 0.18, h * 0.18, unit * 0.11, spec.accent, 0.32);
                fill_circle(&mut img, w * 0.84, h * 0.28, unit * 0.07, spec.paper, 0.22);
                let band = h * 0.62;
                fill_rect(&mut img, 0, band as i32, width as i32, height as i32, spec.primary, 0.72);
                fill_rect(&mut img, 0, band as i32, width as i32, (band + unit * 0.012) as i32, spec.accent, 0.92);
                draw_centered_pair(&mut img, &brand, &product, h * 0.76, spec.paper, spec.accent);
            }
        },
        TemplateRole::Side => {
            fill_rect(&mut img, 0, 0, width as i32, height as i32, spec.primary, 0.72);
            fill_rect(&mut img, 0, 0, (w * 0.13).max(4.) as i32, height as i32, spec.accent, 0.95);
            fill_rect(&mut img, (w * 0.78) as i32, 0, width as i32, height as i32, spec.primary, 0.34);
            if let Some((bold, regular)) = fonts() {
                draw_text(&mut img, &bold, &brand, w * 0.55, h * 0.18, unit * 0.11, unit * 0.008, w * 0.75, spec.paper);
                draw_text(&mut img, &regular, &product, w * 0.55, h * 0.29, unit * 0.048, unit * 0.006, w * 0.72, spec.paper);
            }
            fill_rect(&mut img, (w * 0.30) as i32, (h * 0.84) as i32, (w * 0.70) as i32, (h * 0.84 + unit * 0.015) as i32, spec.accent, 0.9);
        }
        TemplateRole::Lid => {
            fill_rect(&mut img, 0, 0, width as i32, height as i32, spec.paper, 0.78);
            fill_circle(&mut img, w * 0.50, h * 0.50, unit * 0.34, spec.accent, 0.76);
            fill_circle(&mut img, w * 0.50, h * 0.50, unit * 0.24, spec.primary, 0.80);
            if let Some((bold, _)) = fonts() {
                draw_text(&mut img, &bold, &brand, w * 0.5, h * 0.54, unit * 0.11, unit * 0.01, w * 0.72, spec.paper);
            }
        }
    }
    img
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
    if !full_carton && active_face == 1 && scene.wrap {
        scene.wrap = false;
    }
    let faces: &[usize] = if full_carton { &[0, 1, 2, 3, 4] } else { &[active_face] };
    for &face in faces {
        if face >= 6 {
            continue;
        }
        let image = compose_face(
            spec,
            aspect_for_face(scene, face),
            role_for_face(face),
            brand,
            product,
            1600,
        );
        scene.layers[face] = Layer {
            image: Some(Arc::new(image)),
            ..Default::default()
        };
    }
    if full_carton {
        scene.wrap = false;
    }
    Some(spec.name)
}

pub fn preview_image(template_index: usize, max_side: u32) -> Option<RgbaImage> {
    let spec = TEMPLATES.get(template_index)?;
    Some(compose_face(
        spec,
        0.68,
        TemplateRole::Front,
        spec.fallback_brand,
        spec.fallback_product,
        max_side,
    ))
}
