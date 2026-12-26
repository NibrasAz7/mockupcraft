pub type Point = [f64; 2];
pub type Rect = [f64; 4];

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiecutOptions {
    pub stock_thickness: f64,
    pub bleed: f64,
    pub safe_margin: f64,
    pub flap_clearance: f64,
    pub corner_radius: f64,
    /// Width in millimetres; zero chooses a depth-proportional production default.
    pub glue_flap_width: f64,
}

impl Default for DiecutOptions {
    fn default() -> Self {
        Self {
            stock_thickness: 0.35,
            bleed: 3.,
            safe_margin: 5.,
            flap_clearance: 0.75,
            corner_radius: 0.8,
            glue_flap_width: 0.,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DielineAnnotation {
    pub position: Point,
    pub text: String,
    pub size: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dieline {
    pub construction: crate::Construction,
    pub width: f64,
    pub height: f64,
    pub cut_paths: Vec<Vec<Point>>,
    pub fold_lines: Vec<(Point, Point)>,
    pub glue_paths: Vec<Vec<Point>>,
    pub bleed_guides: Vec<Rect>,
    pub safe_guides: Vec<Rect>,
    pub dimension_lines: Vec<(Point, Point)>,
    pub annotations: Vec<DielineAnnotation>,
    pub warnings: Vec<String>,
}

impl Dieline {
    pub fn straight_tuck_end(
        width: f64,
        depth: f64,
        height: f64,
        stock_thickness: f64,
    ) -> Result<Self, String> {
        Self::straight_tuck_end_with_options(
            width,
            depth,
            height,
            DiecutOptions {
                stock_thickness,
                ..DiecutOptions::default()
            },
        )
    }

    pub fn straight_tuck_end_with_print_margins(
        width: f64,
        depth: f64,
        height: f64,
        stock_thickness: f64,
        bleed: f64,
        safe_margin: f64,
    ) -> Result<Self, String> {
        Self::straight_tuck_end_with_options(
            width,
            depth,
            height,
            DiecutOptions {
                stock_thickness,
                bleed,
                safe_margin,
                ..DiecutOptions::default()
            },
        )
    }

    pub fn straight_tuck_end_with_options(
        width: f64,
        depth: f64,
        height: f64,
        options: DiecutOptions,
    ) -> Result<Self, String> {
        Self::for_construction(
            width,
            depth,
            height,
            options,
            crate::Construction::StraightTuck,
            0.,
        )
    }

    pub(crate) fn for_construction(
        width: f64,
        depth: f64,
        height: f64,
        options: DiecutOptions,
        construction: crate::Construction,
        correction: f64,
    ) -> Result<Self, String> {
        let top = construction.has_face(4);
        let bottom = construction.has_face(5);
        if !(10.0..=2000.0).contains(&width)
            || !(10.0..=2000.0).contains(&depth)
            || !(10.0..=2000.0).contains(&height)
        {
            return Err("Carton dimensions must be between 10 and 2000 mm.".into());
        }
        if !(0.1..=2.0).contains(&options.stock_thickness) {
            return Err("Paper thickness must be between 0.1 and 2 mm.".into());
        }
        if !(0.0..=20.0).contains(&options.bleed) || !(0.0..=50.0).contains(&options.safe_margin) {
            return Err("Print margins are outside the supported range.".into());
        }
        if !(0.0..=3.0).contains(&options.flap_clearance) {
            return Err("Flap clearance must be between 0 and 3 mm.".into());
        }
        if !(0.0..=5.0).contains(&options.corner_radius) {
            return Err("Corner radius must be between 0 and 5 mm.".into());
        }
        if options.glue_flap_width != 0. && !(8.0..=80.0).contains(&options.glue_flap_width) {
            return Err("Glue flap width must be automatic (0) or between 8 and 80 mm.".into());
        }

        let stock = options.stock_thickness;
        let clearance = options.flap_clearance;
        let nominal_depth = depth - correction;
        let glue = if options.glue_flap_width == 0. {
            (nominal_depth * 0.35).clamp(12., 22.)
        } else {
            options.glue_flap_width
        };
        let tuck = (nominal_depth * 0.55 - 2. * stock).max(12.);
        let dust = (tuck * 0.85).max(10.);
        let flap_depth = tuck.max(dust);
        if clearance * 2.5 >= width.min(depth) {
            return Err("Flap clearance leaves too little material on a narrow panel.".into());
        }
        if glue <= clearance * 4. {
            return Err("Glue flap width is too small for the requested clearance.".into());
        }

        let panel_widths = [width, depth, width, depth];
        let body_width = panel_widths.iter().sum::<f64>();
        let mut outline = vec![[0., 0.], [0., height]];
        for (index, panel_width) in panel_widths.into_iter().enumerate() {
            if !top {
                break;
            }
            let x = panel_widths[..index].iter().sum::<f64>();
            let edge = if index % 2 == 0 {
                tuck_flap_edge(x, height, panel_width, tuck, 1., clearance)
            } else {
                dust_flap_edge(x, height, panel_width, dust, 1., clearance)
            };
            for point in edge {
                push_distinct(&mut outline, point);
            }
        }
        push_distinct(&mut outline, [body_width, height]);

        let glue_end_clearance = (clearance + stock).max(1.);
        let glue_y0 = glue_end_clearance;
        let glue_y1 = height - glue_end_clearance;
        if glue_y1 <= glue_y0 + 8. {
            return Err("Carton height leaves too little glue flap after end clearances.".into());
        }
        push_distinct(&mut outline, [body_width, glue_y1]);
        let chamfer = (glue * 0.22).clamp(2.5, 6.).min((glue_y1 - glue_y0) * 0.2);
        for point in glue_flap_edge(body_width, glue_y0, glue_y1, glue, chamfer) {
            push_distinct(&mut outline, point);
        }
        push_distinct(&mut outline, [body_width, 0.]);

        for index in (0..panel_widths.len()).rev() {
            if !bottom {
                break;
            }
            let panel_width = panel_widths[index];
            let x = panel_widths[..index].iter().sum::<f64>();
            let mut edge = if index % 2 == 0 {
                tuck_flap_edge(x, 0., panel_width, tuck, -1., clearance)
            } else {
                dust_flap_edge(x, 0., panel_width, dust, -1., clearance)
            };
            edge.reverse();
            for point in edge {
                push_distinct(&mut outline, point);
            }
        }
        push_distinct(&mut outline, [0., 0.]);
        while outline.len() > 1 && same_point(outline[0], *outline.last().unwrap()) {
            outline.pop();
        }
        let outline = round_convex_corners(&outline, options.corner_radius);
        let mut cut_path = outline.clone();
        if let Some(first) = cut_path.first().copied() {
            cut_path.push(first);
        }

        let mut fold_lines = Vec::new();
        let mut x = 0.;
        let mut panel_rects = Vec::new();
        for (index, panel_width) in panel_widths.into_iter().enumerate() {
            panel_rects.push([x, 0., panel_width, height]);
            let inset = clearance.min(panel_width * 0.2);
            if bottom {
                fold_lines.push(([x + inset, 0.], [x + panel_width - inset, 0.]));
            }
            if top {
                fold_lines.push(([x + inset, height], [x + panel_width - inset, height]));
            }
            x += panel_width;
            if index < 3 {
                fold_lines.push(([x, 0.], [x, height]));
            }
        }
        fold_lines.push(([body_width, glue_y0], [body_width, glue_y1]));

        let glue_path = vec![
            [body_width, glue_y0],
            [body_width + glue, glue_y0],
            [body_width + glue, glue_y1],
            [body_width, glue_y1],
            [body_width, glue_y0],
        ];

        let margin = (options.bleed + 9.).max(12.);
        let shift_x = margin;
        let shift_y = margin + if bottom { flap_depth } else { 0. };
        let shift = |p: Point| [p[0] + shift_x, p[1] + shift_y];
        for point in &mut cut_path {
            *point = shift(*point);
        }
        let mut glue_paths = vec![glue_path];
        for path in &mut glue_paths {
            for point in path {
                *point = shift(*point);
            }
        }
        for rect in &mut panel_rects {
            rect[0] += shift_x;
            rect[1] += shift_y;
        }
        for line in &mut fold_lines {
            line.0 = shift(line.0);
            line.1 = shift(line.1);
        }

        let sheet_width = body_width + glue + margin * 2.;
        let sheet_height = shift_y + height + margin + if top { flap_depth } else { 0. };
        let bleed_guides = panel_rects
            .iter()
            .map(|[x, y, w, h]| {
                [
                    x - options.bleed,
                    y - options.bleed,
                    w + options.bleed * 2.,
                    h + options.bleed * 2.,
                ]
            })
            .collect();
        let safe_guides = panel_rects
            .iter()
            .filter(|rect| rect[2] > options.safe_margin * 2. && rect[3] > options.safe_margin * 2.)
            .map(|[x, y, w, h]| {
                [
                    x + options.safe_margin,
                    y + options.safe_margin,
                    w - options.safe_margin * 2.,
                    h - options.safe_margin * 2.,
                ]
            })
            .collect();

        let mut dimension_lines = vec![
            ([0., margin * 0.55], [sheet_width, margin * 0.55]),
            ([0., margin * 0.35], [0., margin * 0.75]),
            ([sheet_width, margin * 0.35], [sheet_width, margin * 0.75]),
            ([margin * 0.55, 0.], [margin * 0.55, sheet_height]),
            ([margin * 0.35, 0.], [margin * 0.75, 0.]),
            ([margin * 0.35, sheet_height], [margin * 0.75, sheet_height]),
        ];
        let scale_x = sheet_width - margin - 55.;
        dimension_lines.extend([
            ([scale_x, margin * 0.22], [scale_x + 50., margin * 0.22]),
            ([scale_x, margin * 0.14], [scale_x, margin * 0.3]),
            ([scale_x + 50., margin * 0.14], [scale_x + 50., margin * 0.3]),
        ]);
        let annotations = vec![
            DielineAnnotation {
                position: [margin, margin * 0.72],
                text: format!(
                    "{} / sheet {:.1} x {:.1} mm / panels {:.2} x {:.2} x {:.2} mm / pitch {:+.2} mm",
                    construction.name(),
                    sheet_width,
                    sheet_height,
                    width,
                    depth,
                    height,
                    correction
                ),
                size: 2.4,
            },
            DielineAnnotation {
                position: [margin, margin * 0.34],
                text: format!(
                    "Board {:.2} mm / bleed {:.1} mm / safe {:.1} mm / clearance {:.2} mm / radius {:.2} mm",
                    stock, options.bleed, options.safe_margin, clearance, options.corner_radius
                ),
                size: 2.1,
            },
            DielineAnnotation {
                position: [scale_x, margin * 0.42],
                text: "50 mm scale check".into(),
                size: 2.0,
            },
        ];

        let cut_paths = vec![cut_path];
        validate_geometry(sheet_width, sheet_height, &cut_paths, &fold_lines)?;

        let mut warnings = Vec::new();
        if bottom && height < tuck * 1.5 {
            warnings.push("The carton is short relative to its tuck flaps; check the closure before production.".into());
        }
        if stock > width.min(depth) / 20. {
            warnings.push("Paper thickness is large relative to the carton; flap clearances need printer approval.".into());
        }
        if clearance < stock {
            warnings.push("Flap clearance is smaller than the board thickness; confirm the crease and knife clearance with the die maker.".into());
        }
        if options.safe_margin * 2. >= width.min(depth) {
            warnings.push("The safe margin consumes most of a narrow panel.".into());
        }

        Ok(Self {
            construction,
            width: sheet_width,
            height: sheet_height,
            cut_paths,
            fold_lines,
            glue_paths,
            bleed_guides,
            safe_guides,
            dimension_lines,
            annotations,
            warnings,
        })
    }

    pub fn svg(&self) -> String {
        let flip = |p: Point| [p[0], self.height - p[1]];
        let path = |points: &[Point]| {
            let closed = points.len() > 2 && points.first() == points.last();
            let point_count = if closed { points.len() - 1 } else { points.len() };
            let mut points = points.iter().take(point_count).map(|p| flip(*p));
            let Some(first) = points.next() else { return String::new() };
            let mut out = format!("M {:.3} {:.3}", first[0], first[1]);
            for point in points {
                out.push_str(&format!(" L {:.3} {:.3}", point[0], point[1]));
            }
            if closed {
                out.push_str(" Z");
            }
            out
        };
        let mut out = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.3}mm\" height=\"{:.3}mm\" viewBox=\"0 0 {:.3} {:.3}\">\n<title>MockupCraft production dieline</title>\n<desc>Actual-size dieline. Production layers: CUT, CREASE, GLUE, BLEED, SAFE, DIMENSIONS. Units are millimetres.</desc>\n<rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n",
            self.width, self.height, self.width, self.height
        );
        out.push_str("<g id=\"DIMENSIONS\" data-production-layer=\"DIMENSIONS\" fill=\"none\" stroke=\"#333333\" stroke-width=\"0.18\">\n");
        for (a, b) in &self.dimension_lines {
            let a = flip(*a);
            let b = flip(*b);
            out.push_str(&format!(
                "<line x1=\"{:.3}\" y1=\"{:.3}\" x2=\"{:.3}\" y2=\"{:.3}\"/>\n",
                a[0], a[1], b[0], b[1]
            ));
        }
        out.push_str("</g>\n<g id=\"DIMENSION-TEXT\" fill=\"#333333\" font-family=\"Arial, sans-serif\">\n");
        for annotation in &self.annotations {
            out.push_str(&format!(
                "<text x=\"{:.3}\" y=\"{:.3}\" font-size=\"{:.3}\">{}</text>\n",
                annotation.position[0],
                self.height - annotation.position[1],
                annotation.size,
                xml_escape(&annotation.text)
            ));
        }
        out.push_str("</g>\n");
        out.push_str("<g id=\"GLUE\" data-production-layer=\"GLUE\" fill=\"#2c7be5\" fill-opacity=\"0.14\" stroke=\"#2c7be5\" stroke-width=\"0.25\">\n");
        for glue in &self.glue_paths {
            out.push_str(&format!("<polygon points=\"{}\"/>\n", glue.iter().map(|p| {
                let p = flip(*p);
                format!("{:.3},{:.3}", p[0], p[1])
            }).collect::<Vec<_>>().join(" ")));
        }
        out.push_str("</g>\n<g id=\"BLEED\" data-production-layer=\"BLEED\" fill=\"none\" stroke=\"#c026d3\" stroke-width=\"0.25\" stroke-dasharray=\"4 2\">\n");
        for rect in &self.bleed_guides {
            out.push_str(&format!(
                "<rect x=\"{:.3}\" y=\"{:.3}\" width=\"{:.3}\" height=\"{:.3}\"/>\n",
                rect[0], self.height - rect[1] - rect[3], rect[2], rect[3]
            ));
        }
        out.push_str("</g>\n<g id=\"SAFE\" data-production-layer=\"SAFE\" fill=\"none\" stroke=\"#f59e0b\" stroke-width=\"0.25\" stroke-dasharray=\"1.5 1.5\">\n");
        for rect in &self.safe_guides {
            out.push_str(&format!(
                "<rect x=\"{:.3}\" y=\"{:.3}\" width=\"{:.3}\" height=\"{:.3}\"/>\n",
                rect[0], self.height - rect[1] - rect[3], rect[2], rect[3]
            ));
        }
        out.push_str("</g>\n<g id=\"CREASE\" data-production-layer=\"CREASE\" fill=\"none\" stroke=\"#008f5a\" stroke-width=\"0.3\" stroke-dasharray=\"2 1.5\">\n");
        for (a, b) in &self.fold_lines {
            let a = flip(*a);
            let b = flip(*b);
            out.push_str(&format!(
                "<line x1=\"{:.3}\" y1=\"{:.3}\" x2=\"{:.3}\" y2=\"{:.3}\"/>\n",
                a[0], a[1], b[0], b[1]
            ));
        }
        out.push_str("</g>\n<g id=\"CUT\" data-production-layer=\"CUT\" fill=\"none\" stroke=\"#e2231a\" stroke-width=\"0.35\" stroke-linejoin=\"round\" stroke-linecap=\"round\">\n");
        for cut in &self.cut_paths {
            out.push_str(&format!("<path d=\"{}\"/>\n", path(cut)));
        }
        out.push_str("</g>\n</svg>\n");
        out
    }


    pub fn pdf(&self) -> Vec<u8> {
        const MM_TO_PT: f64 = 72. / 25.4;
        const A4_SHORT: f64 = 210.;
        const A4_LONG: f64 = 297.;
        const MARGIN: f64 = 10.;

        let tile_count = |page_w: f64, page_h: f64| {
            let usable_w = page_w - MARGIN * 2.;
            let usable_h = page_h - MARGIN * 2.;
            let columns = (self.width / usable_w).ceil().max(1.) as usize;
            let rows = (self.height / usable_h).ceil().max(1.) as usize;
            (columns, rows, usable_w, usable_h)
        };
        let portrait = tile_count(A4_SHORT, A4_LONG);
        let landscape = tile_count(A4_LONG, A4_SHORT);
        let (page_w, page_h, columns, rows, usable_w, usable_h) =
            if portrait.0 * portrait.1 <= landscape.0 * landscape.1 {
                (A4_SHORT, A4_LONG, portrait.0, portrait.1, portrait.2, portrait.3)
            } else {
                (A4_LONG, A4_SHORT, landscape.0, landscape.1, landscape.2, landscape.3)
            };

        let mut pages = Vec::new();
        for row in 0..rows {
            for column in 0..columns {
                let tile_x = column as f64 * usable_w;
                let tile_y = row as f64 * usable_h;
                let mut content = String::new();
                content.push_str(&format!(
                    "q\n{:.3} {:.3} {:.3} {:.3} re W n\n{:.5} 0 0 {:.5} {:.3} {:.3} cm\n",
                    MARGIN * MM_TO_PT,
                    MARGIN * MM_TO_PT,
                    usable_w * MM_TO_PT,
                    usable_h * MM_TO_PT,
                    MM_TO_PT,
                    MM_TO_PT,
                    (MARGIN - tile_x) * MM_TO_PT,
                    (MARGIN - tile_y) * MM_TO_PT,
                ));
                content.push_str("/OC /GLUE BDC\n0.55 0.78 1 rg\n");
                for path in &self.glue_paths {
                    push_pdf_path(&mut content, path);
                    content.push_str("f\n");
                }
                content.push_str("EMC\n/OC /CREASE BDC\n0.1 0.62 0.31 RG\n0.3 w\n[2 1.5] 0 d\n");
                for (a, b) in &self.fold_lines {
                    content.push_str(&format!(
                        "{:.3} {:.3} m {:.3} {:.3} l S\n",
                        a[0], a[1], b[0], b[1]
                    ));
                }
                content.push_str("EMC\n/OC /CUT BDC\n[] 0 d\n0.89 0.14 0.1 RG\n0.35 w\n");
                for path in &self.cut_paths {
                    push_pdf_path(&mut content, path);
                    content.push_str("S\n");
                }
                content.push_str("EMC\n/OC /BLEED BDC\n0.75 0.15 0.83 RG\n0.25 w\n[4 2] 0 d\n");
                for rect in &self.bleed_guides {
                    content.push_str(&format!(
                        "{:.3} {:.3} {:.3} {:.3} re S\n",
                        rect[0], rect[1], rect[2], rect[3]
                    ));
                }
                content.push_str("EMC\n/OC /SAFE BDC\n0.96 0.62 0.04 RG\n[1.5 1.5] 0 d\n");
                for rect in &self.safe_guides {
                    content.push_str(&format!(
                        "{:.3} {:.3} {:.3} {:.3} re S\n",
                        rect[0], rect[1], rect[2], rect[3]
                    ));
                }
                content.push_str("EMC\n/OC /DIMENSIONS BDC\n[] 0 d\n0.2 0.2 0.2 RG\n0.18 w\n");
                for (a, b) in &self.dimension_lines {
                    content.push_str(&format!(
                        "{:.3} {:.3} m {:.3} {:.3} l S\n",
                        a[0], a[1], b[0], b[1]
                    ));
                }
                content.push_str("0.2 0.2 0.2 rg\n");
                for annotation in &self.annotations {
                    content.push_str(&format!(
                        "BT /F1 {:.3} Tf {:.3} {:.3} Td ({}) Tj ET\n",
                        annotation.size,
                        annotation.position[0],
                        annotation.position[1],
                        pdf_escape(&annotation.text)
                    ));
                }
                content.push_str("EMC\nQ\n");

                let ruler_x = MARGIN * MM_TO_PT;
                let ruler_y = 4.5 * MM_TO_PT;
                content.push_str("0.1 0.1 0.1 RG\n0.4 w\n");
                content.push_str(&format!(
                    "{:.3} {:.3} m {:.3} {:.3} l S\n",
                    ruler_x,
                    ruler_y,
                    ruler_x + 50. * MM_TO_PT,
                    ruler_y
                ));
                for tick in 0..=5 {
                    let x = ruler_x + tick as f64 * 10. * MM_TO_PT;
                    let tick_h = if tick % 5 == 0 { 3. } else { 2. } * MM_TO_PT;
                    content.push_str(&format!(
                        "{:.3} {:.3} m {:.3} {:.3} l S\n",
                        x,
                        ruler_y,
                        x,
                        ruler_y + tick_h
                    ));
                }
                content.push_str(&format!(
                    "BT /F1 7 Tf {:.3} {:.3} Td (50 mm scale check) Tj ET\n",
                    ruler_x,
                    ruler_y + 4. * MM_TO_PT
                ));
                content.push_str(&format!(
                    "BT /F1 8 Tf {:.3} {:.3} Td ({}) Tj ET\n",
                    MARGIN * MM_TO_PT,
                    (page_h - 5.) * MM_TO_PT,
                    pdf_escape(&format!(
                        "MockupCraft dieline tile {}-{} of {}x{} / actual size",
                        column + 1,
                        row + 1,
                        columns,
                        rows
                    ))
                ));
                pages.push(((page_w, page_h), content));
            }
        }
        assemble_pdf(&pages)
    }

    pub fn dxf(&self) -> String {
        let mut out = String::from(
            "0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLAYER\n70\n6\n",
        );
        for (name, color) in [("CUT", 1), ("CREASE", 3), ("GLUE", 5), ("BLEED", 6), ("SAFE", 30), ("DIMENSIONS", 7)] {
            out.push_str(&format!(
                "0\nLAYER\n2\n{name}\n70\n0\n62\n{color}\n6\nCONTINUOUS\n"
            ));
        }
        out.push_str("0\nENDTAB\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n");
        for path in &self.cut_paths {
            push_polyline(&mut out, "CUT", path);
        }
        for path in &self.glue_paths {
            push_polyline(&mut out, "GLUE", path);
        }
        for (a, b) in &self.fold_lines {
            out.push_str(&format!(
                "0\nLINE\n8\nCREASE\n10\n{:.3}\n20\n{:.3}\n11\n{:.3}\n21\n{:.3}\n",
                a[0], a[1], b[0], b[1]
            ));
        }
        for (layer, rects) in [("BLEED", &self.bleed_guides), ("SAFE", &self.safe_guides)] {
            for rect in rects {
                let [x, y, w, h] = *rect;
                push_polyline(
                    &mut out,
                    layer,
                    &[[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]],
                );
            }
        }
        for (a, b) in &self.dimension_lines {
            out.push_str(&format!(
                "0\nLINE\n8\nDIMENSIONS\n10\n{:.3}\n20\n{:.3}\n11\n{:.3}\n21\n{:.3}\n",
                a[0], a[1], b[0], b[1]
            ));
        }
        for annotation in &self.annotations {
            push_text(
                &mut out,
                "DIMENSIONS",
                annotation.position,
                annotation.size,
                &annotation.text,
            );
        }
        out.push_str("0\nENDSEC\n0\nEOF\n");
        out
    }
}


fn push_pdf_path(out: &mut String, points: &[Point]) {
    if let Some(first) = points.first() {
        let closed = points.len() > 2 && points.first() == points.last();
        let end = if closed { points.len() - 1 } else { points.len() };
        out.push_str(&format!("{:.3} {:.3} m\n", first[0], first[1]));
        for point in &points[1..end] {
            out.push_str(&format!("{:.3} {:.3} l\n", point[0], point[1]));
        }
        if closed {
            out.push_str("h\n");
        }
    }
}

fn pdf_escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('(', "\\(")
        .replace(')', "\\)")
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn assemble_pdf(pages: &[((f64, f64), String)]) -> Vec<u8> {
    const MM_TO_PT: f64 = 72. / 25.4;
    const LAYERS: [&str; 6] = ["CUT", "CREASE", "GLUE", "BLEED", "SAFE", "DIMENSIONS"];
    let count = pages.len();
    let font_object = 3 + count * 2;
    let layer_start = font_object + 1;
    let last_object = layer_start + LAYERS.len() - 1;
    let mut pdf = Vec::from(b"%PDF-1.4\n".as_slice());
    pdf.extend_from_slice(&[b'%', 0xE2, 0xE3, 0xCF, 0xD3, 0x0A]);
    let mut offsets = vec![0usize; last_object + 1];
    let object = |pdf: &mut Vec<u8>, offsets: &mut [usize], number: usize, body: &str| {
        offsets[number] = pdf.len();
        pdf.extend_from_slice(format!("{number} 0 obj\n{body}\nendobj\n").as_bytes());
    };
    let layer_refs = (0..LAYERS.len())
        .map(|index| format!("{} 0 R", layer_start + index))
        .collect::<Vec<_>>()
        .join(" ");
    object(
        &mut pdf,
        &mut offsets,
        1,
        &format!(
            "<< /Type /Catalog /Pages 2 0 R /OCProperties << /OCGs [{layer_refs}] /D << /Order [{layer_refs}] /ON [{layer_refs}] >> >> >>"
        ),
    );
    let kids = (0..count)
        .map(|index| format!("{} 0 R", 3 + index * 2))
        .collect::<Vec<_>>()
        .join(" ");
    object(
        &mut pdf,
        &mut offsets,
        2,
        &format!("<< /Type /Pages /Kids [{kids}] /Count {count} >>"),
    );
    let properties = LAYERS
        .iter()
        .enumerate()
        .map(|(index, name)| format!("/{name} {} 0 R", layer_start + index))
        .collect::<Vec<_>>()
        .join(" ");
    for (index, ((width_mm, height_mm), content)) in pages.iter().enumerate() {
        let page_object = 3 + index * 2;
        let content_object = page_object + 1;
        object(
            &mut pdf,
            &mut offsets,
            page_object,
            &format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.3} {:.3}] /Resources << /Font << /F1 {} 0 R >> /Properties << {} >> >> /Contents {} 0 R >>",
                width_mm * MM_TO_PT,
                height_mm * MM_TO_PT,
                font_object,
                properties,
                content_object
            ),
        );
        let stream = format!(
            "<< /Length {} >>\nstream\n{}endstream",
            content.len(),
            content
        );
        object(&mut pdf, &mut offsets, content_object, &stream);
    }
    object(
        &mut pdf,
        &mut offsets,
        font_object,
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
    );
    for (index, name) in LAYERS.iter().enumerate() {
        object(
            &mut pdf,
            &mut offsets,
            layer_start + index,
            &format!(
                "<< /Type /OCG /Name ({name}) /Usage << /Print << /PrintState /ON >> /View << /ViewState /ON >> >> >>"
            ),
        );
    }
    let xref = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", last_object + 1).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for offset in offsets.iter().take(last_object + 1).skip(1) {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            last_object + 1,
            xref
        )
        .as_bytes(),
    );
    pdf
}

fn push_polyline(out: &mut String, layer: &str, points: &[Point]) {
    let closed = points.len() > 2 && points.first() == points.last();
    let vertices = if closed { &points[..points.len() - 1] } else { points };
    out.push_str(&format!(
        "0
LWPOLYLINE
8
{layer}
90
{}
70
{}
",
        vertices.len(),
        if closed { 1 } else { 0 }
    ));
    for point in vertices {
        out.push_str(&format!("10
{:.3}
20
{:.3}
", point[0], point[1]));
    }
}

fn push_text(out: &mut String, layer: &str, position: Point, height: f64, text: &str) {
    let text = text.replace('\n', " ");
    out.push_str(&format!(
        "0
TEXT
8
{layer}
10
{:.3}
20
{:.3}
40
{:.3}
1
{}
",
        position[0], position[1], height, text
    ));
}

fn same_point(a: Point, b: Point) -> bool {
    (a[0] - b[0]).abs() < 0.000001 && (a[1] - b[1]).abs() < 0.000001
}

fn push_distinct(points: &mut Vec<Point>, point: Point) {
    if points.last().is_none_or(|last| !same_point(*last, point)) {
        points.push(point);
    }
}

fn cross(a: Point, b: Point) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}

fn mul(a: Point, scale: f64) -> Point {
    [a[0] * scale, a[1] * scale]
}

fn length(a: Point) -> f64 {
    a[0].hypot(a[1])
}

fn unit(a: Point) -> Point {
    let length = length(a);
    if length <= 0.000001 { [0., 0.] } else { [a[0] / length, a[1] / length] }
}

fn signed_area(points: &[Point]) -> f64 {
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .take(points.len())
        .map(|(a, b)| cross(*a, *b))
        .sum::<f64>()
        * 0.5
}

fn round_convex_corners(points: &[Point], radius: f64) -> Vec<Point> {
    if radius <= 0.000001 || points.len() < 3 {
        return points.to_vec();
    }
    let area = signed_area(points);
    let mut out = Vec::new();
    for index in 0..points.len() {
        let previous = points[(index + points.len() - 1) % points.len()];
        let current = points[index];
        let next = points[(index + 1) % points.len()];
        let incoming = sub(current, previous);
        let outgoing = sub(next, current);
        let incoming_length = length(incoming);
        let outgoing_length = length(outgoing);
        if incoming_length <= 0.000001 || outgoing_length <= 0.000001 {
            continue;
        }
        let turn = cross(incoming, outgoing);
        let convex = if area < 0. { turn < -0.000001 } else { turn > 0.000001 };
        if !convex {
            push_distinct(&mut out, current);
            continue;
        }

        let away_previous = mul(unit(incoming), -1.);
        let away_next = unit(outgoing);
        let dot = (away_previous[0] * away_next[0] + away_previous[1] * away_next[1]).clamp(-1., 1.);
        let angle = dot.acos();
        if angle <= 0.05 || angle >= std::f64::consts::PI - 0.01 {
            push_distinct(&mut out, current);
            continue;
        }
        let half_angle = angle * 0.5;
        let tangent_distance = (radius / half_angle.tan())
            .min(incoming_length * 0.45)
            .min(outgoing_length * 0.45);
        if tangent_distance < 0.05 {
            push_distinct(&mut out, current);
            continue;
        }
        let effective_radius = tangent_distance * half_angle.tan();
        let bisector = unit(add(away_previous, away_next));
        if length(bisector) <= 0.000001 {
            push_distinct(&mut out, current);
            continue;
        }
        let center = add(
            current,
            mul(bisector, effective_radius / half_angle.sin()),
        );
        let tangent_a = add(current, mul(away_previous, tangent_distance));
        let tangent_b = add(current, mul(away_next, tangent_distance));
        let vector_a = sub(tangent_a, center);
        let vector_b = sub(tangent_b, center);
        let delta = cross(vector_a, vector_b)
            .atan2(vector_a[0] * vector_b[0] + vector_a[1] * vector_b[1]);
        if delta.abs() <= 0.000001 {
            push_distinct(&mut out, current);
            continue;
        }
        let start_angle = vector_a[1].atan2(vector_a[0]);
        let steps = ((delta.abs() / (std::f64::consts::PI / 18.)).ceil() as usize).max(2);
        push_distinct(&mut out, tangent_a);
        for step in 1..=steps {
            let angle = start_angle + delta * step as f64 / steps as f64;
            push_distinct(
                &mut out,
                [
                    center[0] + effective_radius * angle.cos(),
                    center[1] + effective_radius * angle.sin(),
                ],
            );
        }
    }
    out
}

fn tuck_flap_edge(
    x: f64,
    y: f64,
    width: f64,
    depth: f64,
    direction: f64,
    clearance: f64,
) -> Vec<Point> {
    let inset = (width * 0.12)
        .min(depth * 0.6)
        .max(clearance + 0.25)
        .min(width * 0.3);
    let slot_width = (width * 0.22).min(width - inset * 2.).max(width * 0.1);
    let slot_depth = (depth * 0.18).min(6.);
    let center = x + width * 0.5;
    let yy = |value| y + direction * value;
    vec![
        [x + clearance, y],
        [x + inset, yy(depth)],
        [center - slot_width * 0.5, yy(depth)],
        [center - slot_width * 0.5, yy(depth - slot_depth)],
        [center + slot_width * 0.5, yy(depth - slot_depth)],
        [center + slot_width * 0.5, yy(depth)],
        [x + width - inset, yy(depth)],
        [x + width - clearance, y],
    ]
}

fn dust_flap_edge(
    x: f64,
    y: f64,
    width: f64,
    depth: f64,
    direction: f64,
    clearance: f64,
) -> Vec<Point> {
    let inner_width = (width - clearance * 2.).max(1.);
    let max_cut = inner_width * 0.45;
    let cut = (depth * 0.45)
        .min(width * 0.22)
        .min(max_cut)
        .max(clearance.min(max_cut));
    let yy = |value| y + direction * value;
    vec![
        [x + clearance, y],
        [x + clearance, yy(depth - cut)],
        [x + clearance + cut, yy(depth)],
        [x + width - clearance - cut, yy(depth)],
        [x + width - clearance, yy(depth - cut)],
        [x + width - clearance, y],
    ]
}

fn glue_flap_edge(x: f64, y0: f64, y1: f64, width: f64, chamfer: f64) -> Vec<Point> {
    vec![
        [x, y1],
        [x + width - chamfer, y1],
        [x + width, y1 - chamfer],
        [x + width, y0 + chamfer],
        [x + width - chamfer, y0],
        [x, y0],
    ]
}

fn orientation(a: Point, b: Point, c: Point) -> f64 {
    cross(sub(b, a), sub(c, a))
}

fn on_segment(a: Point, b: Point, p: Point) -> bool {
    p[0] >= a[0].min(b[0]) - 0.000001
        && p[0] <= a[0].max(b[0]) + 0.000001
        && p[1] >= a[1].min(b[1]) - 0.000001
        && p[1] <= a[1].max(b[1]) + 0.000001
        && orientation(a, b, p).abs() <= 0.000001
}

fn segments_intersect(a: Point, b: Point, c: Point, d: Point) -> bool {
    let o1 = orientation(a, b, c);
    let o2 = orientation(a, b, d);
    let o3 = orientation(c, d, a);
    let o4 = orientation(c, d, b);
    if o1 * o2 < 0. && o3 * o4 < 0. {
        return true;
    }
    (o1.abs() <= 0.000001 && on_segment(a, b, c))
        || (o2.abs() <= 0.000001 && on_segment(a, b, d))
        || (o3.abs() <= 0.000001 && on_segment(c, d, a))
        || (o4.abs() <= 0.000001 && on_segment(c, d, b))
}

fn validate_geometry(
    width: f64,
    height: f64,
    cut_paths: &[Vec<Point>],
    fold_lines: &[(Point, Point)],
) -> Result<(), String> {
    for path in cut_paths {
        if path.len() < 4 || !same_point(path[0], *path.last().unwrap()) {
            return Err("The cutting contour is not closed.".into());
        }
        if path.iter().any(|p| {
            !p[0].is_finite()
                || !p[1].is_finite()
                || p[0] < -0.001
                || p[1] < -0.001
                || p[0] > width + 0.001
                || p[1] > height + 0.001
        }) {
            return Err("The cutting contour contains points outside the sheet.".into());
        }
        if path
            .windows(2)
            .any(|pair| same_point(pair[0], pair[1]))
        {
            return Err("The cutting contour contains zero-length knife segments.".into());
        }
        let ring = &path[..path.len() - 1];
        if signed_area(ring).abs() < 1. {
            return Err("The cutting contour has no usable area.".into());
        }
        let count = ring.len();
        for first in 0..count {
            let a = ring[first];
            let b = ring[(first + 1) % count];
            for second in first + 1..count {
                if second == first + 1 || (first == 0 && second == count - 1) {
                    continue;
                }
                let c = ring[second];
                let d = ring[(second + 1) % count];
                if segments_intersect(a, b, c, d) {
                    return Err("The cutting contour intersects itself; reduce clearance or corner radius.".into());
                }
            }
        }
    }
    for (a, b) in fold_lines {
        for point in [a, b] {
            if !point[0].is_finite()
                || !point[1].is_finite()
                || point[0] < -0.001
                || point[1] < -0.001
                || point[0] > width + 0.001
                || point[1] > height + 0.001
            {
                return Err("A crease line falls outside the sheet.".into());
            }
        }
        if same_point(*a, *b) {
            return Err("The die layout contains a zero-length crease.".into());
        }
    }
    Ok(())
}
