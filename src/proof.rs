use crate::{
    JobSnapshot, ReviewPlan,
    i18n::{face_name, tr},
    preflight,
    template::proof_label,
};
use image::{ImageFormat, Rgba, RgbaImage, imageops};
use lopdf::{Document, Object, Stream, dictionary};
use std::io::Cursor;

pub(crate) type Files = Vec<(String, Vec<u8>)>;

fn png(img: RgbaImage) -> Result<Vec<u8>, String> {
    let mut bytes = Cursor::new(Vec::new());
    img.write_to(&mut bytes, ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(bytes.into_inner())
}

// Lossless RGB pages preserve the same shaped lettering on machines without our fonts.
pub(crate) fn pdf(
    job: &JobSnapshot,
    pages: impl IntoIterator<Item = RgbaImage>,
    px_per_mm: f64,
) -> Result<Vec<u8>, String> {
    let mut doc = Document::with_version("1.5");
    let parent = doc.new_object_id();
    let mut kids = Vec::new();
    for page in pages {
        let (w, h) = page.dimensions();
        let pt = 72. / 25.4 / px_per_mm;
        let (pw, ph) = (w as f64 * pt, h as f64 * pt);
        let mut image = Stream::new(
            dictionary! {
                "Type"=>"XObject","Subtype"=>"Image","Width"=>w,"Height"=>h,
                "BitsPerComponent"=>8,"ColorSpace"=>"DeviceRGB"
            },
            image::DynamicImage::ImageRgba8(page).into_rgb8().into_raw(),
        );
        image.compress().map_err(|e| e.to_string())?;
        let id = doc.add_object(image);
        let contents = doc.add_object(Stream::new(
            dictionary! {},
            format!("q {pw:.5} 0 0 {ph:.5} 0 0 cm /Sheet Do Q").into_bytes(),
        ));
        let page_id = doc.add_object(dictionary! {
            "Type"=>"Page","Parent"=>parent,"MediaBox"=>vec![0.into(),0.into(),pw.into(),ph.into()],
            "Resources"=>dictionary!{"XObject"=>dictionary!{"Sheet"=>id}},"Contents"=>contents
        });
        kids.push(Object::Reference(page_id));
    }
    doc.objects.insert(
        parent,
        Object::Dictionary(dictionary! {"Type"=>"Pages","Count"=>kids.len() as i64,"Kids"=>kids}),
    );
    let root = doc.add_object(dictionary! {"Type"=>"Catalog","Pages"=>parent});
    let info=doc.add_object(dictionary!{"Title"=>Object::string_literal(format!("{} / {}",job.details().sku,job.details().revision))});
    doc.trailer.set("Root", root);
    doc.trailer.set("Info", info);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes)
}

impl JobSnapshot {
    pub(crate) fn identity(&self) -> String {
        let d = self.details();
        format!(
            "{}  |  {}  |  {}  |  {}",
            d.name,
            d.sku,
            self.variant(),
            d.revision
        )
    }

    pub fn proof_files(&self) -> Result<Files, String> {
        proof_files(self, &preflight(self))
    }
}

fn faces(job: &JobSnapshot) -> RgbaImage {
    let mut scene = job.scene().clone();
    scene.fold = 1.;
    scene.zoom = 1.;
    scene.background = Some([255; 3]);
    scene.shadow = false;
    let count = (0..6).filter(|&i| scene.construction.has_face(i)).count() as u32;
    let cols = count.div_ceil(2);
    let mut sheet = RgbaImage::from_pixel(cols * 512, 1120, Rgba([255; 4]));
    for (i, (yaw, pitch)) in [
        (0., 0.),
        (90., 0.),
        (180., 0.),
        (-90., 0.),
        (0., 90.),
        (0., -90.),
    ]
    .into_iter()
    .enumerate()
    {
        if !scene.construction.has_face(i) {
            continue;
        }
        (scene.yaw, scene.pitch) = (yaw, pitch);
        let (x, y) = (i as u32 % cols * 512, i as u32 / cols * 560);
        imageops::overlay(&mut sheet, &scene.render(512), x.into(), y.into());
        proof_label(
            &mut sheet,
            face_name(job.details().language, i),
            x as f32 + 256.,
            y as f32 + 535.,
            32.,
            480.,
        );
    }
    sheet
}

fn flat(job: &JobSnapshot) -> Result<Vec<u8>, String> {
    let scene = job.scene();
    let size = scene.net_size();
    let margin = (scene.bleed as f32 + 5.).max(20.);
    let width = (size.x + margin * 2.).max(210.);
    let height = size.y + 100.;
    // Bound raster memory without changing the physical PDF scale.
    let k = ((3600. / width.max(height)).min(6.) * 100.).floor() / 100.;
    if !(k > 0. && width <= 5000. && height <= 5000.) {
        return Err("Proof exceeds the PDF page limit.".into());
    }
    let (w, h) = ((width * k).round() as u32, (height * k).round() as u32);
    let mut page = RgbaImage::from_pixel(w, h, Rgba([255; 4]));
    let cx = w as f32 / 2.;
    let lang = job.details().language;
    let origin = eframe::egui::vec2(cx, h as f32 / 2.) - size * (0.5 * k);
    let label_width = w as f32 - 10. * k;
    proof_label(&mut page, &job.identity(), cx, 11. * k, 6. * k, label_width);
    proof_label(
        &mut page,
        tr(lang, "Visual proof only | 1:1 | Not for cutting"),
        cx,
        22. * k,
        5. * k,
        label_width,
    );
    // Panel adjacency, not shared artwork, determines which edges are folds.
    for id in 0..6 {
        if !scene.construction.has_face(id) {
            continue;
        }
        let p = origin + scene.net_offset(id) * k;
        let sz = scene.face_size(id) * k;
        let (x0, y0, x1, y1) = (
            p.x.round() as u32,
            p.y.round() as u32,
            (p.x + sz.x).round() as u32,
            (p.y + sz.y).round() as u32,
        );
        for y in y0..y1 {
            for x in x0..x1 {
                let [r, g, b] = scene.paper(
                    id,
                    (x as f32 + 0.5 - p.x) / sz.x,
                    (y as f32 + 0.5 - p.y) / sz.y,
                );
                page[(x, y)] = Rgba([r, g, b, 255]);
            }
        }
    }
    for id in 0..6 {
        if !scene.construction.has_face(id) {
            continue;
        }
        let p = origin + scene.net_offset(id) * k;
        let q = p + scene.face_size(id) * k;
        let (x, y, r, b) = (
            p.x.round() as i32,
            p.y.round() as i32,
            q.x.round() as i32,
            q.y.round() as i32,
        );
        let folds = match id {
            0 => [
                true,
                true,
                scene.construction.has_face(4),
                scene.construction.has_face(5),
            ],
            1 => [true, true, false, false],
            2 => [true, false, false, false],
            3 => [false, true, false, false],
            4 => [false, false, false, true],
            _ => [false, false, true, false],
        };
        for (i, (start, end, axis, sign)) in
            [(y, b, x, -1), (y, b, r, 1), (x, r, y, -1), (x, r, b, 1)]
                .into_iter()
                .enumerate()
        {
            for t in start..end {
                let mut mark = |a: i32, c| {
                    let (u, v) = if i < 2 { (a, t) } else { (t, a) };
                    page[(u as u32, v as u32)] = Rgba(c);
                };
                mark(
                    axis,
                    if folds[i] {
                        [0, 110, 190, 255]
                    } else {
                        [195, 35, 35, 255]
                    },
                );
                if !folds[i] && scene.bleed > 0. && t % 12 < 6 {
                    mark(
                        axis + sign * (scene.bleed as f32 * k).round() as i32,
                        [170, 20, 150, 255],
                    );
                }
            }
        }
    }
    let footer = format!(
        "{} {} mm",
        tr(lang, "Red: trim | Blue: fold | Dashed: requested bleed"),
        scene.bleed
    );
    proof_label(
        &mut page,
        &footer,
        cx,
        h as f32 - 23. * k,
        5. * k,
        label_width,
    );
    let y = h - (14. * k) as u32;
    for x in 0..(100. * k).round() as u32 {
        page[((cx - 50. * k).round() as u32 + x, y)] = Rgba([0, 0, 0, 255]);
    }
    proof_label(
        &mut page,
        "100 mm",
        cx,
        h as f32 - 6. * k,
        5. * k,
        label_width,
    );
    pdf(job, [page], k as f64)
}

pub(crate) fn proof_files(job: &JobSnapshot, plan: &ReviewPlan) -> Result<Files, String> {
    let mut scene = job.scene().clone();
    scene.fold = 1.;
    let mut files = vec![
        (
            "preview/hero.png".into(),
            scene.png(2048).map_err(|e| e.to_string())?,
        ),
        ("preview/faces.png".into(), png(faces(job))?),
        ("proof/artwork-proof.pdf".into(), flat(job)?),
    ];
    let strip = scene.fold_contact_sheet(512);
    let mut labelled = RgbaImage::from_pixel(strip.width(), strip.height() + 64, Rgba([255; 4]));
    imageops::overlay(&mut labelled, &strip, 0, 0);
    proof_label(
        &mut labelled,
        tr(job.details().language, "Approximate folding sequence"),
        strip.width() as f32 / 2.,
        552.,
        32.,
        1900.,
    );
    files.push(("preview/folding-strip.png".into(), png(labelled)?));
    if let Some(die) = &plan.tooling {
        files.extend([
            ("structure/native.pdf".into(), die.pdf()),
            ("structure/native.svg".into(), die.svg().into_bytes()),
            ("structure/native.dxf".into(), die.dxf().into_bytes()),
        ]);
    }
    Ok(files)
}
