use image::{RgbaImage, imageops};

use crate::DiecutReference;

pub const BAKE_PIXELS_PER_MM: f64 = 6.;

#[derive(Clone, Debug, PartialEq)]
pub struct ReverseTuckStructure {
    pub body_x: f64,
    pub body_y: f64,
    pub body_width: f64,
    pub body_height: f64,
    pub glue_width: f64,
    pub panel_widths: [f64; 4],
    /// Index of the panel carrying the lower main tuck flap, normally the front.
    pub front_panel: usize,
    pub glue_left: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlapRegion {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArtworkSheetStructure {
    pub body_x: f64,
    pub body_y: f64,
    pub body_width: f64,
    pub body_height: f64,
    pub glue_width: f64,
    pub panel_widths: [f64; 4],
    pub top_flap: FlapRegion,
    pub bottom_flap: FlapRegion,
}

#[derive(Clone, Debug)]
pub struct ReverseTuckBake {
    pub dimensions: [f64; 3],
    pub faces: Vec<(usize, RgbaImage)>,
    pub structure: ReverseTuckStructure,
    pub sheet: ArtworkSheetStructure,
}

fn bbox(points: &[[f64; 2]]) -> Option<([f64; 2], [f64; 2])> {
    let mut min = [f64::INFINITY, f64::INFINITY];
    let mut max = [f64::NEG_INFINITY, f64::NEG_INFINITY];
    for point in points {
        min[0] = min[0].min(point[0]);
        min[1] = min[1].min(point[1]);
        max[0] = max[0].max(point[0]);
        max[1] = max[1].max(point[1]);
    }
    (min[0].is_finite() && max[0].is_finite()).then_some((min, max))
}

/// Analyze the common glue-left/glue-right reverse-tuck-end layout used by
/// many online dieline generators. This is structural inference, not a claim
/// that every arbitrary diecut can be reconstructed automatically.
pub fn analyze_reverse_tuck(reference: &DiecutReference) -> Result<ReverseTuckStructure, String> {
    let contour = reference
        .paths
        .iter()
        .filter(|path| path.closed)
        .filter_map(|path| {
            let (min, max) = bbox(&path.points)?;
            let area = (max[0] - min[0]) * (max[1] - min[1]);
            Some((area, path, min, max))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .ok_or("The diecut does not contain a closed outer cutting contour.")?;
    let (_, contour_path, cut_min, cut_max) = contour;

    #[derive(Clone, Copy)]
    struct Vertical {
        x: f64,
        y0: f64,
        y1: f64,
        len: f64,
    }

    let mut verticals = Vec::new();
    for path in &reference.paths {
        if path.points.len() != 2 {
            continue;
        }
        let [a, b] = [path.points[0], path.points[1]];
        let dx = (b[0] - a[0]).abs();
        let dy = (b[1] - a[1]).abs();
        if dx <= 0.15 && dy > 20. {
            verticals.push(Vertical {
                x: (a[0] + b[0]) * 0.5,
                y0: a[1].min(b[1]),
                y1: a[1].max(b[1]),
                len: dy,
            });
        }
    }
    verticals.sort_by(|a, b| a.x.total_cmp(&b.x));
    if verticals.len() < 4 {
        return Err(
            "Could not find the four long vertical fold lines of a reverse-tuck body.".into(),
        );
    }

    // Choose the four vertical lines with the largest common overlap. This
    // ignores short flap score lines while retaining the four tube folds.
    let mut best: Option<(f64, f64, f64, [Vertical; 4])> = None;
    for a in 0..verticals.len() {
        for b in a + 1..verticals.len() {
            for c in b + 1..verticals.len() {
                for d in c + 1..verticals.len() {
                    let group = [verticals[a], verticals[b], verticals[c], verticals[d]];
                    let y0 = group.iter().map(|v| v.y0).fold(f64::NEG_INFINITY, f64::max);
                    let y1 = group.iter().map(|v| v.y1).fold(f64::INFINITY, f64::min);
                    let overlap = y1 - y0;
                    if overlap <= 20. {
                        continue;
                    }
                    let span = group[3].x - group[0].x;
                    let short_penalty =
                        group.iter().map(|v| (v.len - overlap).abs()).sum::<f64>() * 0.01;
                    let score = overlap + span * 0.001 - short_penalty;
                    if best
                        .as_ref()
                        .is_none_or(|(best_score, _, _, _)| score > *best_score)
                    {
                        best = Some((score, y0, y1, group));
                    }
                }
            }
        }
    }
    let Some((_, body_y, body_y1, folds)) = best else {
        return Err("The vertical fold lines do not share a common carton body height.".into());
    };
    let body_height = body_y1 - body_y;
    if !(10.0..=1200.0).contains(&body_height) {
        return Err("The detected reverse-tuck body height is outside the supported range.".into());
    }

    let left_margin = folds[0].x - cut_min[0];
    let right_remainder = cut_max[0] - folds[3].x;
    if left_margin < 4. && right_remainder < 4. {
        return Err("Could not find the glue flap beside the reverse-tuck body.".into());
    }
    let glue_left = left_margin < right_remainder * 0.55;
    let (edges, glue_width) = if glue_left {
        (
            [folds[0].x, folds[1].x, folds[2].x, folds[3].x, cut_max[0]],
            left_margin,
        )
    } else {
        (
            [cut_min[0], folds[0].x, folds[1].x, folds[2].x, folds[3].x],
            right_remainder,
        )
    };
    let panel_widths = [
        edges[1] - edges[0],
        edges[2] - edges[1],
        edges[3] - edges[2],
        edges[4] - edges[3],
    ];
    if !(4.0..=80.0).contains(&glue_width)
        || panel_widths
            .iter()
            .any(|width| !(10.0..=800.0).contains(width))
        || panel_widths[0] < panel_widths[1] * 0.55
        || panel_widths[2] < panel_widths[1] * 0.55
    {
        return Err("The detected reverse-tuck panel proportions are inconsistent.".into());
    }

    // In a reverse-tuck layout the front normally carries the deeper lower
    // tuck flap. Measure contour protrusion inside the central part of each
    // body panel instead of relying on vendor-specific colors.
    let mut bottom_depths = [0.; 4];
    let mut top_depths = [0.; 4];
    for (index, _) in panel_widths.iter().enumerate() {
        let x0 = edges[index];
        let width = panel_widths[index];
        let inner0 = x0 + width * 0.22;
        let inner1 = x0 + width * 0.78;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        // Densify long polygon segments. Vector contours normally store only
        // segment endpoints, so a long horizontal tuck edge would otherwise
        // contribute no samples inside the panel centre.
        for index in 0..contour_path.points.len() {
            let a = contour_path.points[index];
            let b = contour_path.points[(index + 1) % contour_path.points.len()];
            let length = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
            let steps = (length.ceil() as usize).max(1);
            for step in 0..=steps {
                let t = step as f64 / steps as f64;
                let x = a[0] + (b[0] - a[0]) * t;
                let y = a[1] + (b[1] - a[1]) * t;
                if x >= inner0 && x <= inner1 {
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                }
            }
        }
        if min_y.is_finite() {
            top_depths[index] = (body_y - min_y).max(0.);
            bottom_depths[index] = (max_y - body_y1).max(0.);
        }
    }
    let front_panel = bottom_depths
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|(index, _)| index)
        .unwrap_or(2);
    if bottom_depths[front_panel] < 8. && top_depths.iter().copied().fold(0., f64::max) < 8. {
        return Err(format!(
            "Could not identify the reverse-tuck closure flaps (top {top_depths:?}, bottom {bottom_depths:?}, body {body_y:.1}..{body_y1:.1}, edges {edges:?})."
        ));
    }

    let body_width = edges[4] - edges[0];
    Ok(ReverseTuckStructure {
        body_x: edges[0],
        body_y,
        body_width,
        body_height,
        glue_width,
        panel_widths,
        front_panel,
        glue_left,
    })
}

fn median(values: &mut [f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    Some(values[values.len() / 2])
}

fn flap_vertical_extent(
    row_segments: &[Vec<(usize, usize)>],
    center: f64,
    from: usize,
    to: usize,
) -> Option<(usize, usize)> {
    let center = center.round() as usize;
    let mut first = None;
    let mut last = None;
    for (y, segments) in row_segments.iter().enumerate().take(to + 1).skip(from) {
        if segments
            .iter()
            .any(|(left, right)| center >= *left && center <= *right && right - left > 30)
        {
            first.get_or_insert(y);
            last = Some(y);
        }
    }
    first.zip(last)
}

/// Detect the panel grid of a full flattened reverse-tuck artwork sheet. This
/// expects artwork that reaches the panel edges; sparse artwork on a white
/// canvas cannot provide enough evidence and will need manual registration.
pub fn analyze_artwork_sheet(image: &RgbaImage) -> Result<ArtworkSheetStructure, String> {
    let (width, height) = image.dimensions();
    if width < 100 || height < 100 {
        return Err("The artwork sheet is too small to analyze.".into());
    }

    // Estimate the background from the four corners instead of assuming pure
    // white. This works for exported JPEG/PNG sheets with white or transparent
    // surroundings.
    let mut background = [0u32; 4];
    let mut samples = 0u32;
    for (x0, y0) in [
        (0, 0),
        (width.saturating_sub(8), 0),
        (0, height.saturating_sub(8)),
        (width.saturating_sub(8), height.saturating_sub(8)),
    ] {
        for y in y0..(y0 + 8).min(height) {
            for x in x0..(x0 + 8).min(width) {
                let p = image.get_pixel(x, y).0;
                for (i, value) in background.iter_mut().enumerate() {
                    *value += p[i] as u32;
                }
                samples += 1;
            }
        }
    }
    let background = background.map(|v| (v / samples.max(1)) as i32);

    let mut row_count = vec![0usize; height as usize];
    let mut row_min = vec![usize::MAX; height as usize];
    let mut row_max = vec![0usize; height as usize];
    let mut row_segments = vec![Vec::<(usize, usize)>::new(); height as usize];
    for y in 0..height {
        let mut segment_start = None;
        for x in 0..width {
            let p = image.get_pixel(x, y).0;
            let colored = (0..3)
                .map(|i| (p[i] as i32 - background[i]).abs())
                .max()
                .unwrap_or(0)
                > 18;
            let alpha_change = (p[3] as i32 - background[3]).abs() > 18;
            if colored || alpha_change {
                let row = y as usize;
                row_count[row] += 1;
                row_min[row] = row_min[row].min(x as usize);
                row_max[row] = row_max[row].max(x as usize);
                if segment_start.is_none() {
                    segment_start = Some(x as usize);
                }
            } else if let Some(first) = segment_start.take() {
                row_segments[y as usize].push((first, x as usize - 1));
            }
        }
        if let Some(first) = segment_start {
            row_segments[y as usize].push((first, width as usize - 1));
        }
    }
    let max_count = row_count.iter().copied().max().unwrap_or(0);
    if max_count < width as usize / 8 {
        return Err(
            "The artwork sheet does not contain a clear full-width reverse-tuck body.".into(),
        );
    }

    // The rectangular body is the only row range spanning almost the complete
    // layout width. Counting ink pixels is not sufficient because pale text
    // and white regulatory boxes create holes inside otherwise solid artwork.
    let max_span = (0..height as usize)
        .filter(|y| row_min[*y] != usize::MAX)
        .map(|y| row_max[y] - row_min[y] + 1)
        .max()
        .unwrap_or(0);
    let span_threshold = max_span.saturating_sub(4);
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut start = None;
    for index in 0..height as usize {
        let span = if row_min[index] != usize::MAX {
            row_max[index] - row_min[index] + 1
        } else {
            0
        };
        if span >= span_threshold && start.is_none() {
            start = Some(index);
        } else if span < span_threshold
            && let Some(first) = start.take()
        {
            runs.push((first, index - 1));
        }
    }
    if let Some(first) = start {
        runs.push((first, height as usize - 1));
    }
    let Some((body_y0, body_y1)) = runs.into_iter().max_by_key(|(a, b)| b - a) else {
        return Err("Could not locate the horizontal body band in the artwork sheet.".into());
    };
    let body_height = (body_y1 - body_y0 + 1) as f64;
    if body_height < 40. {
        return Err("The detected artwork body band is too short.".into());
    }

    let sample0 = body_y0 + ((body_y1 - body_y0) as f64 * 0.2) as usize;
    let sample1 = body_y0 + ((body_y1 - body_y0) as f64 * 0.8) as usize;
    let mut body_x0 = usize::MAX;
    let mut body_x1 = 0usize;
    for y in sample0..=sample1 {
        if row_count[y] > 0 {
            body_x0 = body_x0.min(row_min[y]);
            body_x1 = body_x1.max(row_max[y]);
        }
    }
    if body_x0 == usize::MAX || body_x1 <= body_x0 + 80 {
        return Err("Could not locate the horizontal extents of the artwork body.".into());
    }
    let body_width = (body_x1 - body_x0 + 1) as f64;

    let flap_extents = |from: usize, to: usize| -> Option<(f64, f64, f64)> {
        let mut widths = Vec::new();
        let mut lefts = Vec::new();
        let mut rights = Vec::new();
        for segments in row_segments.iter().take(to + 1).skip(from) {
            if let Some((left, right)) = segments.iter().max_by_key(|(left, right)| right - left)
                && right - left > 20
            {
                widths.push((right - left + 1) as f64);
                lefts.push(*left as f64);
                rights.push(*right as f64);
            }
        }
        let reference_width = median(&mut widths)?;
        if reference_width < 30. {
            return None;
        }
        let mut selected_widths = Vec::new();
        let mut selected_lefts = Vec::new();
        let mut selected_rights = Vec::new();
        for ((width, left), right) in widths.iter().zip(lefts.iter()).zip(rights.iter()) {
            if (*width - reference_width).abs() <= reference_width * 0.12 {
                selected_widths.push(*width);
                selected_lefts.push(*left);
                selected_rights.push(*right);
            }
        }
        Some((
            median(&mut selected_widths)?,
            median(&mut selected_lefts)?,
            median(&mut selected_rights)?,
        ))
    };

    let top = flap_extents(0, body_y0.saturating_sub(2));
    let bottom = flap_extents((body_y1 + 2).min(height as usize - 1), height as usize - 1);
    let Some((top_width, top_left, top_right)) = top else {
        return Err("Could not locate the upper reverse-tuck closure in the artwork sheet.".into());
    };
    let Some((bottom_width, bottom_left, bottom_right)) = bottom else {
        return Err("Could not locate the lower reverse-tuck closure in the artwork sheet.".into());
    };
    let broad_width = (top_width + bottom_width) * 0.5;
    let top_center = (top_left + top_right) * 0.5;
    let bottom_center = (bottom_left + bottom_right) * 0.5;
    let side_width = bottom_center - top_center - broad_width;
    let glue_width = body_width - 2. * broad_width - 2. * side_width;
    if broad_width < 30. || side_width < 20. || glue_width < 2. {
        return Err(format!(
            "The artwork proportions do not form a recognizable reverse-tuck panel grid (body {body_width:.1} x {body_height:.1} at y {body_y0}..{body_y1}, broad {broad_width:.1}, side {side_width:.1}, glue {glue_width:.1}, top {top_left:.1}..{top_right:.1}, bottom {bottom_left:.1}..{bottom_right:.1})."
        ));
    }

    let body_end_y = body_y1;
    let top_center = (top_left + top_right) * 0.5;
    let bottom_center = (bottom_left + bottom_right) * 0.5;
    let Some((top_first, _)) =
        flap_vertical_extent(&row_segments, top_center, 0, body_y0.saturating_sub(2))
    else {
        return Err("Could not measure the upper reverse-tuck closure height.".into());
    };
    let Some((_, bottom_last)) = flap_vertical_extent(
        &row_segments,
        bottom_center,
        (body_end_y + 2).min(height as usize - 1),
        height as usize - 1,
    ) else {
        return Err("Could not measure the lower reverse-tuck closure height.".into());
    };
    let inset_x = (broad_width * 0.025).clamp(8., 16.);
    let inset_y = 12.;
    let top_flap = FlapRegion {
        x: top_left + inset_x,
        y: top_first as f64 + inset_y,
        width: (top_right - top_left + 1.) - inset_x * 2.,
        height: body_y0 as f64 - (top_first as f64 + inset_y) - 1.,
    };
    let bottom_flap = FlapRegion {
        x: bottom_left + inset_x,
        y: body_end_y as f64 + 2.,
        width: (bottom_right - bottom_left + 1.) - inset_x * 2.,
        height: bottom_last as f64 - (body_end_y as f64 + 2.) - inset_y,
    };
    if top_flap.width < 20.
        || top_flap.height < 20.
        || bottom_flap.width < 20.
        || bottom_flap.height < 20.
    {
        return Err("The reverse-tuck closure artwork is too small to map safely.".into());
    }

    Ok(ArtworkSheetStructure {
        body_x: body_x0 as f64,
        body_y: body_y0 as f64,
        body_width,
        body_height,
        glue_width,
        panel_widths: [broad_width, side_width, broad_width, side_width],
        top_flap,
        bottom_flap,
    })
}

fn resized_region(
    image: &RgbaImage,
    region: &FlapRegion,
    width: u32,
    height: u32,
) -> Result<RgbaImage, String> {
    let x0 = region.x.round() as i32;
    let y0 = region.y.round() as i32;
    let region_width = region.width.round() as i32;
    let region_height = region.height.round() as i32;
    if x0 < 0
        || y0 < 0
        || region_width < 2
        || region_height < 2
        || x0 + region_width > image.width() as i32
        || y0 + region_height > image.height() as i32
    {
        return Err("A detected reverse-tuck closure extends outside the artwork image.".into());
    }
    let view = imageops::crop_imm(
        image,
        x0 as u32,
        y0 as u32,
        region_width as u32,
        region_height as u32,
    )
    .to_image();
    Ok(imageops::resize(
        &view,
        width.max(1),
        height.max(1),
        imageops::FilterType::Lanczos3,
    ))
}

/// Crop and resample the four body panels from a flattened reverse-tuck
/// artwork sheet, then map them onto the physical panel sizes detected in the
/// vector diecut. This intentionally warps each panel independently; it is a
/// structural remapping tool, not a logo-preserving resize operation.
pub fn bake_reverse_tuck_artwork(
    reference: &DiecutReference,
    image: &RgbaImage,
) -> Result<ReverseTuckBake, String> {
    let structure = analyze_reverse_tuck(reference)?;
    if structure.front_panel != 2 {
        return Err("This reverse-tuck orientation is not supported yet; use the common upper-back/lower-front layout.".into());
    }
    let sheet = analyze_artwork_sheet(image)?;
    let ppm = BAKE_PIXELS_PER_MM;
    let output_height = ((structure.body_height * ppm).round() as u32).max(1);
    let mut faces = Vec::new();
    // The standard left-to-right order is back, right, front, left. MockupCraft
    // uses face ids front=0, right=1, back=2, left=3.
    let face_for_panel = [2, 1, 0, 3];
    let mut source_edges = Vec::with_capacity(5);
    let mut source_x = if structure.glue_left {
        sheet.body_x + sheet.glue_width
    } else {
        sheet.body_x
    };
    source_edges.push(source_x.round() as i32);
    for width in sheet.panel_widths {
        source_x += width;
        source_edges.push(source_x.round() as i32);
    }
    for (index, face) in face_for_panel.into_iter().enumerate() {
        let x0 = source_edges[index];
        let width = source_edges[index + 1] - x0;
        let y0 = sheet.body_y.round() as i32;
        let height = sheet.body_height.round() as i32;
        if x0 < 0
            || y0 < 0
            || width < 2
            || height < 2
            || x0 + width > image.width() as i32
            || y0 + height > image.height() as i32
        {
            return Err("The detected artwork panel grid extends outside the image.".into());
        }
        let view =
            imageops::crop_imm(image, x0 as u32, y0 as u32, width as u32, height as u32).to_image();
        let output_width = ((structure.panel_widths[index] * ppm).round() as u32).max(1);
        faces.push((
            face,
            imageops::resize(
                &view,
                output_width,
                output_height,
                imageops::FilterType::Lanczos3,
            ),
        ));
    }
    let side_width = (structure.panel_widths[1] + structure.panel_widths[3]) * 0.5;
    let closure_width =
        ((structure.panel_widths[structure.front_panel] * ppm).round() as u32).max(1);
    let closure_depth = ((side_width * ppm).round() as u32).max(1);
    let lid = resized_region(image, &sheet.top_flap, closure_width, closure_depth)?;
    faces.push((4, imageops::rotate180(&lid)));
    let base = resized_region(image, &sheet.bottom_flap, closure_width, closure_depth)?;
    faces.push((5, base));
    Ok(ReverseTuckBake {
        dimensions: [
            structure.panel_widths[structure.front_panel],
            side_width,
            structure.body_height,
        ],
        faces,
        structure,
        sheet,
    })
}
