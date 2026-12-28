#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{
    self, Align, Align2, Button, Color32, ColorImage, DragValue, FontId, Frame, Layout, Panel,
    Pos2, Rect, RichText, Sense, Slider, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui,
    Vec2, pos2, vec2,
};
use image::{ImageReader, Limits, RgbaImage};
use mockupcraft::{
    ArtworkCoverage, Badge, CARTON_PRESETS, EditHistory, Layer, MaterialPreset, Project, ReleaseInfo, Studio,
    TEMPLATES, solid_cuboid_stl,
};
use mockupcraft::i18n::{Language, face_name, tr};
mod review_dialog;
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

const ACCENT: Color32 = Color32::from_rgb(255, 155, 86);
const INK: Color32 = Color32::from_rgb(26, 30, 32);
const PANEL: Color32 = Color32::from_rgb(35, 40, 43);
const MUTED: Color32 = Color32::from_rgb(177, 186, 190);
const OUTPUT: u32 = 2048;
const PREVIEW_RENDER: u32 = 512;
const ART_PANEL_WIDTH: f32 = 266.;
const STUDIO_PANEL_WIDTH: f32 = 245.;
const PANEL_MARGIN: f32 = 18.;

#[derive(Clone, Copy)]
enum DielineFormat {
    Svg,
    Dxf,
    Pdf,
}

#[derive(Clone, Copy)]
enum ArtworkDrag {
    Move { offset: [f32; 2], start: Pos2 },
    Scale { scale: f32, distance: f32 },
    Rotate { angle: f32, pointer: f32 },
}

#[derive(Clone)]
enum UpdateState {
    Idle,
    Checking,
    UpToDate,
    Available(ReleaseInfo),
    Downloading(ReleaseInfo),
    Ready(ReleaseInfo, PathBuf),
    Failed(String),
}

enum UpdateMessage {
    Checked(Result<Option<ReleaseInfo>, String>),
    Downloaded(Result<PathBuf, String>),
}

fn cross2(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

fn coverage_name(coverage: ArtworkCoverage) -> &'static str {
    match coverage {
        ArtworkCoverage::Separate => "Separate faces",
        ArtworkCoverage::FrontRight => "Front + right",
        ArtworkCoverage::SideBand => "Side band",
        ArtworkCoverage::FullNet => "Six-face net",
    }
}

fn coverage_help(coverage: ArtworkCoverage) -> &'static str {
    match coverage {
        ArtworkCoverage::Separate => "Each face has its own image.",
        ArtworkCoverage::FrontRight => "One image continues from front onto right.",
        ArtworkCoverage::SideBand => "One image wraps around all four vertical faces.",
        ArtworkCoverage::FullNet => "One image covers all outer faces in the flat layout.",
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1260., 840.])
            .with_min_inner_size([970., 630.]),
        ..Default::default()
    };
    eframe::run_native(
        "MockupCraft",
        options,
        Box::new(|cc| {
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = PANEL;
            visuals.selection.bg_fill = Color32::from_rgb(138, 74, 36);
            visuals.widgets.active.bg_fill = ACCENT;
            visuals.override_text_color = Some(Color32::from_rgb(238, 241, 241));
            cc.egui_ctx.set_theme(egui::Theme::Dark);
            cc.egui_ctx.all_styles_mut(|style| {
                style.visuals = visuals.clone();
                style.spacing.item_spacing = vec2(8., 9.);
                style.spacing.interact_size.y = 26.;
                style.spacing.slider_width = 118.;
            });
            let mut app = App::new();
            app.start_update_check();
            Ok(Box::new(app))
        }),
    )
}

struct App {
    scene: Studio,
    active: usize,
    preview: Option<TextureHandle>,
    flat: Vec<TextureHandle>,
    backdrop: [u8; 3],
    status: String,
    export: Option<mpsc::Receiver<Result<String, String>>>,
    project: Project,
    project_path: Option<PathBuf>,
    variant_name: String,
    dirty: bool,
    recovery_pending: Option<Instant>,
    recovery_active: bool,
    suppress_dirty_frame: bool,
    history: EditHistory<Studio>,
    undo_in_frame: bool,
    language: Language,
    template_open: bool,
    template_brand: String,
    template_product: String,
    template_previews: HashMap<usize, TextureHandle>,
    artwork_drag: Option<ArtworkDrag>,
    update_rx: Option<mpsc::Receiver<UpdateMessage>>,
    update_state: UpdateState,
    update_open: bool,
    review: Option<review_dialog::ReviewDialog>,
    link_dimensions: bool,
}

fn proportional_dimensions(original: [f64; 3], source: usize, value: f64) -> [f64; 3] {
    let base = original[source];
    if base <= f64::EPSILON {
        return original;
    }
    let ratio = value / base;
    let mut scaled = original.map(|dimension| (dimension * ratio).clamp(5., 2000.));
    scaled[source] = value;
    scaled
}

fn section(ui: &mut Ui, language: Language, label: &str) {
    ui.add_space(3.);
    localized_horizontal(ui, language, |ui| {
        ui.label(RichText::new(label).size(12.).strong().color(MUTED));
    });
}

fn localized_horizontal<R>(
    ui: &mut Ui,
    language: Language,
    add_contents: impl FnOnce(&mut Ui) -> R,
) {
    if language.rtl() {
        let size = vec2(
            ui.available_size_before_wrap().x,
            ui.spacing().interact_size.y,
        );
        ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), add_contents);
    } else {
        ui.horizontal(add_contents);
    }
}

fn fixed_panel(ui: &mut Ui, rect: Rect, id_salt: &str, add_contents: impl FnOnce(&mut Ui)) {
    ui.painter().rect_filled(rect, 0, PANEL);
    let inner = rect.shrink2(Vec2::splat(PANEL_MARGIN));
    let mut panel_ui = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(id_salt)
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );
    panel_ui.shrink_clip_rect(inner);
    egui::ScrollArea::vertical().show(&mut panel_ui, add_contents);
}

fn image_texture(ui: &Ui, img: &RgbaImage) -> TextureHandle {
    let pixels = ColorImage::from_rgba_unmultiplied(
        [img.width() as usize, img.height() as usize],
        img.as_raw(),
    );
    ui.ctx()
        .load_texture("Carton", pixels, TextureOptions::LINEAR)
}

fn load_art(path: &Path) -> Result<RgbaImage, String> {
    let mut reader = ImageReader::open(path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    reader
        .decode()
        .map(|image| image.into_rgba8())
        .map_err(|_| "Cannot read artwork. Use PNG or JPEG up to 8192 px per side.".into())
}

fn write_update_installer(filename: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let safe_name = !filename.is_empty()
        && filename != "."
        && filename != ".."
        && filename.len() <= 160
        && filename.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_')
        });
    if !safe_name {
        return Err("The release installer filename is not safe to write.".into());
    }
    let dir = std::env::temp_dir().join("MockupCraft-updates");
    std::fs::create_dir_all(&dir)
        .map_err(|error| format!("Cannot create the update folder: {error}"))?;
    let path = dir.join(filename);
    std::fs::write(&path, bytes)
        .map_err(|error| format!("Cannot save the downloaded installer: {error}"))?;
    Ok(path)
}

#[cfg(windows)]
fn windows_installed_copy() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return true;
    };
    let Some(dir) = exe.parent() else {
        return true;
    };
    std::fs::read_dir(dir)
        .map(|entries| {
            entries.filter_map(Result::ok).any(|entry| {
                let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                name.starts_with("unins") && name.ends_with(".exe")
            })
        })
        .unwrap_or(true)
}

#[cfg(not(windows))]
fn windows_installed_copy() -> bool {
    true
}

fn mockupcraft_dir() -> PathBuf {
    let root = std::env::var("APPDATA")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|_| std::env::var("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|_| std::env::temp_dir());
    root.join("MockupCraft")
}

fn recovery_file() -> PathBuf {
    mockupcraft_dir().join("recovery.mcproj")
}

fn language_file() -> PathBuf {
    mockupcraft_dir().join("language.txt")
}

fn load_language() -> Language {
    match std::fs::read_to_string(language_file()).as_deref() {
        Ok("ar") => Language::Arabic,
        _ => Language::English,
    }
}

fn save_language(language: Language) {
    let _ = std::fs::create_dir_all(mockupcraft_dir());
    let code = match language {
        Language::English => "en",
        Language::Arabic => "ar",
    };
    let _ = std::fs::write(language_file(), code);
}


struct ArtworkOverlay {
    transform: mockupcraft::ArtworkTransform,
    corners: Vec<Pos2>,
    outline: Vec<Pos2>,
    rotate_anchor: Option<Pos2>,
    rotate_handle: Option<Pos2>,
}

fn clip_polygon_axis(points: &[[f32; 2]], axis: usize, boundary: f32, keep_greater: bool) -> Vec<[f32; 2]> {
    if points.is_empty() {
        return Vec::new();
    }
    let inside = |point: [f32; 2]| if keep_greater { point[axis] >= boundary } else { point[axis] <= boundary };
    let mut output = Vec::new();
    let mut previous = *points.last().unwrap();
    let mut previous_inside = inside(previous);
    for current in points.iter().copied() {
        let current_inside = inside(current);
        if current_inside != previous_inside {
            let delta = current[axis] - previous[axis];
            if delta.abs() > 1e-6 {
                let t = (boundary - previous[axis]) / delta;
                let mut intersection = previous;
                intersection[axis] = boundary;
                intersection[1 - axis] = previous[1 - axis] + (current[1 - axis] - previous[1 - axis]) * t;
                output.push(intersection);
            }
        }
        if current_inside {
            output.push(current);
        }
        previous = current;
        previous_inside = current_inside;
    }
    output
}

fn clip_polygon_rect(points: &[[f32; 2]], width: f32, height: f32) -> Vec<[f32; 2]> {
    let points = clip_polygon_axis(points, 0, 0., true);
    let points = clip_polygon_axis(&points, 0, width, false);
    let points = clip_polygon_axis(&points, 1, 0., true);
    clip_polygon_axis(&points, 1, height, false)
}

fn artwork_overlay(
    scene: &Studio,
    active: usize,
    face: &mockupcraft::Face,
    rect: Rect,
    edge: f32,
) -> Option<ArtworkOverlay> {
    let transform = scene.artwork_transform(active)?;
    let size = vec2(transform.face_size[0], transform.face_size[1]);
    let project = |mm: [f32; 2]| {
        let uv = vec2(mm[0] / size.x, mm[1] / size.y);
        rect.min + (face.origin + face.across * uv.x + face.down * uv.y) * edge
    };
    let clip_shared = scene.coverage != ArtworkCoverage::Separate;
    let outline_mm = if clip_shared {
        clip_polygon_rect(&transform.polygon, transform.face_size[0], transform.face_size[1])
    } else {
        transform.polygon.to_vec()
    };
    let outline = outline_mm.iter().map(|mm| project(*mm)).collect::<Vec<_>>();
    let corners = transform
        .polygon
        .iter()
        .map(|mm| project(*mm))
        .collect::<Vec<_>>();
    let top_mm = [
        (transform.polygon[0][0] + transform.polygon[1][0]) * 0.5,
        (transform.polygon[0][1] + transform.polygon[1][1]) * 0.5,
    ];
    let top = project(top_mm);
    let first = project(transform.polygon[0]);
    let second = project(transform.polygon[1]);
    let along = second - first;
    let mut outward = if along.length_sq() > 0.01 {
        vec2(along.y, -along.x).normalized()
    } else {
        vec2(0., -1.)
    };
    if outward.dot(face.down) > 0. {
        outward = -outward;
    }
    let (rotate_anchor, rotate_handle) = (Some(top), Some(top + outward * 30.));
    Some(ArtworkOverlay {
        transform,
        corners,
        outline,
        rotate_anchor,
        rotate_handle,
    })
}

fn face_point_mm(
    face: &mockupcraft::Face,
    transform: &mockupcraft::ArtworkTransform,
    pointer: Pos2,
    rect: Rect,
    edge: f32,
) -> Option<Vec2> {
    let uv = face.uv((pointer - rect.min) / edge)?;
    Some(vec2(
        uv.x * transform.face_size[0],
        uv.y * transform.face_size[1],
    ))
}

fn face_point_mm_unclamped(
    face: &mockupcraft::Face,
    transform: &mockupcraft::ArtworkTransform,
    pointer: Pos2,
    rect: Rect,
    edge: f32,
) -> Option<Vec2> {
    let delta = (pointer - rect.min) / edge - face.origin;
    let det = cross2(face.across, face.down);
    if det.abs() <= 0.000001 {
        return None;
    }
    let u = cross2(delta, face.down) / det;
    let v = cross2(face.across, delta) / det;
    Some(vec2(
        u * transform.face_size[0],
        v * transform.face_size[1],
    ))
}

fn begin_artwork_drag(
    scene: &Studio,
    active: usize,
    face: &mockupcraft::Face,
    pointer: Pos2,
    rect: Rect,
    edge: f32,
) -> Option<ArtworkDrag> {
    let overlay = artwork_overlay(scene, active, face, rect, edge)?;
    let transform = &overlay.transform;
    let point = face_point_mm_unclamped(face, transform, pointer, rect, edge)?;
    let center = Vec2::from(transform.center);
    if let Some(rotate_handle) = overlay.rotate_handle
        && pointer.distance(rotate_handle) <= 15.
    {
        let delta = point - center;
        return (delta.length_sq() > 0.01).then_some(ArtworkDrag::Rotate {
            angle: scene.layers[scene.layer_id(active)].angle,
            pointer: delta.y.atan2(delta.x).to_degrees(),
        });
    }
    if overlay.corners.iter().any(|corner| pointer.distance(*corner) <= 14.) {
        let distance = (point - center).length();
        return (distance > 0.1).then_some(ArtworkDrag::Scale {
            scale: scene.layers[scene.layer_id(active)].scale,
            distance,
        });
    }
    // Once a face is the active artwork container, dragging anywhere on that
    // face moves the layer. This matches the Photoshop/Illustrator move-tool
    // model and avoids forcing designers to hunt for visible ink pixels. Handle
    // drags may leave the trim bounds, but a plain move still starts only on
    // the face itself so empty canvas space remains available for orbiting.
    face_point_mm(face, transform, pointer, rect, edge).map(|_| ArtworkDrag::Move {
        offset: scene.layers[scene.layer_id(active)].offset,
        start: pointer,
    })
}


fn reference_color(kind: mockupcraft::ReferenceKind) -> Color32 {
    match kind {
        mockupcraft::ReferenceKind::Cut => Color32::from_rgba_unmultiplied(255, 55, 65, 220),
        mockupcraft::ReferenceKind::Crease => Color32::from_rgba_unmultiplied(35, 210, 125, 210),
        mockupcraft::ReferenceKind::Bleed => Color32::from_rgba_unmultiplied(220, 65, 220, 180),
        mockupcraft::ReferenceKind::Safe => Color32::from_rgba_unmultiplied(255, 178, 45, 190),
        mockupcraft::ReferenceKind::Glue => Color32::from_rgba_unmultiplied(75, 145, 255, 170),
        mockupcraft::ReferenceKind::Dimension => Color32::from_rgba_unmultiplied(170, 176, 184, 130),
        mockupcraft::ReferenceKind::Other => Color32::from_rgba_unmultiplied(95, 205, 255, 160),
    }
}

fn draw_diecut_reference(ui: &Ui, area: Rect, reference: &mockupcraft::DiecutReference, language: Language) {
    let usable = vec2((area.width() - 8.).max(1.), (area.height() - 8.).max(1.));
    let base = (usable.x / reference.width as f32).min(usable.y / reference.height as f32);
    let zoom = base * reference.scale as f32;
    let center = area.center() + vec2(reference.offset[0] as f32 * base, reference.offset[1] as f32 * base);
    let origin = center - vec2(reference.width as f32, reference.height as f32) * zoom * 0.5;
    let painter = ui.painter().with_clip_rect(area);
    for path in &reference.paths {
        let mut points = path
            .points
            .iter()
            .map(|point| origin + vec2(point[0] as f32, point[1] as f32) * zoom)
            .collect::<Vec<_>>();
        if path.closed && points.first() != points.last()
            && let Some(first) = points.first().copied()
        {
            points.push(first);
        }
        if points.len() > 1 {
            let color = path.color.map_or_else(
                || reference_color(path.kind),
                |[r, g, b]| Color32::from_rgba_unmultiplied(r, g, b, 225),
            );
            painter.add(egui::Shape::line(points, (0.85, color)));
        }
    }
    painter.text(
        area.left_top() + vec2(5., 12.),
        egui::Align2::LEFT_CENTER,
        tr(language, "diecut reference only"),
        egui::FontId::monospace(9.5),
        Color32::from_rgba_unmultiplied(95, 205, 255, 210),
    );
}

impl App {
    fn new() -> Self {
        let recovered = recovery_file()
            .exists()
            .then(|| Project::load(&recovery_file()).ok())
            .flatten();
        let recovered_work = recovered.is_some();
        let language = load_language();
        let (project, status) = if let Some(project) = recovered {
            (project, tr(language, "Recovered autosaved work").to_owned())
        } else {
            (
                Project::from_scene(Studio::sample(), 0),
                tr(language, "Sample carton   /   Sora Coffee").to_owned(),
            )
        };
        let scene = project.current_scene();
        let backdrop = scene.background.unwrap_or([239, 236, 228]);
        let active = project.active_face();
        let variant_name = project.current_name().to_owned();
        Self {
            scene,
            active,
            preview: None,
            flat: vec![],
            backdrop,
            status,
            export: None,
            project,
            project_path: None,
            variant_name,
            dirty: recovered_work,
            recovery_pending: None,
            recovery_active: recovered_work,
            suppress_dirty_frame: false,
            history: EditHistory::default(),
            undo_in_frame: false,
            language,
            template_open: false,
            template_brand: String::new(),
            template_product: String::new(),
            template_previews: HashMap::new(),
            artwork_drag: None,
            update_rx: None,
            update_state: UpdateState::Idle,
            update_open: false,
            review: None,
            link_dimensions: false,
        }
    }
    fn set_language(&mut self, language: Language) {
        if self.language != language {
            self.language = language;
            save_language(language);
        }
    }

    fn start_update_check(&mut self) {
        if self.update_rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let result = mockupcraft::check_latest_release(env!("CARGO_PKG_VERSION"));
            let _ = tx.send(UpdateMessage::Checked(result));
        });
        self.update_rx = Some(rx);
        self.update_state = UpdateState::Checking;
    }

    fn start_update_download(&mut self, release: ReleaseInfo) {
        if self.update_rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let thread_release = release.clone();
        thread::spawn(move || {
            let result = mockupcraft::download_windows_installer(&thread_release)
                .and_then(|(filename, bytes)| write_update_installer(&filename, &bytes));
            let _ = tx.send(UpdateMessage::Downloaded(result));
        });
        self.update_rx = Some(rx);
        self.update_state = UpdateState::Downloading(release);
    }

    fn poll_update(&mut self) {
        let received = self
            .update_rx
            .as_ref()
            .map(|rx| rx.try_recv());
        match received {
            Some(Ok(UpdateMessage::Checked(result))) => {
                self.update_rx = None;
                match result {
                    Ok(Some(release)) => {
                        self.status = format!(
                            "{}: {} → {}",
                            tr(self.language, "Update available"),
                            env!("CARGO_PKG_VERSION"),
                            release.version
                        );
                        self.update_state = UpdateState::Available(release);
                        self.update_open = true;
                    }
                    Ok(None) => {
                        self.update_state = UpdateState::UpToDate;
                        if self.update_open {
                            self.status = tr(self.language, "MockupCraft is up to date").into();
                        }
                    }
                    Err(error) => {
                        self.update_state = UpdateState::Failed(error);
                        if self.update_open {
                            self.status = tr(self.language, "The update could not be completed").into();
                        }
                    }
                }
            }
            Some(Ok(UpdateMessage::Downloaded(result))) => {
                self.update_rx = None;
                match result {
                    Ok(path) => {
                        if let UpdateState::Downloading(release) = self.update_state.clone() {
                            self.status = tr(self.language, "Installer downloaded and verified").into();
                            self.update_state = UpdateState::Ready(release, path);
                        }
                    }
                    Err(error) => {
                        self.update_state = UpdateState::Failed(error);
                        self.status = tr(self.language, "The update download failed").into();
                    }
                }
            }
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                self.update_rx = None;
                if matches!(self.update_state, UpdateState::Checking | UpdateState::Downloading(_)) {
                    self.update_state = UpdateState::Failed("The update worker stopped unexpectedly.".into());
                }
            }
            Some(Err(mpsc::TryRecvError::Empty)) | None => {}
        }
    }

    fn sync_project(&mut self) {
        let name = self.variant_name.trim();
        if !name.is_empty() {
            self.project.rename_current(name.to_owned());
        }
        self.project
            .replace_current_scene(self.scene.clone(), self.active);
    }

    fn adopt_project(&mut self, project: Project, path: Option<PathBuf>, status: String) {
        self.project = project;
        self.scene = self.project.current_scene();
        self.active = self.project.active_face();
        self.variant_name = self.project.current_name().to_owned();
        self.backdrop = self.scene.background.unwrap_or(self.backdrop);
        self.project_path = path;
        self.preview = None;
        self.flat.clear();
        self.history.clear();
        self.recovery_pending = None;
        self.recovery_active = false;
        self.dirty = false;
        self.suppress_dirty_frame = true;
        self.status = status;
    }

    fn save_project(&mut self, save_as: bool) -> bool {
        self.sync_project();
        let mut path = if !save_as && let Some(path) = &self.project_path {
            path.clone()
        } else {
            let Some(path) = FileDialog::new()
                .add_filter("MockupCraft project", &["mcproj"])
                .set_file_name("carton.mcproj")
                .save_file()
            else {
                return false;
            };
            path
        };
        if path.extension().is_none() {
            path.set_extension("mcproj");
        }
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("mcproj"))
        {
            self.status = "Choose a .mcproj filename.".into();
            return false;
        }
        match self.project.save(&path) {
            Ok(()) => {
                self.project_path = Some(path.clone());
                self.dirty = false;
                self.recovery_pending = None;
                self.recovery_active = false;
                let _ = std::fs::remove_file(recovery_file());
                self.status = format!("Saved project {}", path.display());
                true
            }
            Err(e) => {
                self.status = format!("Project save failed: {e}");
                false
            }
        }
    }

    fn confirm_discard(&mut self, action: &str) -> bool {
        if !self.dirty {
            return true;
        }
        let (title, description) = if self.language.rtl() {
            let action_ar = match action {
                "closing MockupCraft" => "إغلاق البرنامج",
                "opening another project" => "فتح مشروع آخر",
                "starting a new project" => "بدء مشروع جديد",
                _ => "المتابعة",
            };
            (
                "مشروع موك أب كرافت غير محفوظ".to_owned(),
                format!("هل تحفظ المشروع الحالي قبل {action_ar}؟ اختر لا لحذف التعديلات غير المحفوظة."),
            )
        } else {
            (
                "Unsaved MockupCraft project".to_owned(),
                format!(
                    "Save the current project before {action}? Choose No to discard unsaved changes."
                ),
            )
        };
        let choice = MessageDialog::new()
            .set_level(MessageLevel::Warning)
            .set_title(title)
            .set_description(description)
            .set_buttons(MessageButtons::YesNoCancel)
            .show();
        match choice {
            MessageDialogResult::Yes => self.save_project(false),
            MessageDialogResult::No => true,
            _ => false,
        }
    }

    fn open_project(&mut self) {
        if !self.confirm_discard("opening another project") {
            return;
        }
        let Some(path) = FileDialog::new()
            .add_filter("MockupCraft project", &["mcproj"])
            .pick_file()
        else {
            return;
        };
        match Project::load(&path) {
            Ok(project) => {
                let status = format!("Opened {}", path.display());
                self.adopt_project(project, Some(path), status);
                self.recovery_active = false;
                let _ = std::fs::remove_file(recovery_file());
            }
            Err(e) => self.status = e,
        }
    }

    fn new_project(&mut self) {
        if !self.confirm_discard("starting a new project") {
            return;
        }
        let scene = Studio::default();
        let project = Project::from_scene(scene, 0);
        self.adopt_project(project, None, tr(self.language, "New blank carton").into());
        let _ = std::fs::remove_file(recovery_file());
        self.dirty = true;
        self.recovery_pending = Some(Instant::now());
    }

    fn write_recovery(&mut self) {
        let path = recovery_file();
        if let Some(parent) = path.parent()
            && std::fs::create_dir_all(parent).is_err()
        {
            return;
        }
        self.sync_project();
        match self.project.save(&path) {
            Ok(()) => self.recovery_active = true,
            Err(error) => self.status = format!("Autosave failed: {error}"),
        }
    }

    fn switch_variant(&mut self, index: usize) {
        if index == self.project.current_variant() {
            return;
        }
        self.sync_project();
        if self.project.select_variant(index) {
            self.scene = self.project.current_scene();
            self.active = self.project.active_face();
            self.variant_name = self.project.current_name().to_owned();
            self.backdrop = self.scene.background.unwrap_or(self.backdrop);
            self.preview = None;
            self.flat.clear();
            self.history.clear();
            self.dirty = true;
            self.recovery_pending = Some(Instant::now());
            self.status = format!("Variant {}", self.project.current_name());
        }
    }

    fn duplicate_variant(&mut self) {
        self.sync_project();
        let name = format!("{} copy", self.project.current_name());
        self.project.duplicate_current(&name);
        self.variant_name = name;
        self.dirty = true;
        self.recovery_pending = Some(Instant::now());
        self.status = tr(self.language, "Duplicated variant").into();
    }

    fn import(&mut self, path: &Path) {
        match load_art(path) {
            Ok(img) => {
                self.scene.place(self.active, img);
                self.status = format!("Placed artwork on {}", face_name(self.language, self.active));
            }
            Err(e) => self.status = e,
        }
    }

    fn load_library_diecut(&mut self, entry: mockupcraft::DiecutLibraryEntry) {
        match mockupcraft::reverse_tuck_reference(entry.dimensions[0], entry.dimensions[1], entry.dimensions[2]) {
            Ok(reference) => {
                self.scene.diecut = Some(reference);
                self.scene.construction = mockupcraft::Construction::StraightTuck;
                self.scene.dimensions = entry.dimensions;
                self.preview = None;
                self.flat.clear();
                self.status = format!("{} / {}", tr(self.language, "Loaded diecut library reference"), entry.name);
            }
            Err(error) => self.status = error,
        }
    }

    fn import_reverse_tuck_sheet(&mut self, path: &Path) {
        let Some(reference) = self.scene.diecut.clone() else {
            self.status = tr(self.language, "Import a reverse-tuck diecut first").into();
            return;
        };
        let result = load_art(path).and_then(|image| mockupcraft::bake_reverse_tuck_artwork(&reference, &image));
        match result {
            Ok(bake) => {
                self.scene.construction = mockupcraft::Construction::StraightTuck;
                self.scene.dimensions = bake.dimensions;
                self.scene.layers = Default::default();
                self.scene.coverage = ArtworkCoverage::Separate;
                self.active = 0;
                for (face, image) in bake.faces {
                    self.scene.place(face, image);
                }
                self.preview = None;
                self.flat.clear();
                self.status = format!(
                    "{} / {:.1} x {:.1} x {:.1} mm",
                    tr(self.language, "Reverse-tuck artwork applied"),
                    bake.dimensions[0], bake.dimensions[1], bake.dimensions[2]
                );
            }
            Err(error) => self.status = error,
        }
    }

    fn import_diecut(&mut self, path: &Path) {
        let result = std::fs::metadata(path)
            .map_err(|e| format!("Cannot open diecut reference: {e}"))
            .and_then(|metadata| {
                if metadata.len() as usize > mockupcraft::MAX_REFERENCE_FILE_BYTES {
                    Err("Diecut reference files are limited to 20 MB.".into())
                } else {
                    std::fs::read(path).map_err(|e| format!("Cannot open diecut reference: {e}"))
                }
            })
            .and_then(|bytes| {
                let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("diecut");
                let extension = path.extension().and_then(|extension| extension.to_str()).unwrap_or("");
                mockupcraft::DiecutReference::from_bytes(name, extension, &bytes)
            });
        match result {
            Ok(reference) => {
                self.status = format!(
                    "{} {} / {:.1} x {:.1} mm",
                    tr(self.language, "Imported diecut reference"),
                    reference.name, reference.width, reference.height
                );
                self.scene.diecut = Some(reference);
            }
            Err(error) => self.status = error,
        }
    }
    fn export_fold_strip(&mut self) {
        let Some(mut path) = FileDialog::new()
            .add_filter("PNG", &["png"])
            .set_file_name("folding-process.png")
            .save_file()
        else {
            return;
        };
        if path.extension().is_none() {
            path.set_extension("png");
        }
        let sheet = self.scene.fold_contact_sheet(512);
        let mut bytes = std::io::Cursor::new(Vec::new());
        self.status = match sheet.write_to(&mut bytes, image::ImageFormat::Png) {
            Ok(()) => match craft_atomic::atomic_write(&path, &bytes.into_inner()) {
                Ok(()) => format!("Saved {}", path.display()),
                Err(error) => format!("Export failed: {error}"),
            },
            Err(error) => format!("Export failed: {error}"),
        };
    }

    fn export_dieline(&mut self, kind: DielineFormat) {
        let (format, extension) = match kind {
            DielineFormat::Svg => ("SVG", "svg"),
            DielineFormat::Dxf => ("DXF", "dxf"),
            DielineFormat::Pdf => ("PDF", "pdf"),
        };
        let Some(mut path) = FileDialog::new()
            .add_filter(format, &[extension])
            .set_file_name(format!("carton.{extension}"))
            .save_file()
        else {
            return;
        };
        if path.extension().is_none() {
            path.set_extension(extension);
        }
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
        {
            self.status = format!("Choose a .{extension} filename.");
            return;
        }
        match self.scene.dieline() {
            Ok(dieline) => {
                let bytes = match kind {
                    DielineFormat::Svg => dieline.svg().into_bytes(),
                    DielineFormat::Dxf => dieline.dxf().into_bytes(),
                    DielineFormat::Pdf => dieline.pdf(),
                };
                match craft_atomic::atomic_write(&path, &bytes) {
                    Ok(()) => {
                        self.status = format!("Saved {}", path.display());
                        if let Some(warning) = dieline.warnings.first() {
                            self.status.push_str(&format!(" / {warning}"));
                        }
                    }
                    Err(e) => self.status = format!("{format} export failed: {e}"),
                }
            }
            Err(e) => self.status = e,
        }
    }

    fn export_stl(&mut self) {
        let Some(mut path) = FileDialog::new()
            .add_filter("STL", &["stl"])
            .set_file_name("carton.stl")
            .save_file()
        else {
            return;
        };
        if path.extension().is_none() {
            path.set_extension("stl");
        }
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("stl"))
        {
            self.status = "Choose a .stl filename.".into();
            return;
        }
        match solid_cuboid_stl(
            self.scene.dimensions[0],
            self.scene.dimensions[1],
            self.scene.dimensions[2],
        )
        .map_err(|e| e.to_string())
        .and_then(|bytes| {
            craft_atomic::atomic_write(&path, &bytes)
                .map_err(|e| e.to_string())
                .map(|()| format!("Saved {}", path.display()))
        }) {
            Ok(status) => self.status = status,
            Err(e) => self.status = format!("STL export failed: {e}"),
        }
    }

    fn export_png(&mut self, ui: &Ui) {
        let Some(mut path) = FileDialog::new()
            .add_filter("PNG", &["png"])
            .set_file_name("carton.png")
            .save_file()
        else {
            return;
        };
        if path.extension().is_none() {
            path.set_extension("png");
        }
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
        {
            self.status = "Choose a .png filename.".into();
            return;
        }
        let scene = self.scene.clone();
        let (tx, rx) = mpsc::channel();
        self.export = Some(rx);
        self.status = "Rendering PNG...".into();
        let ctx = ui.ctx().clone();
        thread::spawn(move || {
            let result = scene
                .png(OUTPUT)
                .map_err(|e| e.to_string())
                .and_then(|bytes| {
                    craft_atomic::atomic_write(&path, &bytes).map_err(|e| e.to_string())
                })
                .map(|()| format!("Saved {}", path.display()));
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
    fn undo(&mut self) {
        self.undo_in_frame = true;
        if let Some(previous) = self.history.undo() {
            self.scene = previous;
            self.flat.clear();
            self.preview = None;
            self.status = tr(self.language, "Undid last change").into();
        }
    }
    fn header(&mut self, ui: &mut Ui) {
        let lang = self.language;
        if let Some(rx) = &self.export {
            match rx.try_recv() {
                Ok(result) => {
                    self.status = result.unwrap_or_else(|e| format!("Export failed: {e}"));
                    self.export = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.status = "Export interrupted.".into();
                    self.export = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        ui.horizontal_centered(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(29., 30.), Sense::hover());
            let c = r.center();
            let points = [
                (0., -14.),
                (13., -7.),
                (13., 7.),
                (0., 14.),
                (-13., 7.),
                (-13., -7.),
            ]
            .map(|(x, y)| c + vec2(x, y));
            ui.painter().add(egui::Shape::convex_polygon(
                points.to_vec(),
                ACCENT,
                Stroke::NONE,
            ));
            for i in [1, 3, 5] {
                ui.painter().line_segment([c, points[i]], (2., INK));
            }
            ui.label(RichText::new("MockupCraft").strong().size(20.));
            ui.separator();
            ui.label(RichText::new(tr(lang, "Carton studio")).color(MUTED));
            if ui
                .add_enabled(!self.history.is_empty(), Button::new(tr(lang, "Undo")))
                .on_hover_text("Ctrl+Z")
                .clicked()
            {
                self.undo();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let export = Button::new(RichText::new(tr(lang, "Export PNG")).strong().color(INK))
                    .fill(ACCENT)
                    .min_size(vec2(125., 34.));
                if ui.add_enabled(self.export.is_none(), export).clicked() {
                    self.export_png(ui);
                }
                if ui.button(tr(lang, "Save")).clicked() {
                    self.save_project(false);
                }
                if ui.button(tr(lang, "Save As")).clicked() {
                    self.save_project(true);
                }
                if ui.button(tr(lang, "Open")).clicked() {
                    self.open_project();
                }
                if ui.button(tr(lang, "New")).clicked() {
                    self.new_project();
                }
                if ui.button(tr(lang, "Templates")).clicked() {
                    self.template_open = true;
                }
                let update_waiting = matches!(
                    self.update_state,
                    UpdateState::Available(_) | UpdateState::Ready(_, _)
                );
                let update_text = if update_waiting {
                    RichText::new(tr(lang, "Update")).strong().color(ACCENT)
                } else {
                    RichText::new(tr(lang, "Update"))
                };
                if ui.button(update_text).clicked() {
                    self.update_open = true;
                    if matches!(self.update_state, UpdateState::Idle) {
                        self.start_update_check();
                    }
                }
                if ui
                    .selectable_label(self.language == Language::Arabic, "العربية")
                    .clicked()
                {
                    self.set_language(Language::Arabic);
                }
                if ui
                    .selectable_label(self.language == Language::English, "English")
                    .clicked()
                {
                    self.set_language(Language::English);
                }
                if ui.available_width() > 95. {
                    ui.label(RichText::new("2048 x 2048 px").color(MUTED));
                }
            });
        });
    }
    fn layout_map(&mut self, ui: &mut Ui) {
        let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 154.), Sense::hover());
        let bounds = self.scene.net_size();
        let k = (area.width() / bounds.x).min(area.height() / bounds.y);
        let start = area.center() - bounds * k * 0.5;
        let offsets: [Vec2; 6] = std::array::from_fn(|face| self.scene.net_offset(face));
        if self.flat.is_empty() {
            for id in 0..6 {
                let sz = self.scene.face_size(id);
                let dims = (sz * (240. / sz.max_elem())).max(Vec2::splat(1.));
                let (tw, th) = (dims.x as u32, dims.y as u32);
                let pixels = RgbaImage::from_fn(tw, th, |x, y| {
                    let [r, g, b] = self.scene.paper(
                        id,
                        (x as f32 + 0.5) / tw as f32,
                        (y as f32 + 0.5) / th as f32,
                    );
                    image::Rgba([r, g, b, 255])
                });
                self.flat.push(image_texture(ui, &pixels));
            }
        }
        for (id, offset) in offsets.into_iter().enumerate() {
            if !self.scene.construction.has_face(id) {
                continue;
            }
            let r = Rect::from_min_size(start + offset * k, self.scene.face_size(id) * k);
            let response = ui
                .interact(r, ui.scope_id().with(id), Sense::click_and_drag())
                .on_hover_text(face_name(self.language, id));
            if response.clicked() {
                self.active = id;
            }
            if response.dragged() && id == self.active {
                let layer_id = self.scene.layer_id(id);
                if self.scene.layers[layer_id].image.is_some() {
                    let motion = response.drag_delta() / k;
                    self.scene.layers[layer_id].offset[0] += motion.x;
                    self.scene.layers[layer_id].offset[1] += motion.y;
                }
            }
            ui.painter().image(
                self.flat[id].id(),
                r,
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::WHITE,
            );
            ui.painter()
                .rect_stroke(r, 0, (1., INK), StrokeKind::Inside);
            if self.active == id || response.hovered() {
                ui.painter()
                    .rect_stroke(r, 0, (3., ACCENT), StrokeKind::Inside);
            }
            if let Some(check) = self.scene.artwork_print_check(id) {
                let safe = r.shrink(k * self.scene.safe_margin as f32);
                if id == self.active && safe.is_positive() {
                    ui.painter().rect_stroke(
                        safe,
                        0,
                        (1., Color32::from_rgb(33, 188, 171)),
                        StrokeKind::Inside,
                    );
                }
                let edges = [
                    [r.left_top(), r.left_bottom()],
                    [r.right_top(), r.right_bottom()],
                    [r.left_top(), r.right_top()],
                    [r.left_bottom(), r.right_bottom()],
                ];
                for (edge, flag) in edges.into_iter().zip(check.flagged) {
                    if flag {
                        ui.painter()
                            .line_segment(edge, (2., Color32::from_rgb(255, 65, 90)));
                    }
                }
            }
        }
        if let Some(reference) = self.scene.diecut.as_ref().filter(|reference| reference.visible) {
            draw_diecut_reference(ui, area, reference, self.language);
        }
    }
    fn artwork(&mut self, ui: &mut Ui) {
        let lang = self.language;
        egui::ComboBox::from_id_salt("construction")
            .selected_text(tr(lang, self.scene.construction.name()))
            .show_ui(ui, |ui| {
                for kind in mockupcraft::Construction::ALL {
                    ui.selectable_value(&mut self.scene.construction, kind, tr(lang, kind.name()));
                }
            });
        if !self.scene.construction.has_face(self.active) {
            self.active = 0;
        }
        section(ui, lang, tr(lang, "CARTON   /   OUTSIDE SIZE"));
        let original_dimensions = self.scene.dimensions;
        let mut proportional = None;
        localized_horizontal(ui, lang, |ui| {
            let (r, _) = ui.allocate_exact_size(vec2(83., 108.), Sense::hover());
            let p = ui.painter();
            let a = r.left_top() + vec2(4., 28.);
            let w = vec2(41., 0.);
            let d = vec2(20., -14.);
            let h = vec2(0., 60.);
            for (o, u, v) in [(a, w, h), (a, w, d), (a + w, d, h)] {
                p.add(egui::Shape::closed_line(
                    vec![o, o + u, o + u + v, o + v],
                    (1.3, MUTED),
                ));
            }
            for (label, pos) in [
                ("W", a + w * 0.5 + h + vec2(0., 10.)),
                ("D", a + w + d * 0.5 - vec2(0., 9.)),
                ("H", a + w + d + h * 0.5 + vec2(10., 0.)),
            ] {
                p.text(
                    pos,
                    Align2::CENTER_CENTER,
                    label,
                    FontId::monospace(12.),
                    ACCENT,
                );
            }
            ui.vertical(|ui| {
                for (axis, label) in [tr(lang, "Width"), tr(lang, "Depth"), tr(lang, "Height")]
                    .into_iter()
                    .enumerate()
                {
                    localized_horizontal(ui, lang, |ui| {
                        ui.add_sized([43., 24.], egui::Label::new(label));
                        let response = ui.add(
                            DragValue::new(&mut self.scene.dimensions[axis])
                                .range(5.0..=2000.)
                                .speed(0.5)
                                .suffix(" mm"),
                        );
                        if response.changed() {
                            proportional = Some((axis, self.scene.dimensions[axis]));
                        }
                    });
                }
            });
        });
        if self.link_dimensions
            && let Some((axis, value)) = proportional
        {
            self.scene.dimensions = proportional_dimensions(original_dimensions, axis, value);
        }
        ui.checkbox(&mut self.link_dimensions, tr(lang, "Lock proportions"))
            .on_hover_text(tr(
                lang,
                "Changing one carton dimension scales the other two from their current ratio.",
            ));
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(tr(lang, "Carton size presets")).size(11.).color(MUTED));
            for preset in CARTON_PRESETS {
                let tooltip = format!(
                    "{} × {} × {} mm",
                    preset.dimensions[0], preset.dimensions[1], preset.dimensions[2]
                );
                if ui.small_button(tr(lang, preset.name)).on_hover_text(tooltip).clicked() {
                    self.scene.dimensions = preset.dimensions;
                }
            }
        });
        ui.separator();
        section(ui, lang, tr(lang, "ARTWORK   /   FLAT VIEW"));
        let previous = self.active;
        self.layout_map(ui);
        localized_horizontal(ui, lang, |ui| {
            egui::ComboBox::from_id_salt("face")
                .width(84.)
                .selected_text(face_name(lang, self.active))
                .show_ui(ui, |ui| {
                    for id in 0..6 {
                        if self.scene.construction.has_face(id) {
                            ui.selectable_value(&mut self.active, id, face_name(lang, id));
                        }
                    }
                });
            if ui.button(tr(lang, "Place image...")).clicked()
                && let Some(path) = FileDialog::new()
                    .add_filter("Artwork", &["png", "jpg", "jpeg"])
                    .pick_file()
            {
                self.import(&path);
            }
        });
        if previous != self.active {
            self.scene.reveal(self.active);
        }
        localized_horizontal(ui, lang, |ui| {
            ui.label(tr(lang, "Coverage"))
                .on_hover_text(tr(lang, "Choose separate or continuous artwork. Shared modes use the front layer; hidden face images return in Separate mode"));
            egui::ComboBox::from_id_salt("coverage")
                .width(112.)
                .selected_text(tr(lang, coverage_name(self.scene.coverage)))
                .show_ui(ui, |ui| {
                    for coverage in ArtworkCoverage::ALL {
                        ui.selectable_value(&mut self.scene.coverage, coverage, tr(lang, coverage_name(coverage)));
                    }
                });
        });
        ui.add(
            egui::Label::new(RichText::new(tr(lang, coverage_help(self.scene.coverage))).size(11.).color(MUTED)).wrap(),
        );
        if self.scene.coverage != ArtworkCoverage::Separate {
            let sheet = self.scene.coverage_size();
            ui.label(
                RichText::new(format!("{}: {:.0} × {:.0} mm", tr(lang, "Artwork sheet"), sheet.x, sheet.y))
                    .size(11.)
                    .color(ACCENT),
            );
        }
        localized_horizontal(ui, lang, |ui| {
            if ui.button(tr(lang, "Import diecut PDF/SVG/DXF...")).clicked()
                && let Some(path) = FileDialog::new()
                    .add_filter("Diecut reference", &["pdf", "svg", "dxf", "ai"])
                    .pick_file()
            {
                self.import_diecut(&path);
            }
            if let Some(reference) = &mut self.scene.diecut {
                ui.checkbox(&mut reference.visible, tr(lang, "Diecut reference"));
            }
            if ui
                .add_enabled(self.scene.diecut.is_some(), Button::new(tr(lang, "Apply artwork sheet...")))
                .on_hover_text(tr(lang, "Detects reverse-tuck panels, warps a flat artwork sheet onto them, and replaces the carton artwork."))
                .clicked()
                && let Some(path) = FileDialog::new()
                    .add_filter("Artwork sheet", &["png", "jpg", "jpeg"])
                    .pick_file()
            {
                self.import_reverse_tuck_sheet(&path);
            }
        });
        ui.collapsing(tr(lang, "Diecut library"), |ui| {
            ui.add(
                egui::Label::new(RichText::new(tr(lang, "Starter references / confirm production geometry")).size(11.).color(MUTED)).wrap(),
            );
            for entry in mockupcraft::DIECUT_LIBRARY {
                localized_horizontal(ui, lang, |ui| {
                    if ui.button(tr(lang, "Load")).clicked() {
                        self.load_library_diecut(*entry);
                    }
                    ui.label(RichText::new(entry.name).strong());
                });
                ui.add(
                    egui::Label::new(RichText::new(entry.description).size(11.).color(MUTED)).wrap(),
                );
            }
            ui.hyperlink_to(
                tr(lang, "Open library and licensing guide"),
                "https://github.com/NibrasAz7/mockupcraft/tree/main/docs/diecut-library",
            );
        });
        if self.scene.diecut.is_some() {
            let mut remove = false;
            ui.collapsing(tr(lang, "Diecut reference"), |ui| {
                if let Some(reference) = &mut self.scene.diecut {
                    ui.label(
                        RichText::new(format!(
                            "{} / {:.1} x {:.1} mm",
                            reference.name, reference.width, reference.height
                        ))
                        .color(MUTED),
                    );
                    ui.add(
                        egui::Label::new(RichText::new(tr(lang, "Reference only / not folded geometry")).color(ACCENT)).wrap(),
                    );
                    match mockupcraft::analyze_reverse_tuck(reference) {
                        Ok(analysis) => {
                            let width = analysis.panel_widths[analysis.front_panel];
                            let depth = (analysis.panel_widths[1] + analysis.panel_widths[3]) * 0.5;
                            ui.label(RichText::new(format!(
                                "{} / {:.1} x {:.1} x {:.1} mm",
                                tr(lang, "Reverse-tuck structure detected"),
                                width, depth, analysis.body_height
                            )).color(Color32::from_rgb(92, 205, 170)));
                        }
                        Err(_) => {
                            ui.label(RichText::new(tr(lang, "Reverse-tuck panels not recognized")).color(MUTED));
                        }
                    }
                    ui.add(Slider::new(&mut reference.scale, 0.2..=4.).logarithmic(true).suffix("x").text(tr(lang, "Reference scale")));
                    localized_horizontal(ui, lang, |ui| {
                        for axis in 0..2 {
                            ui.label(["X", "Y"][axis]);
                            ui.add(
                                DragValue::new(&mut reference.offset[axis])
                                    .speed(0.3)
                                    .range(-1000.0..=1000.)
                                    .suffix(" mm"),
                            );
                        }
                    });
                    if ui.button(tr(lang, "Remove reference")).clicked() {
                        remove = true;
                    }
                }
            });
            if remove {
                self.scene.diecut = None;
            }
        }
        let id = self.scene.layer_id(self.active);
        if let Some(source) = self.scene.layers[id].template.clone() {
            let key = ui
                .scope_id()
                .with(("template-editor", self.project.current_variant(), id));
            let mut edit = ui
                .data_mut(|data| {
                    data.get_temp::<(mockupcraft::TemplateLayers, mockupcraft::TemplateLayers)>(key)
                })
                .filter(|(original, _)| original == &source)
                .map_or_else(|| source.clone(), |(_, draft)| draft);
            ui.collapsing(tr(lang, "Edit template layers"), |ui| {
                for (label, text) in [("Brand", &mut edit.brand), ("Product", &mut edit.product)] {
                    if id >= 4 && label == "Product" {
                        continue;
                    }
                    ui.label(tr(lang, label));
                    ui.add(
                        egui::TextEdit::singleline(text)
                            .char_limit(100)
                            .desired_width(185.),
                    );
                }
                ui.horizontal(|ui| {
                    for (label, color) in [
                        ("Primary", &mut edit.primary),
                        ("Paper", &mut edit.paper),
                        ("Accent", &mut edit.accent),
                    ] {
                        ui.color_edit_button_srgb(color)
                            .on_hover_text(tr(lang, label));
                    }
                });
                ui.horizontal(|ui| {
                    for (badge, label) in [
                        (Badge::None, "No badge"),
                        (Badge::Circle, "Circle"),
                        (Badge::Square, "Square"),
                    ] {
                        ui.selectable_value(&mut edit.badge, badge, tr(lang, label));
                    }
                });
                if edit.badge != Badge::None {
                    ui.add(Slider::new(&mut edit.center[0], 0.0..=1.).text("X"));
                    ui.add(Slider::new(&mut edit.center[1], 0.0..=1.).text("Y"));
                    ui.add(Slider::new(&mut edit.radius, 0.01..=0.5).text("R"));
                }
                if ui.button(tr(lang, "Apply face")).clicked() {
                    edit.aspect = self.scene.face_size(id).x / self.scene.face_size(id).y;
                    if let Err(e) = self.scene.set_template_layers(id, edit.clone()) {
                        self.status = e;
                    }
                }
                if ui.small_button(tr(lang, "Reset draft")).clicked() {
                    edit = source.clone();
                }
                if ui.button(tr(lang, "Export artwork SVG")).clicked()
                    && let Some(path) = FileDialog::new()
                        .add_filter("SVG", &["svg"])
                        .set_file_name("artwork.svg")
                        .save_file()
                {
                    self.status = if path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"))
                    {
                        edit.artwork_svg(id)
                            .and_then(|svg| {
                                craft_atomic::atomic_write(&path, svg.as_bytes())
                                    .map_err(|e| e.to_string())
                            })
                            .map_or_else(|e| e, |_| path.display().to_string())
                    } else {
                        "Choose an .svg filename.".into()
                    };
                }
            });
            ui.data_mut(|data| data.insert_temp(key, (source, edit)));
        }
        if self.scene.layers[id].image.is_some()
            && ui.button(tr(lang, "Centre and fill bleed")).clicked()
            && !self.scene.fill_bleed(self.active)
        {
            self.status = tr(lang, "Bleed requires more than 5x scale").into();
        }
        let print_check = self.scene.artwork_print_check(self.active);
        let mut alignment = None;
        let layer = &mut self.scene.layers[id];
        ui.add_enabled_ui(layer.image.is_some(), |ui| {
            localized_horizontal(ui, lang, |ui| {
                ui.label(tr(lang, "Artwork scale"));
            });
            ui.add(
                Slider::new(&mut layer.scale, 0.05..=5.)
                    .logarithmic(true)
                    .suffix("x"),
            );
            if let Some(check) = print_check {
                ui.collapsing(tr(lang, "Edge distances"), |ui| {
                    ui.label(tr(
                        lang,
                        "Red: check edge. Teal: safe area. Negative: beyond trim.",
                    ));
                    for (i, key) in ["Left", "Right", "Top", "Base"].iter().enumerate() {
                        let color = if check.flagged[i] {
                            Color32::LIGHT_RED
                        } else {
                            MUTED
                        };
                        ui.colored_label(
                            color,
                            format!("{}: {:+.2} mm", tr(lang, key), check.insets[i]),
                        );
                    }
                });
                let low = check.dpi < 240.;
                let label = if low { "Low print resolution" } else { "Print resolution" };
                ui.label(
                    RichText::new(format!("{}: {:.0} dpi", tr(lang, label), check.dpi))
                        .color(if low { ACCENT } else { MUTED }),
                );
                if check.edge_issues > 0 {
                    ui.label(
                        RichText::new(format!(
                            "{}: {}",
                            tr(lang, "Check bleed and edges"),
                            check.edge_issues
                        ))
                        .color(ACCENT),
                    );
                }
            }
            for (axis, value) in layer.offset.iter_mut().enumerate() {
                localized_horizontal(ui, lang, |ui| {
                    ui.label(["X", "Y"][axis]);
                    ui.add(
                        DragValue::new(value)
                            .speed(0.3)
                            .range(-10000.0..=10000.)
                            .suffix(" mm"),
                    );
                    ui.spacing_mut().item_spacing.x = 3.;
                    let labels = [[tr(lang, "Left"), tr(lang, "Mid"), tr(lang, "Right")], [tr(lang, "Top"), tr(lang, "Mid"), tr(lang, "Base")]][axis];
                    for (i, label) in labels.into_iter().enumerate() {
                        if ui
                            .small_button(label)
                            .on_hover_text("Align artwork to this edge or centre")
                            .clicked()
                        {
                            alignment = Some((axis, i as f32 - 1.));
                        }
                    }
                });
            }
            localized_horizontal(ui, lang, |ui| {
                ui.label(tr(lang, "Artwork angle"));
                ui.add(
                    DragValue::new(&mut layer.angle)
                        .speed(0.5)
                        .range(-3600.0..=3600.)
                        .suffix("°"),
                );
                if ui.small_button("0°").clicked() {
                    layer.angle = 0.;
                }
            });
            localized_horizontal(ui, lang, |ui| {
                if ui.button(tr(lang, "Rotate 90")).clicked() {
                    layer.angle = (layer.angle + 90.).rem_euclid(360.);
                }
                if ui.button(tr(lang, "Fit")).clicked() {
                    *layer = Layer {
                        image: layer.image.clone(),
                        template: layer.template.clone(),
                        ..Default::default()
                    };
                }
                if ui.button(tr(lang, "Clear")).clicked() {
                    *layer = Layer::default();
                }
            });
        });
        if let Some((axis, edge)) = alignment {
            self.scene.align(self.active, axis, edge);
        }
        ui.separator();
        localized_horizontal(ui, lang, |ui| {
            if ui.button(tr(lang, "Blank carton")).clicked() {
                self.scene.layers = Default::default();
                self.scene.coverage = ArtworkCoverage::Separate;
                self.status = tr(self.language, "Blank carton").into();
            }
            if ui.button(tr(lang, "Load sample")).clicked() {
                self.scene = Studio::sample();
                self.backdrop = [239, 236, 228];
                self.active = 0;
                self.status = tr(self.language, "Sample carton   /   Sora Coffee").into();
            }
        });
        ui.separator();
        section(ui, lang, tr(lang, "PROJECT VARIANTS"));
        let names = self
            .project
            .variant_names()
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let mut selected = self.project.current_variant();
        egui::ComboBox::from_id_salt("variant")
            .width(132.)
            .show_index(ui, &mut selected, names.len(), |i| names[i].as_str());
        if selected != self.project.current_variant() {
            self.switch_variant(selected);
        }
        localized_horizontal(ui, lang, |ui| {
            if ui.button(tr(lang, "Duplicate")).clicked() {
                self.duplicate_variant();
            }
            ui.label(tr(lang, "Name"));
            let response =
                ui.add(egui::TextEdit::singleline(&mut self.variant_name).desired_width(96.));
            if response.changed() && !self.variant_name.trim().is_empty() {
                self.project
                    .rename_current(self.variant_name.trim().to_owned());
                self.dirty = true;
                self.recovery_pending = Some(Instant::now());
            }
        });
        ui.separator();
        section(ui, lang, tr(lang, "Print file"));
        ui.collapsing(tr(lang, "Printer profile"), |ui| {
            ui.label(tr(lang, "Crease correction per panel"));
            ui.add(
                DragValue::new(&mut self.scene.crease_allowance)
                    .range(-3.0..=3.)
                    .speed(0.01)
                    .suffix(" mm"),
            );
            localized_horizontal(ui, lang, |ui| {
                if ui.button(tr(lang, "Save profile")).clicked()
                    && let Some(path) = FileDialog::new().set_file_name("printer.json").save_file()
                {
                    self.status = if path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
                    {
                        self.scene
                            .printer_profile()
                            .and_then(|bytes| {
                                craft_atomic::atomic_write(&path, &bytes).map_err(|e| e.to_string())
                            })
                            .map_or_else(|e| e, |_| path.display().to_string())
                    } else {
                        "Choose a .json filename.".into()
                    };
                }
                if ui.button(tr(lang, "Load profile")).clicked()
                    && let Some(path) = FileDialog::new().add_filter("JSON", &["json"]).pick_file()
                {
                    self.status = std::fs::read(&path)
                        .map_err(|e| e.to_string())
                        .and_then(|bytes| self.scene.load_printer_profile(&bytes))
                        .map_or_else(|e| e, |_| path.display().to_string());
                }
            });
        });
        localized_horizontal(ui, lang, |ui| {
            ui.label(tr(lang, "Paper thickness"));
            ui.add(
                DragValue::new(&mut self.scene.stock_thickness)
                    .range(0.1..=2.0)
                    .speed(0.01)
                    .suffix(" mm"),
            );
        });
        ui.checkbox(
            &mut self.scene.measure_inside,
            tr(lang, "Entered sizes are inside measurements"),
        )
        .on_hover_text("The cutting layout adds two paper thicknesses on each dimension. Confirm critical work with the printer.");
        localized_horizontal(ui, lang, |ui| {
            ui.label(tr(lang, "Bleed"));
            ui.add(
                DragValue::new(&mut self.scene.bleed)
                    .range(0.0..=20.0)
                    .speed(0.1)
                    .suffix(" mm"),
            );
            ui.label(tr(lang, "Safe margin"));
            ui.add(
                DragValue::new(&mut self.scene.safe_margin)
                    .range(0.0..=50.0)
                    .speed(0.1)
                    .suffix(" mm"),
            );
        });
        localized_horizontal(ui, lang, |ui| {
            ui.label(tr(lang, "Flap clearance"));
            ui.add(
                DragValue::new(&mut self.scene.flap_clearance)
                    .range(0.0..=3.0)
                    .speed(0.01)
                    .suffix(" mm"),
            );
            ui.label(tr(lang, "Corner radius"));
            ui.add(
                DragValue::new(&mut self.scene.corner_radius)
                    .range(0.0..=5.0)
                    .speed(0.01)
                    .suffix(" mm"),
            );
        });
        localized_horizontal(ui, lang, |ui| {
            ui.label(tr(lang, "Glue flap"));
            ui.add(
                DragValue::new(&mut self.scene.glue_flap_width)
                    .range(0.0..=80.0)
                    .speed(0.1)
                    .suffix(" mm"),
            );
            ui.label(tr(lang, "0 = automatic"))
                .on_hover_text(tr(lang, "Manufacturing defaults are a starting point. Confirm clearance, crease and glue-flap measurements with the printer or die maker."));
        });
        match self.scene.dieline() {
            Ok(dieline) if dieline.warnings.is_empty() => {
                ui.colored_label(Color32::from_rgb(92, 184, 122), tr(lang, "Die geometry valid"));
            }
            Ok(dieline) => {
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "{}: {}",
                            tr(lang, "Production warning"),
                            dieline.warnings[0]
                        ))
                        .color(Color32::from_rgb(240, 177, 90)),
                    )
                    .wrap(),
                );
            }
            Err(error) => {
                ui.add(
                    egui::Label::new(RichText::new(error).color(Color32::from_rgb(235, 100, 90))).wrap(),
                );
            }
        }
        localized_horizontal(ui, lang, |ui| {
            if ui.button(tr(lang, "Export SVG...")).clicked() {
                self.export_dieline(DielineFormat::Svg);
            }
            if ui.button(tr(lang, "Export DXF...")).clicked() {
                self.export_dieline(DielineFormat::Dxf);
            }
        });
        localized_horizontal(ui, lang, |ui| {
            if ui.button(tr(lang, "Export PDF...")).clicked() {
                self.export_dieline(DielineFormat::Pdf);
            }
            if ui.button(tr(lang, "Export STL...")).clicked() {
                self.export_stl();
            }
        });
    }
    fn studio(&mut self, ui: &mut Ui) {
        let lang = self.language;
        section(ui, lang, tr(lang, "CAMERA"));
        localized_horizontal(ui, lang, |ui| {
            if ui.button(tr(lang, "Angle")).clicked() {
                self.scene.yaw = 32.;
                self.scene.pitch = 18.;
                self.scene.zoom = 1.;
            }
            for face in [0, 1, 2] {
                if ui.button(face_name(lang, face)).clicked() {
                    self.scene.yaw = [0., 90., 180.][face];
                    self.scene.pitch = 0.;
                    self.scene.zoom = 1.;
                }
            }
        });
        localized_horizontal(ui, lang, |ui| {
            for (face, yaw, pitch) in [(3, -90., 0.), (4, 0., 90.), (5, 0., -90.)] {
                if ui.button(face_name(lang, face)).clicked() {
                    self.scene.yaw = yaw;
                    self.scene.pitch = pitch;
                    self.scene.zoom = 1.;
                }
            }
        });
        localized_horizontal(ui, lang, |ui| {
            ui.label(tr(lang, "Orbit"));
        });
        ui.add(Slider::new(&mut self.scene.yaw, -180.0..=180.).suffix(" deg"));
        localized_horizontal(ui, lang, |ui| {
            ui.label(tr(lang, "Elevation"));
        });
        ui.add(Slider::new(&mut self.scene.pitch, -90.0..=90.).suffix(" deg"));
        localized_horizontal(ui, lang, |ui| {
            ui.label(tr(lang, "Zoom"));
        });
        ui.add(Slider::new(&mut self.scene.zoom, 0.4..=2.5).suffix("x"));
        localized_horizontal(ui, lang, |ui| {
            if ui
                .button(tr(lang, "Save view"))
                .on_hover_text("Remember this angle and zoom in the project")
                .clicked()
            {
                self.scene.saved_view = Some([self.scene.yaw, self.scene.pitch, self.scene.zoom]);
                self.status = tr(self.language, "Camera saved in project").into();
            }
            if ui
                .add_enabled(self.scene.saved_view.is_some(), Button::new(tr(lang, "Recall")))
                .clicked()
                && let Some(view) = self.scene.saved_view
            {
                [self.scene.yaw, self.scene.pitch, self.scene.zoom] = view;
            }
        });
        ui.separator();
        section(ui, lang, tr(lang, "FOLDING"));
        ui.add(Slider::new(&mut self.scene.fold, 0.0..=1.0).text(tr(lang, "Fold amount")))
            .on_hover_text(tr(lang, "0 is the open layout and 1 is the closed carton"));
        if ui
            .button(tr(lang, "Export folding strip..."))
            .on_hover_text(tr(lang, "Save four snapshots from open layout to closed carton"))
            .clicked()
        {
            self.export_fold_strip();
        }
        if ui.button(tr(lang, "Export review pack...")).clicked() {
            self.review = Some(review_dialog::ReviewDialog::new(lang));
        }
        ui.separator();
        section(ui, lang, tr(lang, "PAPER & LIGHT"));
        localized_horizontal(ui, lang, |ui| {
            ui.label(tr(lang, "Material"));
        });
        let mut material = self.scene.material;
        egui::ComboBox::from_id_salt("material-preset")
            .selected_text(tr(lang, self.scene.material.spec().name))
            .show_ui(ui, |ui| {
                for preset in MaterialPreset::ALL {
                    ui.selectable_value(&mut material, preset, tr(lang, preset.spec().name));
                }
            });
        localized_horizontal(ui, lang, |ui| {
            for preset in MaterialPreset::ALL {
                let spec = preset.spec();
                let mut swatch = Button::new("   ").fill(Color32::from_rgb(
                    spec.surface[0],
                    spec.surface[1],
                    spec.surface[2],
                ));
                if material == preset {
                    swatch = swatch.stroke(Stroke::new(1.5, ACCENT));
                }
                if ui
                    .add(swatch)
                    .on_hover_text(tr(lang, spec.name))
                    .clicked()
                {
                    material = preset;
                }
            }
        });
        if material != self.scene.material {
            self.scene.apply_material(material);
        }
        for text in [
            tr(lang, "Materials set starting values."),
            tr(lang, "Confirm printer specifications."),
        ] {
            ui.add(
                egui::Label::new(RichText::new(text).size(11.).color(MUTED)).wrap(),
            );
        }
        localized_horizontal(ui, lang, |ui| {
            ui.selectable_value(&mut self.scene.satin, false, tr(lang, "Matte"));
            ui.selectable_value(&mut self.scene.satin, true, tr(lang, "Satin"));
        });
        localized_horizontal(ui, lang, |ui| {
            ui.label(tr(lang, "Light direction"));
        });
        ui.add(Slider::new(&mut self.scene.light, -90.0..=90.).suffix(" deg"));
        ui.checkbox(&mut self.scene.shadow, tr(lang, "Contact shadow"));
        ui.add_enabled(
            self.scene.shadow,
            Slider::new(&mut self.scene.softness, 0.0..=1.)
                .text(tr(lang, "Softness"))
                .show_value(false),
        );
        ui.separator();
        section(ui, lang, tr(lang, "BACKGROUND"));
        let mut transparent = self.scene.background.is_none();
        ui.checkbox(&mut transparent, tr(lang, "Transparent PNG"));
        ui.add_enabled_ui(!transparent, |ui| {
            localized_horizontal(ui, lang, |ui| {
                ui.color_edit_button_srgb(&mut self.backdrop);
                for color in [
                    [239, 236, 228],
                    [255, 255, 255],
                    [204, 220, 219],
                    [35, 42, 47],
                ] {
                    if ui
                        .add(
                            Button::new("  ").fill(Color32::from_rgb(color[0], color[1], color[2])),
                        )
                        .clicked()
                    {
                        self.backdrop = color;
                    }
                }
            });
        });
        self.scene.background = (!transparent).then_some(self.backdrop);
    }
    fn canvas(&mut self, ui: &mut Ui, before: &Studio) {
        let area = ui.available_rect_before_wrap();
        let edge = (area.width().min(area.height()) - 40.).max(1.);
        let rect = Rect::from_center_size(area.center(), Vec2::splat(edge));
        let response = ui.interact(rect, ui.scope_id().with("stage"), Sense::click_and_drag());
        let pointer = ui.input(|i| i.pointer.hover_pos().or(i.pointer.latest_pos()));
        let hovered = pointer.filter(|p| rect.contains(*p)).and_then(|p| {
            let uv = (p - rect.min) / edge;
            self.scene.pick(uv.x, uv.y)
        });
        if response.clicked()
            && let Some(face) = hovered
        {
            self.active = face;
        }
        if response.drag_started()
            && let Some(origin) = ui.input(|input| input.pointer.press_origin())
            && rect.contains(origin)
        {
            let uv = (origin - rect.min) / edge;
            if let Some(face) = self.scene.pick(uv.x, uv.y) {
                self.active = face;
            }
        }
        let active_face = self
            .scene
            .faces()
            .into_iter()
            .find(|face| face.id == self.active);
        if self.artwork_drag.is_none()
            && response.dragged()
            && let Some(face) = active_face
            && let Some(origin) = ui.input(|input| input.pointer.press_origin())
        {
            self.artwork_drag = begin_artwork_drag(&self.scene, self.active, &face, origin, rect, edge);
        }
        if response.dragged() {
            if let (Some(drag), Some(face), Some(position)) =
                (self.artwork_drag, active_face, response.interact_pointer_pos())
                && let Some(overlay) = artwork_overlay(&self.scene, self.active, &face, rect, edge)
                && let Some(point) = face_point_mm_unclamped(&face, &overlay.transform, position, rect, edge)
            {
                let layer_id = self.scene.layer_id(self.active);
                let layer = &mut self.scene.layers[layer_id];
                match drag {
                    ArtworkDrag::Move { offset, start } => {
                        let delta = (position - start) / edge;
                        let det = cross2(face.across, face.down);
                        if det.abs() > 0.000001 {
                            let duv = vec2(
                                cross2(delta, face.down) / det,
                                cross2(face.across, delta) / det,
                            );
                            layer.offset = [
                                offset[0] + duv.x * overlay.transform.face_size[0],
                                offset[1] + duv.y * overlay.transform.face_size[1],
                            ];
                        }
                    }
                    ArtworkDrag::Scale { scale, distance } => {
                        let center = Vec2::from(overlay.transform.center);
                        let ratio = (point - center).length() / distance.max(0.1);
                        layer.scale = (scale * ratio).clamp(0.05, 5.);
                    }
                    ArtworkDrag::Rotate { angle, pointer } => {
                        let center = Vec2::from(overlay.transform.center);
                        let delta = point - center;
                        if delta.length_sq() > 0.01 {
                            let current = delta.y.atan2(delta.x).to_degrees();
                            let change = (current - pointer + 180.).rem_euclid(360.) - 180.;
                            layer.angle = (angle + change).clamp(-3600., 3600.);
                        }
                    }
                }
            } else {
                let delta = response.drag_delta();
                self.scene.yaw = (self.scene.yaw - delta.x * 0.4 + 180.).rem_euclid(360.) - 180.;
                self.scene.pitch = (self.scene.pitch + delta.y * 0.35).clamp(-90., 90.);
            }
        }
        if response.drag_stopped() {
            self.artwork_drag = None;
        }
        if response.hovered() {
            let (wheel, ctrl, shift) = ui.input(|i| {
                (i.smooth_scroll_delta.y, i.modifiers.ctrl || i.modifiers.mac_cmd, i.modifiers.shift)
            });
            let layer_id = self.scene.layer_id(self.active);
            if ctrl && hovered == Some(self.active) && self.scene.layers[layer_id].image.is_some() {
                self.scene.layers[layer_id].scale = (self.scene.layers[layer_id].scale * (wheel * 0.002).exp()).clamp(0.05, 5.);
            } else if shift && hovered == Some(self.active) && self.scene.layers[layer_id].image.is_some() {
                self.scene.layers[layer_id].angle = (self.scene.layers[layer_id].angle + wheel * 0.05).clamp(-3600., 3600.);
            } else {
                self.scene.zoom = (self.scene.zoom * (wheel * 0.002).exp()).clamp(0.4, 2.5);
            }
        }
        if let Some(path) = ui.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_owned())) {
            if let Some(face) = hovered {
                self.active = face;
            }
            self.import(&path);
        }
        if self.scene.background.is_none() {
            let p = ui.painter().with_clip_rect(rect);
            for y in 0..(edge / 14.).ceil() as i32 {
                for x in 0..(edge / 14.).ceil() as i32 {
                    let color = if (x + y) % 2 == 0 { 82 } else { 97 };
                    p.rect_filled(
                        Rect::from_min_size(
                            rect.min + vec2(x as f32, y as f32) * 14.,
                            Vec2::splat(14.),
                        ),
                        0,
                        Color32::from_gray(color),
                    );
                }
            }
        }
        if self.preview.is_none() || self.scene != *before {
            self.preview = Some(image_texture(ui, &self.scene.render(PREVIEW_RENDER)));
            ui.ctx().request_repaint();
        }
        if let Some(texture) = &self.preview {
            ui.painter().image(
                texture.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::WHITE,
            );
        }
        if let Some(face) = self.scene.faces().iter().find(|f| f.id == self.active).copied() {
            let outline = face.corners().map(|v| rect.min + v * edge);
            ui.painter()
                .with_clip_rect(rect)
                .add(egui::Shape::closed_line(outline.to_vec(), (1.5, ACCENT)));
            if let Some(overlay) = artwork_overlay(&self.scene, self.active, &face, rect, edge) {
                let painter = ui.painter().with_clip_rect(rect);
                if overlay.outline.len() > 1 {
                    painter.add(egui::Shape::closed_line(
                        overlay.outline.clone(),
                        (1.4, Color32::from_rgb(95, 205, 255)),
                    ));
                }
                for corner in overlay.corners {
                    painter.circle_filled(corner, 4.2, Color32::from_rgb(95, 205, 255));
                    painter.circle_stroke(corner, 4.2, (1., INK));
                }
                if let (Some(anchor), Some(rotate_handle)) = (overlay.rotate_anchor, overlay.rotate_handle) {
                    painter.line_segment([anchor, rotate_handle], (1.2, Color32::from_rgb(95, 205, 255)));
                    painter.circle_filled(rotate_handle, 5.2, ACCENT);
                    painter.circle_stroke(rotate_handle, 5.2, (1., INK));
                }
            }
        }
    }
}

impl App {
    fn update_window(&mut self, ctx: &egui::Context) {
        if !self.update_open {
            return;
        }
        let lang = self.language;
        let state = self.update_state.clone();
        let mut open = self.update_open;
        let mut close = false;
        egui::Window::new(tr(lang, "Software update"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_size([430., 300.])
            .min_width(430.)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(tr(
                        lang,
                        "Checks the public GitHub release feed. No project or artwork data is uploaded.",
                    ))
                    .size(11.)
                    .color(MUTED),
                );
                ui.add_space(8.);
                match state {
                    UpdateState::Idle => {
                        ui.label(tr(lang, "Check GitHub for a newer stable release."));
                        if ui.button(tr(lang, "Check for updates")).clicked() {
                            self.start_update_check();
                        }
                    }
                    UpdateState::Checking => {
                        localized_horizontal(ui, lang, |ui| {
                            ui.spinner();
                            ui.label(tr(lang, "Checking GitHub releases..."));
                        });
                    }
                    UpdateState::UpToDate => {
                        ui.label(RichText::new(format!(
                            "{} / {}",
                            tr(lang, "MockupCraft is up to date"),
                            env!("CARGO_PKG_VERSION")
                        )).color(Color32::from_rgb(92, 205, 170)));
                        if ui.button(tr(lang, "Check again")).clicked() {
                            self.start_update_check();
                        }
                    }
                    UpdateState::Failed(error) => {
                        ui.label(RichText::new(tr(lang, "The update could not be completed")).color(ACCENT));
                        ui.label(RichText::new(error).size(11.).color(MUTED));
                        if ui.button(tr(lang, "Check again")).clicked() {
                            self.start_update_check();
                        }
                    }
                    UpdateState::Available(release) => {
                        ui.label(RichText::new(format!(
                            "{}: {} → {}",
                            tr(lang, "Update available"),
                            env!("CARGO_PKG_VERSION"),
                            release.version
                        )).strong().color(ACCENT));
                        ui.label(tr(lang, "A newer stable release is available on GitHub."));
                        ui.add_space(5.);
                        if cfg!(windows) {
                            ui.label(
                                RichText::new(tr(
                                    lang,
                                    "Windows may ask for confirmation because the installer is not yet code-signed.",
                                ))
                                .size(11.)
                                .color(MUTED),
                            );
                            let has_installer = mockupcraft::windows_setup_asset(&release).is_some();
                            if ui
                                .add_enabled(has_installer, Button::new(tr(lang, "Download and install")))
                                .clicked()
                            {
                                self.start_update_download(release.clone());
                            }
                            if !has_installer {
                                ui.label(RichText::new(tr(lang, "This release does not include a Windows installer")).color(ACCENT));
                            }
                            if !windows_installed_copy() {
                                ui.label(
                                    RichText::new(tr(
                                        lang,
                                        "Portable note: the update installs the Start-menu copy; replace the portable folder manually if you keep using it.",
                                    ))
                                    .size(11.)
                                    .color(MUTED),
                                );
                            }
                        } else {
                            ui.label(tr(lang, "Automatic installer download is currently available only on Windows."));
                        }
                        ui.hyperlink_to(tr(lang, "View release notes"), release.html_url.clone());
                    }
                    UpdateState::Downloading(_) => {
                        localized_horizontal(ui, lang, |ui| {
                            ui.spinner();
                            ui.label(tr(lang, "Downloading and verifying the installer..."));
                        });
                        ui.label(
                            RichText::new(tr(lang, "Keep MockupCraft open while the update downloads."))
                                .size(11.)
                                .color(MUTED),
                        );
                    }
                    UpdateState::Ready(release, path) => {
                        ui.label(RichText::new(format!(
                            "{} / {}",
                            tr(lang, "Installer downloaded and verified"),
                            release.version
                        )).color(Color32::from_rgb(92, 205, 170)));
                        ui.label(tr(lang, "MockupCraft will close so the installer can replace it."));
                        if self.dirty {
                            ui.label(RichText::new(tr(lang, "Save your project before installing.")).color(ACCENT));
                            if ui.button(tr(lang, "Save project")).clicked() {
                                self.save_project(false);
                            }
                        }
                        #[cfg(windows)]
                        {
                            if ui
                                .add_enabled(!self.dirty, Button::new(tr(lang, "Install now")))
                                .clicked()
                            {
                                match std::process::Command::new(&path).spawn() {
                                    Ok(_) => {
                                        self.status = tr(lang, "The installer is open").into();
                                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                                    }
                                    Err(error) => {
                                        self.update_state = UpdateState::Failed(format!(
                                            "Could not start the installer: {error}"
                                        ));
                                    }
                                }
                            }
                        }
                        #[cfg(not(windows))]
                        {
                            let _ = path;
                            ui.label(tr(lang, "Automatic installation is currently available only on Windows."));
                        }
                        ui.hyperlink_to(tr(lang, "View release notes"), release.html_url.clone());
                    }
                }
                ui.separator();
                localized_horizontal(ui, lang, |ui| {
                    ui.hyperlink_to(tr(lang, "GitHub releases"), mockupcraft::RELEASES_URL);
                    if ui.button(tr(lang, "Not now")).clicked() {
                        close = true;
                    }
                });
            });
        self.update_open = open && !close;
    }

    fn template_window(&mut self, ctx: &egui::Context) {
        if !self.template_open {
            return;
        }
        let lang = self.language;
        let mut open = self.template_open;
        egui::Window::new(tr(lang, "TEMPLATE STUDIO"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size([710., 570.])
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(tr(
                                lang,
                                "Arabic and Latin text. Edit individual faces after applying.",
                            ))
                            .color(MUTED),
                        );
                        ui.add_space(6.);
                        ui.horizontal(|ui| {
                            ui.label(tr(lang, "Brand"));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.template_brand).char_limit(100)
                                    .desired_width(118.)
                                    .hint_text("SORA"),
                            );
                            ui.label(tr(lang, "Product"));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.template_product).char_limit(100)
                                    .desired_width(150.)
                                    .hint_text("SINGLE ORIGIN"),
                            );
                        });
                        ui.add_space(4.);
                        ui.label(RichText::new(tr(lang, "Carton size presets")).strong());
                        ui.horizontal_wrapped(|ui| {
                            for preset in CARTON_PRESETS {
                                if ui.button(tr(lang, preset.name)).clicked() {
                                    self.scene.dimensions = preset.dimensions;
                                    self.flat.clear();
                                    self.preview = None;
                                    self.status = format!(
                                        "{}: {} x {} x {} mm",
                                        tr(lang, preset.name),
                                        preset.dimensions[0],
                                        preset.dimensions[1],
                                        preset.dimensions[2]
                                    );
                                }
                            }
                        });
                        ui.separator();
                        egui::Grid::new("template-grid")
                            .num_columns(3)
                            .spacing([14., 14.])
                            .show(ui, |ui| {
                                for (index, spec) in TEMPLATES.iter().enumerate() {
                                    ui.vertical(|ui| {
                                        ui.set_max_width(174.);
                                        let texture = if let Some(texture) = self.template_previews.get(&index) {
                                            Some(texture.clone())
                                        } else {
                                            mockupcraft::preview_image(index, 260).map(|image| {
                                                let texture = image_texture(ui, &image);
                                                self.template_previews.insert(index, texture.clone());
                                                texture
                                            })
                                        };
                                        let (rect, _) = ui.allocate_exact_size(vec2(150., 218.), Sense::hover());
                                        if let Some(texture) = texture {
                                            ui.painter().image(
                                                texture.id(),
                                                rect,
                                                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                                                Color32::WHITE,
                                            );
                                        }
                                        ui.painter().rect_stroke(
                                            rect,
                                            3,
                                            (1., Color32::from_rgb(70, 77, 80)),
                                            StrokeKind::Inside,
                                        );
                                        ui.label(RichText::new(spec.name).strong());
                                        ui.label(RichText::new(spec.category).size(11.).color(ACCENT));
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(spec.description).size(11.).color(MUTED),
                                            )
                                            .wrap(),
                                        );
                                        let mut apply_scope = None;
                                        ui.horizontal(|ui| {
                                            if ui.small_button(tr(lang, "Apply scene")).clicked() {
                                                apply_scope = Some(true);
                                            }
                                            if ui.small_button(tr(lang, "Apply face")).clicked() {
                                                apply_scope = Some(false);
                                            }
                                        });
                                        if let Some(full_carton) = apply_scope
                                            && let Some(name) = mockupcraft::apply_template(
                                                &mut self.scene,
                                                index,
                                                self.active,
                                                full_carton,
                                                &self.template_brand,
                                                &self.template_product,
                                            )
                                        {
                                            self.preview = None;
                                            self.flat.clear();
                                            self.status = format!("{}: {name}", tr(lang, "Applied template"));
                                        }
                                    });
                                    if (index + 1) % 3 == 0 {
                                        ui.end_row();
                                    }
                                }
                            });
                        ui.separator();
                        ui.label(RichText::new(tr(lang, "Template licensing")).strong());
                        ui.add(
                            egui::Label::new(
                                RichText::new(tr(
                                    lang,
                                    "Photos use the Unsplash License, which permits commercial use. Templates transform the photos with layout, color and typography. Do not extract or redistribute the photos as a standalone stock library. Montserrat font: SIL Open Font License.",
                                ))
                                .size(11.)
                                .color(MUTED),
                            )
                            .wrap(),
                        );
                        ui.hyperlink_to("Unsplash license", "https://unsplash.com/license");
                    });
            });
        self.template_open = open;
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let lang = self.language;
        self.poll_update();
        if self.update_rx.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(250));
        }
        if ui.input(|i| i.viewport().close_requested())
            && let Some(review) = self.review.as_mut().filter(|r| r.busy())
        {
            review.cancel();
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CancelClose);
        } else if ui.input(|i| i.viewport().close_requested()) && self.dirty {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if self.confirm_discard("closing MockupCraft") {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        self.undo_in_frame = false;
        let before = self.scene.clone();
        let before_active = self.active;
        let before_variant_name = self.variant_name.clone();
        let bar = Frame::new()
            .fill(INK)
            .inner_margin(egui::Margin::symmetric(18, 9));
        Panel::top("top")
            .exact_size(58.)
            .resizable(false)
            .frame(bar)
            .show(ui, |ui| self.header(ui));
        Panel::bottom("status")
            .resizable(false)
            .frame(bar)
            .show(ui, |ui| {
                localized_horizontal(ui, lang, |ui| {
                    ui.label(RichText::new(&self.status).color(MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(tr(
                            self.language,
                            "Drag artwork on a face / Empty drag orbits / Ctrl+scroll scales / Shift+scroll rotates",
                        ));
                    });
                });
            });
        let available = ui.available_rect_before_wrap();
        let (art_rect, studio_rect, center_rect) = if self.language.rtl() {
            let art = Rect::from_min_max(
                pos2(available.max.x - ART_PANEL_WIDTH, available.min.y),
                available.max,
            );
            let studio = Rect::from_min_size(
                available.min,
                vec2(STUDIO_PANEL_WIDTH, available.height()),
            );
            let center = Rect::from_min_max(
                pos2(studio.max.x, available.min.y),
                pos2(art.min.x, available.max.y),
            );
            (art, studio, center)
        } else {
            let art = Rect::from_min_size(
                available.min,
                vec2(ART_PANEL_WIDTH, available.height()),
            );
            let studio = Rect::from_min_max(
                pos2(available.max.x - STUDIO_PANEL_WIDTH, available.min.y),
                available.max,
            );
            let center = Rect::from_min_max(
                pos2(art.max.x, available.min.y),
                pos2(studio.min.x, available.max.y),
            );
            (art, studio, center)
        };
        fixed_panel(ui, art_rect, "artwork-panel", |ui| self.artwork(ui));
        fixed_panel(ui, studio_rect, "studio-panel", |ui| self.studio(ui));
        ui.painter()
            .rect_filled(center_rect, 0, Color32::from_rgb(49, 55, 58));
        let mut center_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(center_rect)
                .layout(Layout::top_down(Align::Min)),
        );
        center_ui.shrink_clip_rect(center_rect);
        self.canvas(&mut center_ui, &before);
        self.template_window(ui.ctx());
        self.update_window(ui.ctx());
        let reviewing = self.review.is_some();
        if let Some(review) = &mut self.review {
            let (close, face) = review.show(ui.ctx(), &self.scene, &self.variant_name);
            if close {
                self.review = None;
            }
            if let Some(face) = face {
                self.active = face;
                self.scene.reveal(face);
            }
        }
        if !reviewing && ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Z)) {
            self.undo();
        }
        if before != self.scene && !self.undo_in_frame {
            self.history
                .record(&before, Instant::now(), Duration::from_millis(500));
        }
        let now = Instant::now();
        if !self.suppress_dirty_frame
            && (before != self.scene
                || before_active != self.active
                || before_variant_name != self.variant_name)
        {
            self.dirty = true;
            self.recovery_pending = Some(now);
            ui.ctx().request_repaint_after(Duration::from_millis(1600));
        }
        self.suppress_dirty_frame = false;
        if let Some(then) = self.recovery_pending {
            ui.ctx().request_repaint_after(
                Duration::from_millis(1510).saturating_sub(now.duration_since(then)),
            );
        }
        if self
            .recovery_pending
            .is_some_and(|then| now.duration_since(then) > Duration::from_millis(1500))
        {
            self.write_recovery();
            self.recovery_pending = None;
        }
        if before.layers != self.scene.layers
            || before.material != self.scene.material
            || before.coverage != self.scene.coverage
            || before.construction != self.scene.construction
            || before.dimensions != self.scene.dimensions
        {
            self.flat.clear();
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.recovery_active {
            let _ = std::fs::remove_file(recovery_file());
        }
    }
}


#[cfg(test)]
mod recovery_tests {
    use super::*;

    #[test]
    fn proportional_dimensions_scale_from_the_edited_axis() {
        assert_eq!(proportional_dimensions([100., 60., 160.], 0, 150.), [150., 90., 240.]);
        assert_eq!(proportional_dimensions([100., 60., 160.], 1, 30.), [50., 30., 80.]);
    }

    #[test]
    fn unsafe_update_installer_names_are_rejected() {
        assert!(write_update_installer("../setup.exe", b"x").is_err());
        assert!(write_update_installer("..", b"x").is_err());
        assert!(write_update_installer("bad name.exe", b"x").is_err());
        let name = format!("MockupCraft-test-{}-Setup.exe", std::process::id());
        let path = write_update_installer(&name, b"x").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"x");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn recovered_autosave_starts_dirty() {
        let previous_appdata = std::env::var_os("APPDATA");
        let root = std::env::temp_dir().join(format!(
            "mockupcraft-recovery-test-{}",
            std::process::id()
        ));
        unsafe { std::env::set_var("APPDATA", &root) };
        std::fs::create_dir_all(mockupcraft_dir()).unwrap();
        Project::from_scene(Studio::default(), 0)
            .save(&recovery_file())
            .unwrap();
        let app = App::new();
        assert!(app.dirty);
        assert!(app.recovery_active);
        match previous_appdata {
            Some(value) => unsafe { std::env::set_var("APPDATA", value) },
            None => unsafe { std::env::remove_var("APPDATA") },
        }
        let _ = std::fs::remove_dir_all(root);
    }
}
