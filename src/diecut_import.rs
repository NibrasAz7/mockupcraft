use serde::{Deserialize, Serialize};

pub const MAX_REFERENCE_FILE_BYTES: usize = 20 * 1024 * 1024;
pub const MAX_REFERENCE_POINTS: usize = 20_000;
const MAX_REFERENCE_PATHS: usize = 2_000;
const PDF_CONTENT_BYTES: usize = 4 * 1024 * 1024;
const PT_TO_MM: f64 = 25.4 / 72.;
const PX_TO_MM: f64 = 25.4 / 96.;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReferenceKind {
    Cut,
    Crease,
    Bleed,
    Safe,
    Glue,
    Dimension,
    #[default]
    Other,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReferencePath {
    pub points: Vec<[f64; 2]>,
    pub closed: bool,
    #[serde(default)]
    pub kind: ReferenceKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<[u8; 3]>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiecutReference {
    pub name: String,
    pub width: f64,
    pub height: f64,
    pub paths: Vec<ReferencePath>,
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default = "default_scale")]
    pub scale: f64,
    #[serde(default)]
    pub offset: [f64; 2],
}

fn default_true() -> bool {
    true
}

fn default_scale() -> f64 {
    1.
}

impl DiecutReference {
    pub fn from_bytes(name: &str, extension: &str, bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > MAX_REFERENCE_FILE_BYTES {
            return Err("Diecut reference files are limited to 20 MB.".into());
        }
        let mut reference = if extension.eq_ignore_ascii_case("pdf") || extension.eq_ignore_ascii_case("ai") {
            parse_pdf(name, bytes)?
        } else if extension.eq_ignore_ascii_case("svg") {
            parse_svg(name, bytes)?
        } else if extension.eq_ignore_ascii_case("dxf") {
            parse_dxf(name, bytes)?
        } else {
            return Err("Choose a PDF, PDF-compatible AI, SVG or text DXF diecut reference.".into());
        };
        reference.visible = true;
        reference.scale = 1.;
        reference.offset = [0., 0.];
        reference.validate()?;
        Ok(reference)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.name.chars().count() > 160 {
            return Err("Diecut reference name is too long.".into());
        }
        if !(1.0..=5000.).contains(&self.width) || !(1.0..=5000.).contains(&self.height) {
            return Err("Diecut reference dimensions are outside the supported range.".into());
        }
        if !(0.05..=20.).contains(&self.scale) {
            return Err("Diecut reference scale is outside the supported range.".into());
        }
        if self.offset.iter().any(|v| !v.is_finite() || v.abs() > 10000.) {
            return Err("Diecut reference offset is outside the supported range.".into());
        }
        if self.paths.len() > MAX_REFERENCE_PATHS {
            return Err("Diecut reference contains too many paths.".into());
        }
        let points = self.paths.iter().map(|path| path.points.len()).sum::<usize>();
        if points == 0 {
            return Err("The file does not contain usable vector paths.".into());
        }
        if points > MAX_REFERENCE_POINTS {
            return Err("Diecut reference contains too many vector points.".into());
        }
        for path in &self.paths {
            if path.points.len() < 2 {
                return Err("Diecut reference contains an incomplete path.".into());
            }
            for point in &path.points {
                if !point[0].is_finite() || !point[1].is_finite() || point[0].abs() > 100000. || point[1].abs() > 100000. {
                    return Err("Diecut reference contains invalid coordinates.".into());
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Matrix {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
    f: f64,
}

impl Matrix {
    fn identity() -> Self {
        Self { a: 1., b: 0., c: 0., d: 1., e: 0., f: 0. }
    }

    fn compose(self, inner: Self) -> Self {
        Self {
            a: self.a * inner.a + self.c * inner.b,
            b: self.b * inner.a + self.d * inner.b,
            c: self.a * inner.c + self.c * inner.d,
            d: self.b * inner.c + self.d * inner.d,
            e: self.a * inner.e + self.c * inner.f + self.e,
            f: self.b * inner.e + self.d * inner.f + self.f,
        }
    }

    fn point(self, x: f64, y: f64) -> [f64; 2] {
        [self.a * x + self.c * y + self.e, self.b * x + self.d * y + self.f]
    }
}

fn kind_from_name(name: &str) -> ReferenceKind {
    let upper = name.to_ascii_uppercase();
    if upper.contains("CUT") {
        ReferenceKind::Cut
    } else if upper.contains("CREASE") || upper.contains("FOLD") {
        ReferenceKind::Crease
    } else if upper.contains("BLEED") {
        ReferenceKind::Bleed
    } else if upper.contains("SAFE") {
        ReferenceKind::Safe
    } else if upper.contains("GLUE") {
        ReferenceKind::Glue
    } else if upper.contains("DIMENSION") {
        ReferenceKind::Dimension
    } else {
        ReferenceKind::Other
    }
}

struct PathCollector {
    paths: Vec<ReferencePath>,
    points: usize,
}

impl PathCollector {
    fn push(&mut self, points: Vec<[f64; 2]>, closed: bool, kind: ReferenceKind, color: Option<[u8; 3]>) -> Result<(), String> {
        if points.len() < 2 {
            return Ok(());
        }
        self.points += points.len();
        if self.points > MAX_REFERENCE_POINTS || self.paths.len() >= MAX_REFERENCE_PATHS {
            return Err("Diecut reference contains too much vector geometry.".into());
        }
        self.paths.push(ReferencePath { points, closed, kind, color });
        Ok(())
    }
}

fn number(object: &lopdf::Object) -> Option<f64> {
    match object {
        lopdf::Object::Integer(value) => Some(*value as f64),
        lopdf::Object::Real(value) => Some(*value as f64),
        _ => None,
    }
}

fn operands(operation: &lopdf::content::Operation, count: usize) -> Option<Vec<f64>> {
    if operation.operands.len() != count {
        return None;
    }
    operation.operands.iter().map(number).collect()
}

fn cubic(p0: [f64; 2], p1: [f64; 2], p2: [f64; 2], p3: [f64; 2]) -> Vec<[f64; 2]> {
    let mut out = Vec::with_capacity(9);
    for step in 1..=8 {
        let t = step as f64 / 8.;
        let mt = 1. - t;
        out.push([
            mt * mt * mt * p0[0] + 3. * mt * mt * t * p1[0] + 3. * mt * t * t * p2[0] + t * t * t * p3[0],
            mt * mt * mt * p0[1] + 3. * mt * mt * t * p1[1] + 3. * mt * t * t * p2[1] + t * t * t * p3[1],
        ]);
    }
    out
}

fn parse_pdf(name: &str, bytes: &[u8]) -> Result<DiecutReference, String> {
    let document = lopdf::Document::load_mem(bytes).map_err(|e| format!("Could not read the PDF: {e}"))?;
    let pages = document.get_pages();
    let Some((_, page_id)) = pages.iter().next() else {
        return Err("The PDF does not contain a page.".into());
    };
    let media_box = pdf_media_box(&document, *page_id).unwrap_or([0., 0., 595., 842.]);
    let content_data = document
        .get_page_content_with_limit(*page_id, PDF_CONTENT_BYTES)
        .map_err(|e| format!("Could not decode the PDF page content: {e}"))?;
    let content = lopdf::content::Content::decode(&content_data)
        .map_err(|e| format!("Could not parse the PDF vector content: {e}"))?;

    let mut collector = PathCollector { paths: Vec::new(), points: 0 };
    let mut ctm = Matrix::identity();
    let mut stack = Vec::new();
    let mut path: Vec<[f64; 2]> = Vec::new();
    let mut closed = false;
    let mut clipping_only = false;
    let mut kind = ReferenceKind::Other;
    let mut color = None;
    let mut current = [0., 0.];

    let mut collection_error = None;
    let finish = |path: &mut Vec<[f64; 2]>, closed: bool, discard: bool, kind, color, collector: &mut PathCollector, collection_error: &mut Option<String>| {
        if !discard {
            if let Err(error) = collector.push(std::mem::take(path), closed, kind, color) {
                *collection_error = Some(error);
            }
        } else {
            path.clear();
        }
    };

    for operation in content.operations {
        match operation.operator.as_str() {
            "q" => stack.push(ctm),
            "Q" => ctm = stack.pop().unwrap_or_else(Matrix::identity),
            "cm" => {
                if let Some(v) = operands(&operation, 6) {
                    let matrix = Matrix { a: v[0], b: v[1], c: v[2], d: v[3], e: v[4], f: v[5] };
                    ctm = matrix.compose(ctm);
                }
            }
            "BDC" => {
                if let Some(lopdf::Object::Name(layer)) = operation.operands.get(1) {
                    kind = kind_from_name(&String::from_utf8_lossy(layer));
                }
            }
            "EMC" => kind = ReferenceKind::Other,
            "SC" | "SCN" | "sc" | "scn" | "RG" | "rg" => {
                if operation.operands.len() == 3
                    && let Some(values) = operands(&operation, 3)
                {
                    color = Some([0, 1, 2].map(|i| (values[i].clamp(0., 1.) * 255.).round() as u8));
                }
            }
            "G" | "g" => {
                if let Some(values) = operands(&operation, 1) {
                    let gray = (values[0].clamp(0., 1.) * 255.).round() as u8;
                    color = Some([gray, gray, gray]);
                }
            }
            "m" => {
                if let Some(v) = operands(&operation, 2) {
                    if !path.is_empty() {
                        finish(&mut path, closed, clipping_only, kind, color, &mut collector, &mut collection_error);
                    }
                    current = [v[0], v[1]];
                    path.push(ctm.point(v[0], v[1]));
                    closed = false;
                    clipping_only = false;
                }
            }
            "l" => {
                if let Some(v) = operands(&operation, 2) {
                    current = [v[0], v[1]];
                    path.push(ctm.point(v[0], v[1]));
                }
            }
            "c" => {
                if let Some(v) = operands(&operation, 6) {
                    let points = cubic(
                        ctm.point(current[0], current[1]),
                        ctm.point(v[0], v[1]),
                        ctm.point(v[2], v[3]),
                        ctm.point(v[4], v[5]),
                    );
                    path.extend(points);
                    current = [v[4], v[5]];
                }
            }
            "v" => {
                if let Some(v) = operands(&operation, 4) {
                    let points = cubic(
                        ctm.point(current[0], current[1]),
                        ctm.point(current[0], current[1]),
                        ctm.point(v[0], v[1]),
                        ctm.point(v[2], v[3]),
                    );
                    path.extend(points);
                    current = [v[2], v[3]];
                }
            }
            "y" => {
                if let Some(v) = operands(&operation, 4) {
                    let points = cubic(
                        ctm.point(current[0], current[1]),
                        ctm.point(v[0], v[1]),
                        ctm.point(v[2], v[3]),
                        ctm.point(v[2], v[3]),
                    );
                    path.extend(points);
                    current = [v[2], v[3]];
                }
            }
            "re" => {
                if let Some(v) = operands(&operation, 4) {
                    if !path.is_empty() {
                        finish(&mut path, closed, clipping_only, kind, color, &mut collector, &mut collection_error);
                    }
                    let [x, y, w, h] = [v[0], v[1], v[2], v[3]];
                    path.extend([
                        ctm.point(x, y),
                        ctm.point(x + w, y),
                        ctm.point(x + w, y + h),
                        ctm.point(x, y + h),
                        ctm.point(x, y),
                    ]);
                    closed = true;
                    clipping_only = false;
                }
            }
            "h" => {
                if let (Some(first), Some(last)) = (path.first().copied(), path.last().copied())
                    && first != last
                {
                    path.push(first);
                }
                closed = true;
            }
            "W" | "W*" => clipping_only = true,
            "S" | "s" => {
                if operation.operator == "s" {
                    closed = true;
                }
                finish(&mut path, closed, clipping_only, kind, color, &mut collector, &mut collection_error);
                closed = false;
                clipping_only = false;
            }
            "f" | "F" | "f*" | "B" | "B*" | "b" | "b*" => {
                finish(&mut path, closed, clipping_only, kind, color, &mut collector, &mut collection_error);
                closed = false;
                clipping_only = false;
            }
            "n" => {
                path.clear();
                closed = false;
                clipping_only = false;
            }
            _ => {}
        }
    }

    if let Some(error) = collection_error {
        return Err(error);
    }
    if collector.paths.is_empty() {
        return Err("The first PDF page does not contain stroked or filled vector paths.".into());
    }
    let x0 = media_box[0];
    let y1 = media_box[3];
    for path in &mut collector.paths {
        for point in &mut path.points {
            *point = [(point[0] - x0) * PT_TO_MM, (y1 - point[1]) * PT_TO_MM];
        }
    }
    Ok(DiecutReference {
        name: name.to_owned(),
        width: (media_box[2] - media_box[0]).abs() * PT_TO_MM,
        height: (media_box[3] - media_box[1]).abs() * PT_TO_MM,
        paths: collector.paths,
        visible: true,
        scale: 1.,
        offset: [0., 0.],
    })
}

fn pdf_media_box(document: &lopdf::Document, page_id: lopdf::ObjectId) -> Option<[f64; 4]> {
    let mut dictionary = document.get_dictionary(page_id).ok()?;
    for _ in 0..10 {
        if let Ok(object) = dictionary.get(b"MediaBox") {
            let object = document.dereference(object).ok()?.1;
            let values = object.as_array().ok()?;
            if values.len() == 4 {
                return Some([
                    number(&values[0])?,
                    number(&values[1])?,
                    number(&values[2])?,
                    number(&values[3])?,
                ]);
            }
        }
        let parent = dictionary.get(b"Parent").ok()?.as_reference().ok()?;
        dictionary = document.get_dictionary(parent).ok()?;
    }
    None
}

fn parse_length(value: &str) -> Option<(f64, f64)> {
    let lower = value.trim().to_ascii_lowercase();
    let split = lower.find(|c: char| c.is_ascii_alphabetic() || c == '%').unwrap_or(lower.len());
    let number = lower[..split].trim().parse::<f64>().ok()?;
    let unit = &lower[split..];
    let factor = match unit {
        "" | "px" => PX_TO_MM,
        "mm" => 1.,
        "cm" => 10.,
        "in" => 25.4,
        "pt" => PT_TO_MM,
        "pc" => 25.4 / 6.,
        "%" => return Some((number / 100., -1.)),
        _ => return None,
    };
    Some((number, factor))
}

fn parse_transform(value: &str) -> Matrix {
    let mut matrix = Matrix::identity();
    for part in value.split(')') {
        let Some(open) = part.find('(') else { continue };
        let name = part[..open].trim();
        let args = part[open + 1..]
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter_map(|v| v.parse::<f64>().ok())
            .collect::<Vec<_>>();
        let local = match (name, args.as_slice()) {
            ("matrix", [a, b, c, d, e, f]) => Matrix { a: *a, b: *b, c: *c, d: *d, e: *e, f: *f },
            ("translate", [x, y]) => Matrix { a: 1., b: 0., c: 0., d: 1., e: *x, f: *y },
            ("translate", [x]) => Matrix { a: 1., b: 0., c: 0., d: 1., e: *x, f: 0. },
            ("scale", [x, y]) => Matrix { a: *x, b: 0., c: 0., d: *y, e: 0., f: 0. },
            ("scale", [x]) => Matrix { a: *x, b: 0., c: 0., d: *x, e: 0., f: 0. },
            _ => continue,
        };
        matrix = matrix.compose(local);
    }
    matrix
}

fn attr_number(node: roxmltree::Node<'_, '_>, name: &str) -> Option<f64> {
    node.attribute(name)?.parse().ok()
}

fn point_list(value: &str) -> Vec<[f64; 2]> {
    let numbers = value
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter_map(|v| v.parse::<f64>().ok())
        .collect::<Vec<_>>();
    numbers.as_chunks::<2>().0.iter().map(|[x, y]| [*x, *y]).collect()
}

fn transform_points(points: Vec<[f64; 2]>, matrix: Matrix) -> Vec<[f64; 2]> {
    points.into_iter().map(|p| matrix.point(p[0], p[1])).collect()
}

fn tokenize_path(data: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let chars = data.chars().collect::<Vec<_>>();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() || c == ',' {
            i += 1;
        } else if c.is_ascii_alphabetic() {
            tokens.push(c.to_string());
            i += 1;
        } else if c.is_ascii_digit() || matches!(c, '-' | '+' | '.') {
            let start = i;
            i += 1;
            while i < chars.len() {
                let c = chars[i];
                if c.is_ascii_digit()
                    || c == '.'
                    || c == 'e'
                    || c == 'E'
                    || (matches!(c, '-' | '+') && matches!(chars.get(i.wrapping_sub(1)), Some('e') | Some('E')))
                {
                    i += 1;
                } else {
                    break;
                }
            }
            tokens.push(chars[start..i].iter().collect());
        } else {
            i += 1;
        }
    }
    tokens
}

fn dxf_number(groups: &[(String, String)], code: &str) -> Option<f64> {
    groups
        .iter()
        .find(|(group, _)| group == code)
        .and_then(|(_, value)| value.parse::<f64>().ok())
}

fn dxf_color(groups: &[(String, String)]) -> Option<[u8; 3]> {
    if let Some((_, value)) = groups.iter().find(|(group, _)| group == "420")
        && let Ok(truecolor) = value.parse::<u32>()
    {
        return Some([((truecolor >> 16) & 255) as u8, ((truecolor >> 8) & 255) as u8, (truecolor & 255) as u8]);
    }
    let aci = groups
        .iter()
        .find(|(group, _)| group == "62")
        .and_then(|(_, value)| value.parse::<u8>().ok())?;
    Some(match aci {
        1 => [255, 0, 0],
        2 => [255, 255, 0],
        3 => [0, 180, 0],
        4 => [0, 220, 220],
        5 => [0, 0, 255],
        6 => [255, 0, 255],
        7 => [255, 255, 255],
        30 => [255, 150, 0],
        _ => return None,
    })
}

type LegacyPolyline = (ReferenceKind, Option<[u8; 3]>, bool, Vec<[f64; 2]>);

fn parse_dxf(name: &str, bytes: &[u8]) -> Result<DiecutReference, String> {
    let text = String::from_utf8_lossy(bytes);
    if !text.contains("ENTITIES") {
        return Err("Binary DXF files are not supported yet; export a text DXF in millimetres.".into());
    }
    let lines: Vec<&str> = text.lines().collect();
    let unit_scale = lines
        .windows(4)
        .find(|window| window.iter().any(|line| line.trim() == "$INSUNITS"))
        .and_then(|window| {
            window
                .iter()
                .position(|line| line.trim() == "70")
                .and_then(|index| window.get(index + 1))
                .and_then(|value| value.trim().parse::<u32>().ok())
        })
        .map_or(1., |unit| match unit {
            1 => 25.4,
            2 => 304.8,
            4 => 1.,
            5 => 10.,
            6 => 1000.,
            _ => 1.,
        });

    let mut collector = PathCollector { paths: Vec::new(), points: 0 };
    let mut legacy_polyline: Option<LegacyPolyline> = None;
    let mut index = 0;
    while index + 1 < lines.len() {
        if lines[index].trim() != "0" {
            index += 1;
            continue;
        }
        let entity = lines[index + 1].trim();
        index += 2;
        let mut groups = Vec::new();
        while index + 1 < lines.len() && lines[index].trim() != "0" {
            groups.push((lines[index].trim().to_owned(), lines[index + 1].trim().to_owned()));
            index += 2;
        }
        let layer = groups
            .iter()
            .find(|(code, _)| code == "8")
            .map(|(_, value)| value.as_str())
            .unwrap_or("");
        let kind = kind_from_name(layer);
        let color = dxf_color(&groups);
        let scale_point = |point: [f64; 2]| [point[0] * unit_scale, point[1] * unit_scale];
        match entity {
            "LINE" => {
                let x0 = dxf_number(&groups, "10");
                let y0 = dxf_number(&groups, "20");
                let x1 = dxf_number(&groups, "11");
                let y1 = dxf_number(&groups, "21");
                if let (Some(x0), Some(y0), Some(x1), Some(y1)) = (x0, y0, x1, y1) {
                    collector.push(vec![scale_point([x0, y0]), scale_point([x1, y1])], false, kind, color)?;
                }
            }
            "LWPOLYLINE" => {
                let closed = dxf_number(&groups, "70").is_some_and(|flag| flag as i32 & 1 != 0);
                let mut points = Vec::new();
                let mut pending_x = None;
                for (code, value) in &groups {
                    if code == "10" {
                        pending_x = value.parse::<f64>().ok();
                    } else if code == "20" && let (Some(x), Ok(y)) = (pending_x, value.parse::<f64>()) {
                        points.push(scale_point([x, y]));
                        pending_x = None;
                    }
                }
                collector.push(points, closed, kind, color)?;
            }
            "POLYLINE" => {
                let closed = dxf_number(&groups, "70").is_some_and(|flag| flag as i32 & 1 != 0);
                legacy_polyline = Some((kind, color, closed, Vec::new()));
            }
            "VERTEX" => {
                if let Some((_, _, _, points)) = &mut legacy_polyline
                    && let (Some(x), Some(y)) = (dxf_number(&groups, "10"), dxf_number(&groups, "20"))
                {
                    points.push(scale_point([x, y]));
                }
            }
            "SEQEND" => {
                if let Some((kind, color, closed, points)) = legacy_polyline.take() {
                    collector.push(points, closed, kind, color)?;
                }
            }
            "CIRCLE" | "ARC" => {
                let center = match (dxf_number(&groups, "10"), dxf_number(&groups, "20")) {
                    (Some(x), Some(y)) => [x, y],
                    _ => continue,
                };
                let Some(radius) = dxf_number(&groups, "40") else { continue };
                if !(0.01..=5000.0).contains(&radius) {
                    continue;
                }
                let (start, end, closed) = if entity == "CIRCLE" {
                    (0., std::f64::consts::TAU, true)
                } else {
                    let mut start = dxf_number(&groups, "50").unwrap_or(0.0).to_radians();
                    let mut end = dxf_number(&groups, "51").unwrap_or(360.).to_radians();
                    if end <= start {
                        end += std::f64::consts::TAU;
                    }
                    if end - start > std::f64::consts::TAU {
                        start = 0.;
                        end = std::f64::consts::TAU;
                    }
                    (start, end, false)
                };
                let steps = ((end - start) / (5f64.to_radians())).ceil().max(8.) as usize;
                let points = (0..=steps)
                    .map(|step| {
                        let angle = start + (end - start) * step as f64 / steps as f64;
                        scale_point([center[0] + radius * angle.cos(), center[1] + radius * angle.sin()])
                    })
                    .collect();
                collector.push(points, closed, kind, color)?;
            }
            _ => {}
        }
    }
    if let Some((kind, color, closed, points)) = legacy_polyline.take() {
        collector.push(points, closed, kind, color)?;
    }
    if collector.paths.is_empty() {
        return Err("The DXF does not contain supported vector entities (LINE, LWPOLYLINE, POLYLINE, ARC or CIRCLE).".into());
    }
    let mut min = [f64::INFINITY, f64::INFINITY];
    let mut max = [f64::NEG_INFINITY, f64::NEG_INFINITY];
    for path in &collector.paths {
        for point in &path.points {
            min[0] = min[0].min(point[0]);
            min[1] = min[1].min(point[1]);
            max[0] = max[0].max(point[0]);
            max[1] = max[1].max(point[1]);
        }
    }
    // DXF uses CAD coordinates with positive Y upward. Normalize the bounding
    // box to the reference origin and convert to the downward Y coordinates
    // used by the preview, SVG and PDF importers.
    for path in &mut collector.paths {
        for point in &mut path.points {
            *point = [point[0] - min[0], max[1] - point[1]];
        }
    }
    Ok(DiecutReference {
        name: name.into(),
        width: max[0] - min[0],
        height: max[1] - min[1],
        paths: collector.paths,
        visible: true,
        scale: 1.,
        offset: [0., 0.],
    })
}

fn parse_svg_path(data: &str, matrix: Matrix, kind: ReferenceKind, color: Option<[u8; 3]>, collector: &mut PathCollector) -> Result<(), String> {
    let tokens = tokenize_path(data);
    let mut index = 0;
    let mut command = ' ';
    let mut path = Vec::new();
    let mut current = [0., 0.];
    let mut start = [0., 0.];
    let mut closed = false;

    fn number(tokens: &[String], index: &mut usize) -> Option<f64> {
        let value = tokens.get(*index)?.parse::<f64>().ok()?;
        *index += 1;
        Some(value)
    }

    while index < tokens.len() {
        if tokens[index].len() == 1 && tokens[index].chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
            command = tokens[index].chars().next().unwrap();
            index += 1;
            if matches!(command, 'Z' | 'z') {
                if !path.is_empty() {
                    path.push(start);
                    collector.push(transform_points(std::mem::take(&mut path), matrix), true, kind, color)?;
                }
                closed = true;
                current = start;
                continue;
            }
        }
        let relative = command.is_ascii_lowercase();
        let absolute = |x: f64, y: f64| if relative { [current[0] + x, current[1] + y] } else { [x, y] };
        match command.to_ascii_uppercase() {
            'M' => {
                let Some(x) = number(&tokens, &mut index) else { break };
                let Some(y) = number(&tokens, &mut index) else { break };
                if !path.is_empty() {
                    collector.push(transform_points(std::mem::take(&mut path), matrix), closed, kind, color)?;
                }
                current = absolute(x, y);
                start = current;
                path.push(current);
                closed = false;
                command = if relative { 'l' } else { 'L' };
            }
            'L' => {
                let Some(x) = number(&tokens, &mut index) else { break };
                let Some(y) = number(&tokens, &mut index) else { break };
                current = absolute(x, y);
                path.push(current);
            }
            'H' => {
                let Some(x) = number(&tokens, &mut index) else { break };
                current[0] = if relative { current[0] + x } else { x };
                path.push(current);
            }
            'V' => {
                let Some(y) = number(&tokens, &mut index) else { break };
                current[1] = if relative { current[1] + y } else { y };
                path.push(current);
            }
            'C' | 'S' | 'Q' | 'A' => {
                let arity = match command.to_ascii_uppercase() { 'C' => 6, 'S' => 4, 'Q' => 4, _ => 7 };
                let mut values = Vec::new();
                for _ in 0..arity {
                    let Some(v) = number(&tokens, &mut index) else { break };
                    values.push(v);
                }
                if values.len() != arity { break }
                let end = if command.eq_ignore_ascii_case(&'A') {
                    absolute(values[5], values[6])
                } else {
                    absolute(values[arity - 2], values[arity - 1])
                };
                if command.eq_ignore_ascii_case(&'C') {
                    let p1 = absolute(values[0], values[1]);
                    let p2 = absolute(values[2], values[3]);
                    path.extend(cubic(current, p1, p2, end));
                } else {
                    path.push(end);
                }
                current = end;
            }
            _ => break,
        }
    }
    if !path.is_empty() {
        collector.push(transform_points(path, matrix), closed, kind, color)?;
    }
    Ok(())
}

fn parse_color(value: &str) -> Option<[u8; 3]> {
    let value = value.trim().to_ascii_lowercase();
    let hex = value.strip_prefix('#')?;
    let expand = |text: &str| u8::from_str_radix(text, 16).ok();
    match hex.len() {
        3 => Some([
            expand(&hex[0..1].repeat(2))?,
            expand(&hex[1..2].repeat(2))?,
            expand(&hex[2..3].repeat(2))?,
        ]),
        6 => Some([
            expand(&hex[0..2])?,
            expand(&hex[2..4])?,
            expand(&hex[4..6])?,
        ]),
        _ => None,
    }
}

fn svg_paint(node: roxmltree::Node<'_, '_>, name: &str) -> Option<Option<[u8; 3]>> {
    if let Some(value) = node.attribute(name) {
        return Some(if value.trim().eq_ignore_ascii_case("none") { None } else { parse_color(value) });
    }
    let style = node.attribute("style")?;
    for declaration in style.split(';') {
        let Some((key, value)) = declaration.split_once(':') else { continue };
        if key.trim() == name {
            return Some(if value.trim().eq_ignore_ascii_case("none") { None } else { parse_color(value) });
        }
    }
    None
}

fn walk_svg(
    node: roxmltree::Node<'_, '_>,
    matrix: Matrix,
    inherited_kind: ReferenceKind,
    inherited_color: Option<[u8; 3]>,
    collector: &mut PathCollector,
) -> Result<(), String> {
    let local = node.attribute("transform").map_or(matrix, |value| matrix.compose(parse_transform(value)));
    let kind = node
        .attribute("id")
        .or_else(|| node.attribute("data-production-layer"))
        .map_or(inherited_kind, |name| {
            let detected = kind_from_name(name);
            if detected == ReferenceKind::Other { inherited_kind } else { detected }
        });
    let color = svg_paint(node, "stroke").unwrap_or(inherited_color);
    if node.is_element() {
        match node.tag_name().name() {
            "line" => {
                if let (Some(x1), Some(y1), Some(x2), Some(y2)) = (
                    attr_number(node, "x1"),
                    attr_number(node, "y1"),
                    attr_number(node, "x2"),
                    attr_number(node, "y2"),
                ) {
                    collector.push(transform_points(vec![[x1, y1], [x2, y2]], local), false, kind, color)?;
                }
            }
            "polyline" | "polygon" => {
                if let Some(points) = node.attribute("points").map(point_list) {
                    let closed = node.tag_name().name() == "polygon";
                    collector.push(transform_points(points, local), closed, kind, color)?;
                }
            }
            "rect" => {
                let width_text = node.attribute("width").unwrap_or_default();
                let height_text = node.attribute("height").unwrap_or_default();
                if !width_text.contains('%') && !height_text.contains('%')
                    && let (Some(x), Some(y), Some(w), Some(h)) = (
                        attr_number(node, "x").or(Some(0.)),
                        attr_number(node, "y").or(Some(0.)),
                        attr_number(node, "width"),
                        attr_number(node, "height"),
                    )
                {
                    collector.push(
                        transform_points(vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]], local),
                        true,
                        kind,
                        color,
                    )?;
                }
            }
            "circle" | "ellipse" => {
                let cx = attr_number(node, "cx").unwrap_or(0.);
                let cy = attr_number(node, "cy").unwrap_or(0.);
                let radius = attr_number(node, "r");
                let radii = if node.tag_name().name() == "circle" {
                    radius.map(|r| (r, r))
                } else if let (Some(rx), Some(ry)) = (attr_number(node, "rx"), attr_number(node, "ry")) {
                    Some((rx, ry))
                } else {
                    None
                };
                if let Some((rx, ry)) = radii
                    && rx > 0.
                    && ry > 0.
                {
                    let points = (0..24)
                        .map(|step| {
                            let angle = step as f64 / 24. * std::f64::consts::TAU;
                            [cx + rx * angle.cos(), cy + ry * angle.sin()]
                        })
                        .collect::<Vec<_>>();
                    collector.push(transform_points(points, local), true, kind, color)?;
                }
            }
            "path" => {
                if let Some(data) = node.attribute("d") {
                    parse_svg_path(data, local, kind, color, collector)?;
                }
            }
            _ => {}
        }
    }
    for child in node.children() {
        walk_svg(child, local, kind, color, collector)?;
    }
    Ok(())
}

fn parse_svg(name: &str, bytes: &[u8]) -> Result<DiecutReference, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "The SVG is not valid UTF-8.".to_owned())?;
    let document = roxmltree::Document::parse(text).map_err(|e| format!("Could not parse the SVG: {e}"))?;
    let root = document.root_element();
    let view_box = root.attribute("viewBox").and_then(|value| {
        let numbers = value
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter_map(|v| v.parse::<f64>().ok())
            .collect::<Vec<_>>();
        (numbers.len() == 4).then_some([numbers[0], numbers[1], numbers[2], numbers[3]])
    });
    let width_len = root.attribute("width").and_then(parse_length);
    let height_len = root.attribute("height").and_then(parse_length);
    let (width, height, root_matrix) = if let (Some(vb), Some((wn, wf)), Some((hn, hf))) = (view_box, width_len, height_len) {
        if wf < 0. || hf < 0. || vb[2] <= 0. || vb[3] <= 0. {
            return Err("SVG percentage dimensions need an explicit size.".into());
        }
        let width = wn * wf;
        let height = hn * hf;
        let scale = (width / vb[2]).min(height / vb[3]);
        let matrix = Matrix { a: scale, b: 0., c: 0., d: scale, e: -vb[0] * scale, f: -vb[1] * scale };
        (width, height, matrix)
    } else if let Some(vb) = view_box {
        let factor = width_len.and_then(|(_, f)| (f >= 0.).then_some(f)).unwrap_or(PX_TO_MM);
        (vb[2] * factor, vb[3] * factor, Matrix { a: factor, b: 0., c: 0., d: factor, e: -vb[0] * factor, f: -vb[1] * factor })
    } else if let (Some((wn, wf)), Some((hn, hf))) = (width_len, height_len) {
        if wf < 0. || hf < 0. {
            return Err("SVG percentage dimensions need an explicit size.".into());
        }
        let factor = wf.min(hf);
        (wn * wf, hn * hf, Matrix { a: factor, b: 0., c: 0., d: factor, e: 0., f: 0. })
    } else {
        return Err("The SVG needs a width, height, or viewBox.".into());
    };

    let mut collector = PathCollector { paths: Vec::new(), points: 0 };
    walk_svg(root, root_matrix, ReferenceKind::Other, None, &mut collector)?;
    if collector.paths.is_empty() {
        return Err("The SVG does not contain usable vector paths.".into());
    }
    Ok(DiecutReference {
        name: name.to_owned(),
        width,
        height,
        paths: collector.paths,
        visible: true,
        scale: 1.,
        offset: [0., 0.],
    })
}
