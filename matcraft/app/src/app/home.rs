//! The home page, the "What do you want to make?" project picker, and My Stuff.

use super::projects::{self, Icon, ProjectType, Template};
use super::*;

/// Something the user asked for from the home screen. Collected while a home iteration draws, then
/// applied once at the end so every iteration keeps the exact same set of home functions: start a
/// blank canvas, upload art, open the project-type picker, jump to My Stuff, open the current canvas
/// (which kicks off `auto_connect`), open a saved project, start a template, or connect the machine.
enum HomeAct {
    Blank,
    Upload,
    Picker(Option<ProjectType>),
    MyStuff,
    Canvas,
    OpenMachine,
    Connect,
    Open(std::path::PathBuf),
    Start(ProjectType, String, Vec2),
}

/// A simple line drawing for a project type or template tile.
pub(super) fn draw_template_icon(p: &egui::Painter, r: Rect, icon: Icon, col: Color32) {
    let c = r.center();
    let s = r.width().min(r.height()) / 2.0;
    let st = Stroke::new((s * 0.07).clamp(1.2, 2.6), col);
    let pt = |x: f32, y: f32| c + vec2(x * s, y * s);
    let poly = |pts: &[(f32, f32)]| Shape::line(pts.iter().map(|(x, y)| pt(*x, *y)).collect(), st);
    let rr = |x0: f32, y0: f32, x1: f32, y1: f32, rad: f32| {
        Shape::rect_stroke(Rect::from_min_max(pt(x0, y0), pt(x1, y1)), rad * s, st, StrokeKind::Middle)
    };
    match icon {
        Icon::Bottle => {
            p.add(rr(-0.35, -0.35, 0.35, 0.85, 0.15));
            p.add(rr(-0.18, -0.6, 0.18, -0.35, 0.05));
            p.add(rr(-0.22, -0.82, 0.22, -0.6, 0.06));
            p.add(poly(&[(-0.2, 0.15), (0.0, 0.35), (0.2, 0.15)]));
        }
        Icon::Notebook => {
            p.add(rr(-0.55, -0.75, 0.55, 0.75, 0.06));
            for k in 0..6 {
                p.circle_stroke(pt(-0.55, -0.6 + k as f32 * 0.24), s * 0.06, st);
            }
            p.add(poly(&[(-0.2, -0.3), (0.3, -0.3)]));
        }
        Icon::Mug => {
            p.add(rr(-0.55, -0.55, 0.35, 0.65, 0.08));
            let arc: Vec<Pos2> = (0..=12).map(|k| {
                let a = -std::f32::consts::FRAC_PI_2 + k as f32 / 12.0 * std::f32::consts::PI;
                pt(0.35 + a.cos() * 0.28, 0.05 + a.sin() * 0.3)
            }).collect();
            p.add(Shape::line(arc, st));
        }
        Icon::Car => {
            p.add(poly(&[(-0.85, 0.25), (-0.85, 0.0), (-0.5, -0.05), (-0.25, -0.4), (0.35, -0.4), (0.6, -0.05), (0.85, 0.0), (0.85, 0.25), (-0.85, 0.25)]));
            p.circle_stroke(pt(-0.45, 0.3), s * 0.15, st);
            p.circle_stroke(pt(0.45, 0.3), s * 0.15, st);
        }
        Icon::Wineglass => {
            let bowl: Vec<Pos2> = (0..=12).map(|k| {
                let a = k as f32 / 12.0 * std::f32::consts::PI;
                pt(-a.cos() * 0.4, -0.75 + a.sin() * 0.55)
            }).collect();
            p.add(Shape::line(bowl, st));
            p.add(poly(&[(-0.4, -0.75), (0.4, -0.75)]));
            p.add(poly(&[(0.0, -0.2), (0.0, 0.65)]));
            p.add(poly(&[(-0.3, 0.75), (0.3, 0.75)]));
        }
        Icon::Phone => {
            p.add(rr(-0.4, -0.8, 0.4, 0.8, 0.12));
            p.circle_stroke(pt(-0.2, -0.6), s * 0.07, st);
        }
        Icon::Glass => { let _ = p.add(poly(&[(-0.45, -0.75), (0.45, -0.75), (0.35, 0.8), (-0.35, 0.8), (-0.45, -0.75)])); }
        Icon::Tumbler => {
            p.add(poly(&[(-0.42, -0.55), (0.42, -0.55), (0.3, 0.85), (-0.3, 0.85), (-0.42, -0.55)]));
            p.add(rr(-0.48, -0.72, 0.48, -0.55, 0.05));
            p.add(poly(&[(0.12, -0.72), (0.25, -0.98)]));
        }
        Icon::Shirt => { let _ = p.add(poly(&[
            (-0.3, -0.75), (-0.85, -0.45), (-0.65, -0.1), (-0.45, -0.2), (-0.45, 0.8), (0.45, 0.8), (0.45, -0.2), (0.65, -0.1), (0.85, -0.45), (0.3, -0.75),
            (0.15, -0.6), (-0.15, -0.6), (-0.3, -0.75),
        ])); }
        Icon::Bodysuit => { let _ = p.add(poly(&[
            (-0.25, -0.75), (-0.7, -0.45), (-0.55, -0.15), (-0.4, -0.25), (-0.4, 0.45), (-0.15, 0.8), (0.15, 0.8), (0.4, 0.45), (0.4, -0.25), (0.55, -0.15), (0.7, -0.45),
            (0.25, -0.75), (0.1, -0.62), (-0.1, -0.62), (-0.25, -0.75),
        ])); }
        Icon::Card => {
            p.add(rr(-0.6, -0.75, 0.6, 0.75, 0.04));
            p.add(poly(&[(-0.6, -0.75), (-0.35, -0.6), (-0.35, 0.9), (-0.6, 0.75)]));
            p.add(poly(&[(-0.1, -0.1), (0.35, -0.1)]));
            p.add(poly(&[(-0.1, 0.1), (0.25, 0.1)]));
        }
        Icon::Tag => {
            p.add(poly(&[(-0.35, -0.5), (0.0, -0.85), (0.35, -0.5), (0.35, 0.85), (-0.35, 0.85), (-0.35, -0.5)]));
            p.circle_stroke(pt(0.0, -0.45), s * 0.08, st);
        }
        Icon::Bookmark => { let _ = p.add(poly(&[(-0.3, -0.85), (0.3, -0.85), (0.3, 0.85), (0.0, 0.6), (-0.3, 0.85), (-0.3, -0.85)])); }
        Icon::Holder => {
            let heart: Vec<Pos2> = (0..=40).map(|k| {
                let t = k as f32 / 40.0 * std::f32::consts::TAU;
                let x = 16.0 * t.sin().powi(3);
                let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
                pt(x / 30.0, -0.25 - y / 30.0)
            }).collect();
            p.add(Shape::line(heart, st));
            p.add(poly(&[(0.0, 0.25), (0.0, 0.9)]));
        }
        Icon::Sheet => {
            p.add(rr(-0.6, -0.8, 0.6, 0.8, 0.04));
            for (x, y, rad) in [(-0.25, -0.4, 0.2), (0.25, -0.35, 0.15), (-0.2, 0.2, 0.15), (0.25, 0.3, 0.22)] {
                p.circle_stroke(pt(x, y), s * rad, st);
            }
        }
        Icon::Labels => {
            p.add(rr(-0.6, -0.8, 0.6, 0.8, 0.04));
            for row in 0..4 {
                for col in 0..2 {
                    let (x, y) = (-0.45 + col as f32 * 0.5, -0.65 + row as f32 * 0.38);
                    p.add(rr(x, y, x + 0.4, y + 0.26, 0.06));
                }
            }
        }
        Icon::Hat => {
            let dome: Vec<Pos2> = (0..=16).map(|k| {
                let a = std::f32::consts::PI + k as f32 / 16.0 * std::f32::consts::PI;
                pt(a.cos() * 0.55, 0.25 + a.sin() * 0.6)
            }).collect();
            p.add(Shape::line(dome, st));
            p.add(poly(&[(-0.55, 0.25), (0.9, 0.25), (0.95, 0.4), (0.4, 0.4)]));
        }
        Icon::Pillow => { let _ = p.add(poly(&[(-0.75, -0.65), (0.0, -0.55), (0.75, -0.65), (0.65, 0.0), (0.75, 0.65), (0.0, 0.55), (-0.75, 0.65), (-0.65, 0.0), (-0.75, -0.65)])); }
        Icon::Bag => {
            p.add(poly(&[(-0.6, -0.25), (0.6, -0.25), (0.7, 0.85), (-0.7, 0.85), (-0.6, -0.25)]));
            let handle: Vec<Pos2> = (0..=12).map(|k| {
                let a = std::f32::consts::PI + k as f32 / 12.0 * std::f32::consts::PI;
                pt(a.cos() * 0.3, -0.25 + a.sin() * 0.45)
            }).collect();
            p.add(Shape::line(handle, st));
        }
        Icon::Plate => {
            p.add(rr(-0.75, -0.55, 0.75, 0.55, 0.12));
            let thin = Stroke::new(st.width * 0.6, col);
            for k in 0..7 {
                let x = -0.5 + k as f32 * 0.17;
                p.line_segment([pt(x, 0.35), pt(x + 0.25, -0.35)], thin);
            }
        }
        Icon::Plus => {
            p.circle_stroke(c, s * 0.55, st);
            p.add(poly(&[(-0.25, 0.0), (0.25, 0.0)]));
            p.add(poly(&[(0.0, -0.25), (0.0, 0.25)]));
        }
    }
}

pub(super) fn type_icon(t: ProjectType) -> Icon {
    match t {
        ProjectType::VinylDecal => Icon::Bottle,
        ProjectType::IronOn => Icon::Shirt,
        ProjectType::Card => Icon::Card,
        ProjectType::CardstockCutout => Icon::Tag,
        ProjectType::Stickers => Icon::Sheet,
        ProjectType::Engrave => Icon::Plate,
        ProjectType::IronOnAccessories => Icon::Hat,
        ProjectType::Dtf => Icon::Labels,
        ProjectType::Blank => Icon::Plus,
    }
}

impl App {
    /// Open the "What do you want to make?" window, optionally on one project type.
    pub(super) fn open_new_project(&mut self, kind: Option<ProjectType>) {
        let (w, h) = kind
            .and_then(|k| projects::templates(k).first().map(|t| (t.sizes[0].1, t.sizes[0].2)))
            .unwrap_or((12.0, 12.0));
        self.new_project = Some(NewProject { kind, template: 0, size: 0, w, h, show_needs: false });
    }

    /// Start a new project of a kind, from a template (or a blank canvas).
    pub(super) fn start_project(&mut self, kind: ProjectType, template: Option<&str>, size: Vec2) {
        self.finish_text_edit();
        self.make_room_for_project(None);
        self.snapshot();
        self.items.clear();
        self.selection.clear();
        self.project_type = kind;
        self.design_area = template.map(|t| DesignArea { name: t.to_string(), size: [size.x, size.y] });
        self.project_name = template.map(|t| format!("{t} - {}", kind.label())).unwrap_or_else(|| "Blank Canvas".into());
        self.mirror = kind.mirrors();
        self.screen = Screen::Design;
        self.drawer = Drawer::Shapes;
        self.zoom = 1.0;
        self.pan = vec2(RULER + 36.0, RULER + 28.0);
        self.mat_index = 0;
        self.project_path = documents_dir().join(format!("{}.matcraft.json", safe_name(&self.project_name))).display().to_string();
        // a material that suits the project
        let want = match kind {
            ProjectType::Engrave => "Aluminum sheet (engrave)",
            ProjectType::VinylDecal => "Adhesive vinyl",
            ProjectType::IronOn | ProjectType::IronOnAccessories => "Iron-on (heat transfer)",
            ProjectType::Stickers => "Sticker paper",
            ProjectType::Card | ProjectType::CardstockCutout => "Cardstock (medium)",
            _ => "",
        };
        if let Some(i) = crate::materials::all_materials(&self.prefs.custom_materials).iter().position(|m| m.name == want) {
            self.material = i;
        }
        self.status.clear();
        self.auto_connect();
    }

    /// An engrave project with a filled heart, an outlined plate and engraved text (used by
    /// `--engrave-sample`, for checking the engraving views).
    pub fn engrave_sample(&mut self) {
        self.start_project(ProjectType::Engrave, Some("Engrave"), projects::ENGRAVE_AREA);
        let mut plate = Item::new("Plate", ShapeKind::RoundedSquare.unit_contours(), pos2(1.0, 1.0), vec2(6.0, 4.0), PALETTE[3]);
        plate.op = Operation::Engrave;
        let mut heart = Item::new("Heart", ShapeKind::Heart.unit_contours(), pos2(1.6, 1.6), vec2(2.4, 2.2), PALETTE[0]);
        heart.op = Operation::Engrave;
        heart.engrave.style = super::EngraveStyle::Fill;
        heart.engrave.spacing = 0.06;
        let mut shield = Item::new("Shield", ShapeKind::Shield.unit_contours(), pos2(4.4, 1.5), vec2(2.0, 2.5), PALETTE[2]);
        shield.op = Operation::Engrave;
        shield.engrave.style = super::EngraveStyle::Fill;
        shield.engrave.pattern = crate::geometry::FillPattern::CrossHatch;
        shield.engrave.spacing = 0.08;
        self.items.extend([plate, heart, shield]);
        self.add_text_item("Engraved", pos2(1.4, 5.4), PALETTE[1]);
        if let Some(t) = self.items.last_mut() {
            t.op = Operation::Engrave;
        }
        self.selection = vec![1];
    }

    /// Save the project into My Stuff (or where it was opened from).
    pub(super) fn save_project(&mut self) {
        let p = std::path::PathBuf::from(&self.project_path);
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let json = self.project_json();
        self.status = match std::fs::write(&p, &json) {
            Ok(()) => {
                self.last_saved_json = json;
                self.my_stuff = None;
                format!("Saved to My Stuff: {}", p.display())
            }
            Err(e) => format!("Couldn't save: {e}"),
        };
    }

    /// Open a project file (new format, or the earlier list of layers).
    pub(super) fn open_project_file(&mut self, path: &std::path::Path) -> Result<(), String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let (items, kind, area, name) = match serde_json::from_str::<projects::ProjectFile>(&text) {
            Ok(f) => (f.items, f.project_type, f.design_area, f.name),
            Err(_) => {
                let items: Vec<Item> = serde_json::from_str(&text).map_err(|e| e.to_string())?;
                let name = path.file_stem().map(|s| s.to_string_lossy().replace(".matcraft", "")).unwrap_or_default();
                (items, ProjectType::Blank, None, name)
            }
        };
        self.finish_text_edit();
        if self.make_room_for_project(Some(&path.display().to_string())) {
            // already open in a tab: that tab is now in front
            self.screen = Screen::Design;
            return Ok(());
        }
        self.snapshot();
        self.items = items;
        for it in &mut self.items {
            it.uid = new_uid();
            self.next_group = self.next_group.max(it.group.unwrap_or(0)).max(it.attach.unwrap_or(0));
        }
        self.project_type = kind;
        self.design_area = area;
        self.project_name = name;
        self.mirror = kind.mirrors();
        self.project_path = path.display().to_string();
        self.selection.clear();
        self.screen = Screen::Design;
        self.last_saved_json = self.project_json();
        self.auto_connect();
        Ok(())
    }

    fn scan_my_stuff(&mut self) {
        let mut list = Vec::new();
        if let Ok(rd) = std::fs::read_dir(documents_dir()) {
            for e in rd.flatten() {
                let path = e.path();
                let fname = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                if !fname.ends_with(".matcraft.json") {
                    continue;
                }
                let modified = e.metadata().ok().and_then(|m| m.modified().ok());
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                let (items, kind, name) = match serde_json::from_str::<projects::ProjectFile>(&text) {
                    Ok(f) => (f.items, f.project_type, f.name),
                    Err(_) => (
                        serde_json::from_str::<Vec<Item>>(&text).unwrap_or_default(),
                        ProjectType::Blank,
                        fname.trim_end_matches(".matcraft.json").to_string(),
                    ),
                };
                list.push(SavedProject { path, name, modified, kind, items });
            }
        }
        list.sort_by(|a, b| b.modified.cmp(&a.modified));
        self.my_stuff = Some(list);
    }

    /// The left navigation of the home page and My Stuff.
    fn home_nav(&mut self, ui: &mut Ui) {
        egui::Panel::left("home-nav")
            .exact_size(210.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::NONE.fill(SURFACE()).stroke(Stroke::new(1.0, BORDER())).inner_margin(Margin::symmetric(12, 16)))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                let mut nav = |ui: &mut Ui, label: &str, active: bool| -> bool {
                    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
                    if active {
                        ui.painter().rect_filled(r, 10.0, ACCENT_SOFT());
                    } else if resp.hovered() {
                        ui.painter().rect_filled(r, 10.0, SUBTLE());
                    }
                    ui.painter().text(r.left_center() + vec2(14.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(14.0), if active { ACCENT_DARK() } else { INK() });
                    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                };
                if nav(ui, "Home", self.screen == Screen::Home) {
                    self.screen = Screen::Home;
                }
                if nav(ui, "My Stuff", self.screen == Screen::MyStuff) {
                    self.my_stuff = None;
                    self.screen = Screen::MyStuff;
                }
                if nav(ui, "Canvas", false) {
                    self.screen = Screen::Design;
                    self.auto_connect();
                }
                ui.add_space(8.0);
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                ui.painter().rect_filled(r, 0.0, BORDER());
                ui.add_space(8.0);
                if nav(ui, "Machine", self.show_machine) {
                    self.show_machine = !self.show_machine;
                }
                if nav(ui, "Settings", self.show_settings) {
                    self.show_settings = !self.show_settings;
                }
                if nav(ui, "Compare", self.show_compare) {
                    self.show_compare = !self.show_compare;
                }
                // Home-layout chooser: four home designs are offered; the user picks one here and it
                // is remembered (prefs). Only shown while on Home so it doesn't clutter My Stuff.
                if self.screen == Screen::Home {
                    ui.add_space(10.0);
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                    ui.painter().rect_filled(r, 0.0, BORDER());
                    ui.add_space(10.0);
                    ui.label(RichText::new("HOME LAYOUT").size(10.5).strong().color(MUTED()));
                    ui.add_space(4.0);
                    let mut pick: Option<u8> = None;
                    for (i, name) in ["Studio", "Gallery", "Outcomes", "Console"].iter().enumerate() {
                        let v = (i + 1) as u8;
                        let active = self.prefs.home_variant == v;
                        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                        if active {
                            ui.painter().rect_filled(r, 8.0, ACCENT_SOFT());
                        } else if resp.hovered() {
                            ui.painter().rect_filled(r, 8.0, SUBTLE());
                        }
                        let fg = if active { ACCENT_DARK() } else { INK() };
                        ui.painter().text(r.left_center() + vec2(14.0, 0.0), Align2::LEFT_CENTER, format!("{v}"), FontId::proportional(12.0), if active { ACCENT_DARK() } else { MUTED() });
                        ui.painter().text(r.left_center() + vec2(32.0, 0.0), Align2::LEFT_CENTER, *name, FontId::proportional(13.0), fg);
                        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            pick = Some(v);
                        }
                    }
                    if let Some(v) = pick {
                        self.prefs.home_variant = v;
                        self.save_prefs();
                    }
                }
            });
    }

    pub(super) fn home_screen(&mut self, ui: &mut Ui) {
        self.home_nav(ui);
        if self.my_stuff.is_none() {
            self.scan_my_stuff();
        }
        let variant = self.prefs.home_variant;
        let act = egui::CentralPanel::no_frame()
            .frame(egui::Frame::NONE.fill(BG()))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .show(ui, |ui| match variant {
                        2 => self.home_gallery(ui),
                        3 => self.home_outcomes(ui),
                        4 => self.home_console(ui),
                        _ => self.home_studio(ui),
                    })
                    .inner
            })
            .inner;
        if let Some(act) = act {
            self.apply_home_act(act);
        }
    }

    /// Carry out whatever the user clicked on the home screen. Shared by all four iterations so each
    /// one keeps identical behaviour — only the layout differs.
    fn apply_home_act(&mut self, act: HomeAct) {
        match act {
            HomeAct::Blank => self.start_project(ProjectType::Blank, None, Vec2::ZERO),
            HomeAct::Upload => {
                self.start_project(ProjectType::Blank, None, Vec2::ZERO);
                self.drawer = Drawer::Upload;
            }
            HomeAct::Picker(kind) => self.open_new_project(kind),
            HomeAct::MyStuff => {
                self.my_stuff = None;
                self.screen = Screen::MyStuff;
            }
            HomeAct::Canvas => {
                self.screen = Screen::Design;
                self.auto_connect();
            }
            HomeAct::OpenMachine => self.show_machine = true,
            HomeAct::Connect => {
                self.auto_connect();
                self.show_machine = true;
            }
            HomeAct::Open(p) => {
                if let Err(e) = self.open_project_file(&p) {
                    self.status = format!("Couldn't open: {e}");
                }
            }
            HomeAct::Start(t, name, size) => self.start_project(t, Some(&name), size),
        }
    }

    /// The home search field. Mutates `home_search`; results are drawn by [`home_search_results`].
    fn home_search_field(&mut self, ui: &mut Ui, width: f32) {
        ui.add(
            egui::TextEdit::singleline(&mut self.home_search)
                .hint_text("Search project types…")
                .desired_width(width)
                .margin(Margin::symmetric(12, 9))
                .font(FontId::proportional(14.0)),
        );
    }

    /// Live search across every template; a click starts that project. Shown in every iteration when
    /// the search box has text, so searching works the same everywhere.
    fn home_search_results(&mut self, ui: &mut Ui) -> Option<HomeAct> {
        let q = self.home_search.trim().to_lowercase();
        if q.is_empty() {
            return None;
        }
        let mut act = None;
        ui.label(RichText::new("Matching projects").size(16.0).strong().color(INK()));
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(14.0, 14.0);
            let mut any = false;
            for t in ProjectType::ALL {
                for tpl in projects::templates(t) {
                    if tpl.name.to_lowercase().contains(&q) || t.label().to_lowercase().contains(&q) {
                        any = true;
                        if template_tile(ui, &tpl, false, 118.0).clicked() {
                            act = Some(HomeAct::Start(t, tpl.name.to_string(), vec2(tpl.sizes[0].1, tpl.sizes[0].2)));
                        }
                    }
                }
            }
            if !any {
                ui.label(RichText::new("Nothing matches. Try \"mug\", \"shirt\" or \"engrave\".").color(MUTED()));
            }
        });
        act
    }

    // -------------------------------------------------------------- iteration 1: Studio
    // Action-first, asymmetric. One big "start" column on the left (headline, search, the three
    // ways to begin a design) with a quieter "Jump back in" rail on the right for current + recent
    // work. The wordmark sits as a slim line above, never a marketing hero.
    fn home_studio(&mut self, ui: &mut Ui) -> Option<HomeAct> {
        let mut act: Option<HomeAct> = None;
        let current = self.items.len();
        let pname = self.project_name.clone();
        let list = self.my_stuff.clone().unwrap_or_default();
        egui::Frame::NONE.inner_margin(Margin { left: 44, right: 44, top: 28, bottom: 28 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let (wr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
            draw_wordmark(ui.painter(), wr.left_center(), 27.0);
            ui.add_space(26.0);

            let full = ui.available_width();
            let gap = 30.0;
            let right_w = (full * 0.34).clamp(280.0, 340.0);
            let left_w = (full - right_w - gap).max(320.0);

            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(vec2(left_w, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_min_width(left_w);
                    ui.label(RichText::new("What will you make today?").size(30.0).strong().color(INK()));
                    ui.add_space(5.0);
                    ui.label(RichText::new("Start a fresh mat, bring in your own art, or pick a project type and we'll set it up.").size(14.0).color(MUTED()));
                    ui.add_space(20.0);
                    self.home_search_field(ui, left_w - 2.0);
                    ui.add_space(20.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        if hero_button(ui, "Blank canvas", "New", true).clicked() {
                            act = Some(HomeAct::Blank);
                        }
                        if hero_button(ui, "Upload image / SVG", "Upload", false).clicked() {
                            act = Some(HomeAct::Upload);
                        }
                        if hero_button(ui, "Project types", "Shapes", false).clicked() {
                            act = Some(HomeAct::Picker(None));
                        }
                    });
                });
                ui.add_space(gap);
                ui.allocate_ui_with_layout(vec2(right_w, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_min_width(right_w);
                    if let Some(a) = jump_back_panel(ui, current, &pname, &list) {
                        act = Some(a);
                    }
                });
            });

            if !self.home_search.trim().is_empty() {
                ui.add_space(24.0);
                if let Some(a) = self.home_search_results(ui) {
                    act = Some(a);
                }
            }
        });
        act
    }

    // -------------------------------------------------------------- iteration 2: Gallery
    // Project-library first. A slim top bar carries the wordmark, search and the entry chips; the
    // body is a big wall of saved work, with "continue" as the first tile and a dashed "new" tile at
    // the end. For people who live in their past projects.
    fn home_gallery(&mut self, ui: &mut Ui) -> Option<HomeAct> {
        let mut act: Option<HomeAct> = None;
        let current = self.items.len();
        let pname = self.project_name.clone();
        let list = self.my_stuff.clone().unwrap_or_default();
        egui::Frame::NONE
            .fill(SURFACE())
            .stroke(Stroke::new(1.0, BORDER()))
            .inner_margin(Margin { left: 28, right: 28, top: 13, bottom: 13 })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (wr, _) = ui.allocate_exact_size(vec2(176.0, 30.0), Sense::hover());
                    draw_wordmark(ui.painter(), wr.left_center(), 25.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if chip_button(ui, "Project types", "Shapes").clicked() {
                            act = Some(HomeAct::Picker(None));
                        }
                        if chip_button(ui, "Upload", "Upload").clicked() {
                            act = Some(HomeAct::Upload);
                        }
                        if chip_button(ui, "New blank", "New").clicked() {
                            act = Some(HomeAct::Blank);
                        }
                        ui.add_space(6.0);
                        self.home_search_field(ui, 230.0);
                    });
                });
            });
        egui::Frame::NONE.inner_margin(Margin { left: 28, right: 28, top: 22, bottom: 24 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !self.home_search.trim().is_empty() {
                if let Some(a) = self.home_search_results(ui) {
                    act = Some(a);
                }
                return;
            }
            ui.horizontal(|ui| {
                ui.label(RichText::new("Your projects").size(20.0).strong().color(INK()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if link_button(ui, "See all in My Stuff").clicked() {
                        act = Some(HomeAct::MyStuff);
                    }
                });
            });
            ui.label(RichText::new("Pick up a recent design, or start a new one.").size(12.5).color(MUTED()));
            ui.add_space(16.0);
            if current == 0 && list.is_empty() {
                gallery_empty(ui, &mut act);
                return;
            }
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(16.0, 16.0);
                if current > 0 && continue_tile(ui, &pname, current).clicked() {
                    act = Some(HomeAct::Canvas);
                }
                for sp in list.iter().take(11) {
                    if project_tile(ui, sp).clicked() {
                        act = Some(HomeAct::Open(sp.path.clone()));
                    }
                }
                if new_tile(ui).clicked() {
                    act = Some(HomeAct::Picker(None));
                }
            });
        });
        act
    }

    // -------------------------------------------------------------- iteration 3: Outcomes
    // Guided by what you want to make. A restrained banner band up top (wordmark + a utility row of
    // search / blank / upload), then a grid of project-type tiles as the main event, each opening the
    // picker already on that type. Recent work is a modest strip underneath.
    fn home_outcomes(&mut self, ui: &mut Ui) -> Option<HomeAct> {
        let mut act: Option<HomeAct> = None;
        let current = self.items.len();
        let pname = self.project_name.clone();
        let list = self.my_stuff.clone().unwrap_or_default();

        let full_w = ui.available_width();
        let (band, _) = ui.allocate_exact_size(vec2(full_w, 90.0), Sense::hover());
        ui.painter().rect_filled(band, 0.0, SURFACE());
        ui.painter().rect_filled(Rect::from_min_max(band.left_top(), pos2(band.right(), band.top() + 3.0)), 0.0, ACCENT);
        ui.painter().line_segment([band.left_bottom(), band.right_bottom()], Stroke::new(1.0, BORDER()));
        draw_wordmark(ui.painter(), band.left_center() + vec2(44.0, 0.0), 29.0);
        let util = Rect::from_min_max(pos2(band.right() - 474.0, band.top()), band.right_bottom());
        let mut uui = ui.new_child(egui::UiBuilder::new().max_rect(util.shrink2(vec2(44.0, 29.0))).layout(Layout::right_to_left(Align::Center)));
        {
            let ui = &mut uui;
            if chip_button(ui, "Upload", "Upload").clicked() {
                act = Some(HomeAct::Upload);
            }
            if chip_button(ui, "Blank", "New").clicked() {
                act = Some(HomeAct::Blank);
            }
            ui.add_space(6.0);
            self.home_search_field(ui, 200.0);
        }

        egui::Frame::NONE.inner_margin(Margin { left: 44, right: 44, top: 22, bottom: 24 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !self.home_search.trim().is_empty() {
                if let Some(a) = self.home_search_results(ui) {
                    act = Some(a);
                }
                return;
            }
            ui.label(RichText::new("What do you want to make?").size(22.0).strong().color(INK()));
            ui.label(RichText::new("Choose a project type and MatCraft sets the size, material and tools for you.").size(13.0).color(MUTED()));
            ui.add_space(16.0);

            let kinds: Vec<ProjectType> = ProjectType::ALL.into_iter().filter(|t| *t != ProjectType::Blank).collect();
            let cols = 4.0;
            let gap = 16.0;
            let cw = ((ui.available_width() - gap * (cols - 1.0)) / cols).max(150.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(gap, gap);
                for t in kinds {
                    if outcome_card(ui, t, cw, 132.0).clicked() {
                        act = Some(HomeAct::Picker(Some(t)));
                    }
                }
            });

            ui.add_space(24.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Recent projects").size(16.0).strong().color(INK()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if link_button(ui, "See all in My Stuff").clicked() {
                        act = Some(HomeAct::MyStuff);
                    }
                });
            });
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(14.0, 14.0);
                if current > 0 && continue_tile(ui, &pname, current).clicked() {
                    act = Some(HomeAct::Canvas);
                }
                if current == 0 && list.is_empty() {
                    ui.label(RichText::new("Saved projects appear here once you save your first design.").color(MUTED()));
                }
                for sp in list.iter().take(5) {
                    if project_tile(ui, sp).clicked() {
                        act = Some(HomeAct::Open(sp.path.clone()));
                    }
                }
            });
        });
        act
    }

    // -------------------------------------------------------------- iteration 4: Console
    // A workspace dashboard. Header carries the wordmark, a live machine-status pill and search. Two
    // columns below: a "quick start" list plus a machine card on the left, current + recent work on
    // the right. For the maker who wants the machine state in view before they cut.
    fn home_console(&mut self, ui: &mut Ui) -> Option<HomeAct> {
        let mut act: Option<HomeAct> = None;
        let current = self.items.len();
        let pname = self.project_name.clone();
        let list = self.my_stuff.clone().unwrap_or_default();
        let connected = self.connected.clone();
        let connecting = self.connecting;

        egui::Frame::NONE
            .fill(SURFACE())
            .stroke(Stroke::new(1.0, BORDER()))
            .inner_margin(Margin { left: 28, right: 28, top: 13, bottom: 13 })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (wr, _) = ui.allocate_exact_size(vec2(168.0, 30.0), Sense::hover());
                    draw_wordmark(ui.painter(), wr.left_center(), 25.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if machine_pill(ui, &connected, connecting).clicked() {
                            act = Some(HomeAct::OpenMachine);
                        }
                        ui.add_space(8.0);
                        self.home_search_field(ui, 210.0);
                    });
                });
            });

        egui::Frame::NONE.inner_margin(Margin { left: 28, right: 28, top: 20, bottom: 24 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !self.home_search.trim().is_empty() {
                if let Some(a) = self.home_search_results(ui) {
                    act = Some(a);
                }
                return;
            }
            let full = ui.available_width();
            let gap = 24.0;
            let left_w = (full * 0.36).clamp(260.0, 310.0);
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(vec2(left_w, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_min_width(left_w);
                    card(ui, |ui| {
                        ui.label(RichText::new("Quick start").size(14.0).strong().color(INK()));
                        ui.add_space(8.0);
                        if quick_row(ui, "Blank canvas", "Start with an empty mat", "New").clicked() {
                            act = Some(HomeAct::Blank);
                        }
                        if quick_row(ui, "Upload image / SVG", "Bring in SVG, DXF or a photo", "Upload").clicked() {
                            act = Some(HomeAct::Upload);
                        }
                        if quick_row(ui, "Project types", "Cards, vinyl, iron-on, engrave", "Shapes").clicked() {
                            act = Some(HomeAct::Picker(None));
                        }
                    });
                    ui.add_space(14.0);
                    if let Some(a) = machine_card(ui, &connected, connecting) {
                        act = Some(a);
                    }
                });
                ui.add_space(gap);
                ui.allocate_ui_with_layout(vec2(ui.available_width(), 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_min_width(ui.available_width());
                    if current > 0 {
                        card(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new("Continue designing").size(15.0).strong().color(INK()));
                                    ui.label(RichText::new(format!("{pname}  ·  {current} layer(s)")).color(MUTED()));
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if primary_button(ui, "Open canvas").clicked() {
                                        act = Some(HomeAct::Canvas);
                                    }
                                });
                            });
                        });
                        ui.add_space(14.0);
                    }
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Recent projects").size(16.0).strong().color(INK()));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if link_button(ui, "See all in My Stuff").clicked() {
                                act = Some(HomeAct::MyStuff);
                            }
                        });
                    });
                    ui.add_space(10.0);
                    if list.is_empty() {
                        ui.label(RichText::new("Projects you save appear here. Start one from the left.").color(MUTED()));
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(14.0, 14.0);
                        for sp in list.iter().take(6) {
                            if project_tile(ui, sp).clicked() {
                                act = Some(HomeAct::Open(sp.path.clone()));
                            }
                        }
                    });
                });
            });
        });
        act
    }

    pub(super) fn my_stuff_screen(&mut self, ui: &mut Ui) {
        self.home_nav(ui);
        if self.my_stuff.is_none() {
            self.scan_my_stuff();
        }
        let mut open_path: Option<std::path::PathBuf> = None;
        let mut refresh = false;
        egui::CentralPanel::no_frame().frame(egui::Frame::NONE.fill(BG()).inner_margin(Margin::symmetric(28, 20))).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Projects").size(22.0).strong().color(INK()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, "+ New Project").clicked() {
                        self.open_new_project(None);
                    }
                    if secondary_button(ui, "Open a file...").clicked() {
                        if let Some(p) = rfd::FileDialog::new().add_filter("MatCraft project", &["json"]).set_title("Open project").pick_file() {
                            open_path = Some(p);
                        }
                    }
                    if secondary_button(ui, "Refresh").clicked() {
                        refresh = true;
                    }
                    ui.add(egui::TextEdit::singleline(&mut self.home_search).hint_text("Search my projects").desired_width(220.0));
                });
            });
            ui.label(RichText::new(format!("Saved in {}", documents_dir().display())).size(12.0).color(MUTED()));
            ui.add_space(10.0);
            let q = self.home_search.trim().to_lowercase();
            let list: Vec<SavedProject> = self.my_stuff.clone().unwrap_or_default().into_iter().filter(|p| q.is_empty() || p.name.to_lowercase().contains(&q)).collect();
            if list.is_empty() {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("No saved projects yet").size(16.0).strong().color(INK()));
                    ui.label(RichText::new("Use Save on the canvas and your projects collect here.").color(MUTED()));
                });
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for sp in &list {
                        if project_tile(ui, sp).clicked() {
                            open_path = Some(sp.path.clone());
                        }
                    }
                });
            });
        });
        if refresh {
            self.my_stuff = None;
        }
        if let Some(p) = open_path {
            if let Err(e) = self.open_project_file(&p) {
                self.status = format!("Couldn't open: {e}");
            }
        }
    }

    pub(super) fn new_project_window(&mut self, ctx: &egui::Context) {
        let Some(np) = self.new_project.as_mut() else { return };
        let mut open = true;
        let mut start: Option<(ProjectType, Option<String>, Vec2)> = None;
        let mut cancel = false;
        let screen = ctx.content_rect();
        egui::Window::new(RichText::new("What do you want to make?").strong().size(18.0))
            .id(egui::Id::unique("new-project"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_rect(Rect::from_center_size(screen.center(), vec2((screen.width() * 0.72).max(760.0), (screen.height() * 0.78).max(520.0))))
            .show(ctx, |ui| {
                ui.label(RichText::new("Pick a project type, or start from scratch.").color(MUTED()));
                ui.add_space(6.0);
                let full = ui.available_rect_before_wrap();
                let foot = 48.0;
                let side_w = 190.0;
                // left list of project types
                let left = Rect::from_min_size(full.min, vec2(side_w, full.height() - foot));
                let mut lui = ui.new_child(egui::UiBuilder::new().max_rect(left).layout(Layout::top_down(Align::Min)));
                {
                    let ui = &mut lui;
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new("Project Types").size(12.5).strong().color(MUTED()));
                    let mut row = |ui: &mut Ui, label: &str, icon: Icon, sel: bool| -> bool {
                        let (r, resp) = ui.allocate_exact_size(vec2(side_w - 8.0, 30.0), Sense::click());
                        if sel {
                            ui.painter().rect_filled(r, 8.0, ACCENT_SOFT());
                        } else if resp.hovered() {
                            ui.painter().rect_filled(r, 8.0, SUBTLE());
                        }
                        draw_template_icon(ui.painter(), Rect::from_center_size(r.left_center() + vec2(16.0, 0.0), vec2(16.0, 16.0)), icon, if sel { ACCENT_DARK() } else { INK() });
                        ui.painter().text(r.left_center() + vec2(32.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(13.0), if sel { ACCENT_DARK() } else { INK() });
                        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                    };
                    if row(ui, "All Project Types", Icon::Labels, np.kind.is_none()) {
                        np.kind = None;
                        np.template = 0;
                    }
                    for t in ProjectType::ALL.iter().filter(|t| **t != ProjectType::Blank) {
                        if row(ui, t.label(), type_icon(*t), np.kind == Some(*t)) {
                            np.kind = Some(*t);
                            np.template = 0;
                            np.size = 0;
                            if let Some(tpl) = projects::templates(*t).first() {
                                np.w = tpl.sizes[0].1;
                                np.h = tpl.sizes[0].2;
                            }
                        }
                    }
                    ui.add_space(8.0);
                    ui.label(RichText::new("Design From Scratch").size(12.5).strong().color(MUTED()));
                    if row(ui, "Blank Canvas", Icon::Plus, np.kind == Some(ProjectType::Blank)) {
                        np.kind = Some(ProjectType::Blank);
                    }
                }
                // right side
                let right = Rect::from_min_max(pos2(left.right() + 14.0, full.top()), pos2(full.right(), full.bottom() - foot));
                let mut rui = ui.new_child(egui::UiBuilder::new().max_rect(right).layout(Layout::top_down(Align::Min)));
                {
                    let ui = &mut rui;
                    match np.kind {
                        None => {
                            egui::ScrollArea::vertical().id_salt("all-templates").show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    for t in ProjectType::ALL {
                                        for tpl in projects::templates(t) {
                                            if template_tile(ui, &tpl, false, 128.0).clicked() {
                                                np.kind = Some(t);
                                                np.template = projects::templates(t).iter().position(|x| x.name == tpl.name).unwrap_or(0);
                                                np.size = 0;
                                                np.w = tpl.sizes[0].1;
                                                np.h = tpl.sizes[0].2;
                                            }
                                        }
                                    }
                                });
                            });
                        }
                        Some(ProjectType::Blank) => {
                            card(ui, |ui| {
                                ui.add_space(20.0);
                                ui.label(RichText::new("Ready to design from scratch?").size(20.0).strong().color(INK()));
                                ui.add_space(40.0);
                                ui.label(RichText::new("A blank canvas is yours to shape. Press Start Designing to begin.").size(15.0).color(INK()));
                                ui.label(RichText::new("New to this? Starting from a project type sets up the size and settings for you.").color(MUTED()));
                                ui.add_space(20.0);
                            });
                        }
                        Some(ProjectType::Engrave) => {
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("Things to know about engraving").size(18.0).strong().color(INK()));
                            });
                            ui.add_space(10.0);
                            let tips = [
                                (Icon::Plate, "Use the right supplies", "Engrave metal, acrylic, leather and other engravable blanks with the Engrave Tip or the Engraving Tool."),
                                (Icon::Holder, "Ready to engrave", "Shapes, text and pictures you add are set to Engrave straight away, so you can start designing."),
                                (Icon::Sheet, "Secure your material", "Place the material on the mat where it sits on screen, and tape it down on all sides so it can't shift."),
                            ];
                            ui.columns(3, |cols| {
                                for (k, (icon, title, text)) in tips.iter().enumerate() {
                                    let ui = &mut cols[k];
                                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 130.0), Sense::hover());
                                    ui.painter().rect_filled(r, 12.0, SUBTLE());
                                    draw_template_icon(ui.painter(), Rect::from_center_size(r.center(), vec2(80.0, 80.0)), *icon, MUTED());
                                    ui.add_space(6.0);
                                    ui.label(RichText::new(*title).strong().color(INK()));
                                    ui.label(RichText::new(*text).size(12.5).color(MUTED()));
                                }
                            });
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(format!(
                                    "Design area {} x {} in. Your design is engraved exactly where it sits in that area.",
                                    projects::ENGRAVE_AREA.x, projects::ENGRAVE_AREA.y
                                ))
                                .color(MUTED()),
                            );
                        }
                        Some(kind) => {
                            let tpls = projects::templates(kind);
                            // what you need
                            egui::Frame::NONE.fill(SELECT_SOFT()).corner_radius(10).inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                let resp = ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("Tools & materials needed for {}", kind.label())).color(INK()));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui.small_button(if np.show_needs { "Hide" } else { "Show" }).clicked() {
                                            np.show_needs = !np.show_needs;
                                        }
                                    });
                                });
                                let _ = resp;
                                if np.show_needs {
                                    ui.label(RichText::new(kind.needs()).size(13.0).color(MUTED()));
                                }
                            });
                            ui.add_space(8.0);
                            let tiles_w = (ui.available_width() - 250.0).max(300.0);
                            ui.horizontal_top(|ui| {
                                ui.allocate_ui_with_layout(vec2(tiles_w, ui.available_height()), Layout::top_down(Align::Min), |ui| {
                                    egui::ScrollArea::vertical().id_salt("kind-templates").show(ui, |ui| {
                                        ui.horizontal_wrapped(|ui| {
                                            for (k, tpl) in tpls.iter().enumerate() {
                                                if template_tile(ui, tpl, k == np.template, 128.0).clicked() {
                                                    np.template = k;
                                                    np.size = 0;
                                                    np.w = tpl.sizes[0].1;
                                                    np.h = tpl.sizes[0].2;
                                                }
                                            }
                                        });
                                    });
                                });
                                ui.add_space(12.0);
                                ui.vertical(|ui| {
                                    ui.set_width(230.0);
                                    if let Some(tpl) = tpls.get(np.template) {
                                        let label = if kind == ProjectType::Stickers { "Printable material size" } else { "Size" };
                                        ui.label(RichText::new(label).strong().color(INK()));
                                        egui::ComboBox::from_id_salt("tpl-size").selected_text(tpl.sizes[np.size.min(tpl.sizes.len() - 1)].0).width(220.0).show_ui(ui, |ui| {
                                            for (k, s) in tpl.sizes.iter().enumerate() {
                                                if ui.selectable_label(k == np.size, s.0).clicked() {
                                                    np.size = k;
                                                    np.w = s.1;
                                                    np.h = s.2;
                                                }
                                            }
                                        });
                                        ui.add_space(8.0);
                                        ui.label(RichText::new("Design area size (in)").strong().color(INK()));
                                        ui.horizontal(|ui| {
                                            ui.add(egui::DragValue::new(&mut np.w).speed(0.05).range(0.25..=24.0).prefix("W ").fixed_decimals(2));
                                            ui.add(egui::DragValue::new(&mut np.h).speed(0.05).range(0.25..=48.0).prefix("H ").fixed_decimals(2));
                                        });
                                        if kind == ProjectType::Stickers {
                                            ui.add_space(8.0);
                                            ui.label(
                                                RichText::new("Stickers need printable sticker paper and an inkjet printer. Calibrate print then cut on your machine before printing.")
                                                    .size(12.0)
                                                    .color(MUTED()),
                                            );
                                        }
                                        if kind.mirrors() {
                                            ui.add_space(8.0);
                                            ui.label(RichText::new("Iron-on designs are cut mirrored; that's switched on for you.").size(12.0).color(MUTED()));
                                        }
                                    }
                                });
                            });
                        }
                    }
                }
                // footer buttons
                let fr = Rect::from_min_max(pos2(full.left(), full.bottom() - foot + 8.0), full.max);
                let mut fui = ui.new_child(egui::UiBuilder::new().max_rect(fr).layout(Layout::right_to_left(Align::Center)));
                {
                    let ui = &mut fui;
                    let ready = np.kind.is_some();
                    let go = ui.add_enabled(
                        ready,
                        egui::Button::new(RichText::new("Start Designing").color(Color32::WHITE).strong())
                            .fill(ACCENT)
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(16))
                            .min_size(vec2(150.0, 34.0)),
                    );
                    if go.clicked() {
                        if let Some(kind) = np.kind {
                            match kind {
                                ProjectType::Blank => start = Some((kind, None, Vec2::ZERO)),
                                ProjectType::Engrave => start = Some((kind, Some("Engrave".into()), projects::ENGRAVE_AREA)),
                                _ => {
                                    let tpls = projects::templates(kind);
                                    if let Some(tpl) = tpls.get(np.template) {
                                        start = Some((kind, Some(tpl.name.to_string()), vec2(np.w, np.h)));
                                    }
                                }
                            }
                        }
                    }
                    if ui
                        .add(egui::Button::new(RichText::new("Cancel").color(ACCENT_DARK())).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, ACCENT)).corner_radius(CornerRadius::same(16)).min_size(vec2(100.0, 34.0)))
                        .clicked()
                    {
                        cancel = true;
                    }
                }
                ui.allocate_rect(full, Sense::hover());
            });
        if let Some((kind, tpl, size)) = start {
            self.new_project = None;
            self.start_project(kind, tpl.as_deref(), size);
        } else if cancel || !open {
            self.new_project = None;
        }
    }
}

/// A file-name-safe version of a project name.
pub(super) fn safe_name(s: &str) -> String {
    let t: String = s.chars().map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' { c } else { '_' }).collect();
    let t = t.trim().to_string();
    if t.is_empty() {
        "Untitled".into()
    } else {
        t
    }
}

/// A tile for a template in the project picker.
fn template_tile(ui: &mut Ui, tpl: &Template, selected: bool, w: f32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(w, w + 26.0), Sense::click());
    let hovered = resp.hovered();
    if hovered || selected {
        ui.painter().add(shadow(10, 18).as_shape(r, CornerRadius::same(12)));
    }
    ui.painter().rect_filled(r, 12.0, SURFACE());
    ui.painter().rect_stroke(r, 12.0, Stroke::new(if selected { 2.0 } else { 1.0 }, if selected { ACCENT } else { BORDER() }), StrokeKind::Inside);
    let pic = Rect::from_min_size(r.min + vec2(8.0, 8.0), vec2(w - 16.0, w - 16.0));
    ui.painter().rect_filled(pic, 8.0, SUBTLE());
    draw_template_icon(ui.painter(), pic.shrink(w * 0.18), tpl.icon, MUTED());
    let g = ui.painter().layout(tpl.name.to_string(), FontId::proportional(12.0), INK(), w - 10.0);
    let gw = g.size().x;
    ui.painter().galley(pos2(r.center().x - gw / 2.0, pic.bottom() + 6.0), g, INK());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A tile for a saved project: a small drawing of its layers and its name.
fn project_tile(ui: &mut Ui, sp: &SavedProject) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(170.0, 196.0), Sense::click());
    if resp.hovered() {
        ui.painter().add(shadow(10, 18).as_shape(r, CornerRadius::same(12)));
    }
    ui.painter().rect_filled(r, 12.0, SURFACE());
    ui.painter().rect_stroke(r, 12.0, Stroke::new(1.0, BORDER()), StrokeKind::Inside);
    let pic = Rect::from_min_size(r.min + vec2(8.0, 8.0), vec2(154.0, 140.0));
    ui.painter().rect_filled(pic, 8.0, SUBTLE());
    let b = sp.items.iter().filter(|i| i.visible).fold(Rect::NOTHING, |acc, i| acc.union(i.world_bounds()));
    if b.is_finite() && b.width() > 0.0 {
        let k = ((pic.width() - 20.0) / b.width()).min((pic.height() - 20.0) / b.height().max(1e-3));
        let off = pic.center() - b.center().to_vec2() * k;
        let to_s = |q: Pos2| off + q.to_vec2() * k;
        let painter = ui.painter_at(pic);
        for it in sp.items.iter().filter(|i| i.visible) {
            draw_item(&painter, it, &to_s, Vec2::ZERO, None, None, None);
        }
    }
    let mut name = sp.name.clone();
    if name.chars().count() > 22 {
        name = name.chars().take(21).collect::<String>() + "…";
    }
    ui.painter().text(pos2(r.left() + 10.0, pic.bottom() + 14.0), Align2::LEFT_CENTER, name, FontId::proportional(13.0), INK());
    let when = sp
        .modified
        .and_then(|m| m.elapsed().ok())
        .map(|d| {
            let m = d.as_secs() / 60;
            if m < 1 {
                "just now".to_string()
            } else if m < 60 {
                format!("{m} min ago")
            } else if m < 60 * 24 {
                format!("{} h ago", m / 60)
            } else {
                format!("{} days ago", m / 60 / 24)
            }
        })
        .unwrap_or_default();
    ui.painter().text(pos2(r.left() + 10.0, pic.bottom() + 32.0), Align2::LEFT_CENTER, format!("{}  ·  {when}", sp.kind.label()), FontId::proportional(11.0), MUTED());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

// ---------------------------------------------------------------- home iteration helpers

/// The MatCraft wordmark: a small "cutting mat" glyph with a blade stroke, then "Mat" + "Craft". A
/// restrained, branded line — never a giant marketing hero. `pos` is its left-centre; `h` the mark
/// height. Returns the total width drawn.
fn draw_wordmark(p: &egui::Painter, pos: Pos2, h: f32) -> f32 {
    let mark = Rect::from_min_size(pos2(pos.x, pos.y - h / 2.0), vec2(h, h));
    let rad = h * 0.26;
    p.rect_filled(mark, rad, ACCENT_SOFT());
    p.rect_stroke(mark, rad, Stroke::new(1.6, ACCENT), StrokeKind::Inside);
    // faint mat grid
    let grid = ACCENT.gamma_multiply(0.32);
    for k in 1..3 {
        let t = k as f32 / 3.0;
        p.line_segment([pos2(mark.left() + mark.width() * t, mark.top() + 4.0), pos2(mark.left() + mark.width() * t, mark.bottom() - 4.0)], Stroke::new(0.8, grid));
        p.line_segment([pos2(mark.left() + 4.0, mark.top() + mark.height() * t), pos2(mark.right() - 4.0, mark.top() + mark.height() * t)], Stroke::new(0.8, grid));
    }
    // a blade cut across the mat
    let a = mark.left_bottom() + vec2(mark.width() * 0.24, -mark.height() * 0.20);
    let b = mark.right_top() + vec2(-mark.width() * 0.16, mark.height() * 0.26);
    p.line_segment([a, b], Stroke::new(2.2, ACCENT_DARK()));
    let dir = (b - a).normalized();
    let perp = vec2(-dir.y, dir.x);
    p.add(Shape::convex_polygon(vec![b, b - dir * 6.0 + perp * 3.0, b - dir * 6.0 - perp * 3.0], ACCENT_DARK(), Stroke::NONE));
    // wordmark text
    let font = FontId::proportional(h * 0.74);
    let g1 = p.layout_no_wrap("Mat".to_string(), font.clone(), INK());
    let g2 = p.layout_no_wrap("Craft".to_string(), font, ACCENT_DARK());
    let tx = mark.right() + h * 0.34;
    p.galley(pos2(tx, pos.y - g1.size().y / 2.0), g1.clone(), INK());
    p.galley(pos2(tx + g1.size().x, pos.y - g2.size().y / 2.0), g2.clone(), ACCENT_DARK());
    (tx + g1.size().x + g2.size().x) - pos.x
}

/// A shortened copy of `s` with an ellipsis if it is longer than `max` characters.
fn ellipsize(s: &str, max: usize) -> String {
    if s.chars().count() > max {
        s.chars().take(max.saturating_sub(1)).collect::<String>() + "…"
    } else {
        s.to_string()
    }
}

/// "3 h ago" style relative time for a saved project's modified time.
fn ago(modified: Option<std::time::SystemTime>) -> String {
    modified
        .and_then(|m| m.elapsed().ok())
        .map(|d| {
            let m = d.as_secs() / 60;
            if m < 1 {
                "just now".to_string()
            } else if m < 60 {
                format!("{m} min ago")
            } else if m < 60 * 24 {
                format!("{} h ago", m / 60)
            } else {
                format!("{} days ago", m / 60 / 24)
            }
        })
        .unwrap_or_default()
}

/// A pill action button with a line icon. `primary` fills it with the accent; otherwise it is an
/// outlined surface button. Used by the Studio iteration's three ways to begin.
fn hero_button(ui: &mut Ui, label: &str, icon: &str, primary: bool) -> egui::Response {
    let font = FontId::proportional(14.5);
    let g = ui.painter().layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE);
    let w = g.size().x + 54.0;
    let (r, resp) = ui.allocate_exact_size(vec2(w, 44.0), Sense::click());
    let hov = resp.hovered();
    let (fill, fg) = if primary {
        (if hov { ACCENT.gamma_multiply(0.92) } else { ACCENT }, Color32::WHITE)
    } else {
        (if hov { SUBTLE() } else { SURFACE() }, INK())
    };
    if primary && hov {
        ui.painter().add(shadow(12, 40).as_shape(r, CornerRadius::same(12)));
    }
    ui.painter().rect_filled(r, 12.0, fill);
    if !primary {
        ui.painter().rect_stroke(r, 12.0, Stroke::new(1.0, if hov { ACCENT } else { BORDER() }), StrokeKind::Inside);
    }
    draw_icon(ui.painter(), pos2(r.left() + 22.0, r.center().y), icon, fg);
    ui.painter().text(pos2(r.left() + 40.0, r.center().y), Align2::LEFT_CENTER, label, font, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A small outlined chip with a line icon (top-bar entries in the Gallery / Outcomes iterations).
fn chip_button(ui: &mut Ui, label: &str, icon: &str) -> egui::Response {
    let font = FontId::proportional(13.0);
    let g = ui.painter().layout_no_wrap(label.to_string(), font.clone(), INK());
    let w = g.size().x + 42.0;
    let (r, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
    let hov = resp.hovered();
    ui.painter().rect_filled(r, 9.0, if hov { SUBTLE() } else { SURFACE() });
    ui.painter().rect_stroke(r, 9.0, Stroke::new(1.0, if hov { ACCENT } else { BORDER() }), StrokeKind::Inside);
    draw_icon(ui.painter(), pos2(r.left() + 18.0, r.center().y), icon, INK());
    ui.painter().text(pos2(r.left() + 32.0, r.center().y), Align2::LEFT_CENTER, label, font, INK());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A quiet text link in the accent colour ("See all in My Stuff").
fn link_button(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(12.5).color(ACCENT_DARK()))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(6)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The Studio iteration's right-hand rail: continue the current design and a short list of recent
/// projects, with a link into My Stuff.
fn jump_back_panel(ui: &mut Ui, current: usize, pname: &str, list: &[SavedProject]) -> Option<HomeAct> {
    let mut act = None;
    card(ui, |ui| {
        ui.label(RichText::new("Jump back in").size(15.0).strong().color(INK()));
        ui.add_space(10.0);
        if current > 0 {
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::click());
            let hov = resp.hovered();
            ui.painter().rect_filled(r, 10.0, if hov { PRESSED() } else { ACCENT_SOFT() });
            ui.painter().text(pos2(r.left() + 14.0, r.center().y - 9.0), Align2::LEFT_CENTER, "Continue designing", FontId::proportional(13.5), ACCENT_DARK());
            ui.painter().text(pos2(r.left() + 14.0, r.center().y + 10.0), Align2::LEFT_CENTER, format!("{}  ·  {current} layer(s)", ellipsize(pname, 20)), FontId::proportional(11.5), MUTED());
            ui.painter().text(pos2(r.right() - 14.0, r.center().y), Align2::RIGHT_CENTER, "Open  →", FontId::proportional(13.0), ACCENT_DARK());
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                act = Some(HomeAct::Canvas);
            }
            ui.add_space(12.0);
        }
        if list.is_empty() {
            if current == 0 {
                ui.label(RichText::new("Projects you save show up here, ready to reopen.").size(12.5).color(MUTED()));
            }
        } else {
            for sp in list.iter().take(4) {
                if recent_row(ui, sp).clicked() {
                    act = Some(HomeAct::Open(sp.path.clone()));
                }
            }
            ui.add_space(6.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if link_button(ui, "See all in My Stuff").clicked() {
                    act = Some(HomeAct::MyStuff);
                }
            });
        }
    });
    act
}

/// A compact recent-project row: type icon, name and when it was last saved.
fn recent_row(ui: &mut Ui, sp: &SavedProject) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 9.0, SUBTLE());
    }
    let disc = Rect::from_center_size(r.left_center() + vec2(23.0, 0.0), vec2(34.0, 34.0));
    ui.painter().rect_filled(disc, 9.0, ACCENT_SOFT());
    draw_template_icon(ui.painter(), disc.shrink(8.0), type_icon(sp.kind), ACCENT_DARK());
    ui.painter().text(pos2(disc.right() + 12.0, r.center().y - 8.0), Align2::LEFT_CENTER, ellipsize(&sp.name, 22), FontId::proportional(13.5), INK());
    ui.painter().text(pos2(disc.right() + 12.0, r.center().y + 9.0), Align2::LEFT_CENTER, format!("{}  ·  {}", sp.kind.label(), ago(sp.modified)), FontId::proportional(11.0), MUTED());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The "continue designing" tile used in the gallery/outcomes grids: an accent-framed card with a
/// resume glyph in place of a thumbnail.
fn continue_tile(ui: &mut Ui, pname: &str, current: usize) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(170.0, 196.0), Sense::click());
    let hov = resp.hovered();
    if hov {
        ui.painter().add(shadow(12, 22).as_shape(r, CornerRadius::same(12)));
    }
    ui.painter().rect_filled(r, 12.0, ACCENT_SOFT());
    ui.painter().rect_stroke(r, 12.0, Stroke::new(1.5, ACCENT), StrokeKind::Inside);
    let pic = Rect::from_min_size(r.min + vec2(8.0, 8.0), vec2(154.0, 140.0));
    ui.painter().rect_filled(pic, 8.0, SURFACE());
    let c = pic.center();
    ui.painter().circle_filled(c, 26.0, ACCENT);
    ui.painter().add(Shape::convex_polygon(vec![c + vec2(-7.0, -11.0), c + vec2(13.0, 0.0), c + vec2(-7.0, 11.0)], Color32::WHITE, Stroke::NONE));
    ui.painter().text(pos2(r.left() + 10.0, pic.bottom() + 14.0), Align2::LEFT_CENTER, "Continue designing", FontId::proportional(13.0), ACCENT_DARK());
    ui.painter().text(pos2(r.left() + 10.0, pic.bottom() + 32.0), Align2::LEFT_CENTER, format!("{}  ·  {current} layer(s)", ellipsize(pname, 13)), FontId::proportional(11.0), MUTED());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A dashed "new project" tile that closes the gallery grid.
fn new_tile(ui: &mut Ui) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(170.0, 196.0), Sense::click());
    let hov = resp.hovered();
    ui.painter().rect_filled(r, 12.0, if hov { SUBTLE() } else { Color32::TRANSPARENT });
    let col = if hov { ACCENT } else { MUTED() };
    ui.painter().rect_stroke(r, 12.0, Stroke::new(1.4, if hov { ACCENT } else { BORDER() }), StrokeKind::Inside);
    let c = r.center() - vec2(0.0, 12.0);
    ui.painter().circle_stroke(c, 20.0, Stroke::new(1.8, col));
    let s = Stroke::new(1.8, col);
    ui.painter().line_segment([c - vec2(8.0, 0.0), c + vec2(8.0, 0.0)], s);
    ui.painter().line_segment([c - vec2(0.0, 8.0), c + vec2(0.0, 8.0)], s);
    ui.painter().text(pos2(r.center().x, c.y + 42.0), Align2::CENTER_CENTER, "New project", FontId::proportional(13.0), if hov { ACCENT_DARK() } else { MUTED() });
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Empty state for the gallery iteration when there is nothing to show yet.
fn gallery_empty(ui: &mut Ui, act: &mut Option<HomeAct>) {
    ui.add_space(30.0);
    ui.vertical_centered(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(66.0, 66.0), Sense::hover());
        ui.painter().rect_stroke(r, 14.0, Stroke::new(1.4, BORDER()), StrokeKind::Inside);
        let c = r.center();
        let s = Stroke::new(2.2, MUTED());
        ui.painter().line_segment([c - vec2(13.0, 0.0), c + vec2(13.0, 0.0)], s);
        ui.painter().line_segment([c - vec2(0.0, 13.0), c + vec2(0.0, 13.0)], s);
        ui.add_space(14.0);
        ui.label(RichText::new("No projects yet").size(16.0).strong().color(INK()));
        ui.label(RichText::new("Start a blank canvas or browse project types to begin.").color(MUTED()));
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            if primary_button(ui, "Blank canvas").clicked() {
                *act = Some(HomeAct::Blank);
            }
            if secondary_button(ui, "Project types").clicked() {
                *act = Some(HomeAct::Picker(None));
            }
        });
    });
}

/// A one-line description of a project type for the Outcomes grid.
fn outcome_blurb(t: ProjectType) -> &'static str {
    match t {
        ProjectType::VinylDecal => "Decals and labels for bottles, laptops and walls.",
        ProjectType::IronOn => "Heat-transfer designs for shirts and totes.",
        ProjectType::Card => "Folded cards with the score lines set up for you.",
        ProjectType::CardstockCutout => "Tags, letters and shapes cut from cardstock.",
        ProjectType::Stickers => "Print-then-cut sticker sheets.",
        ProjectType::Engrave => "Engrave metal, acrylic and leather blanks.",
        ProjectType::IronOnAccessories => "Iron-on for hats, bags and curved items.",
        ProjectType::Dtf => "Full-colour DTF transfers from your own art.",
        ProjectType::Blank => "Start from an empty mat.",
    }
}

/// An outcome tile in the Outcomes iteration: icon, project-type name and a short line, opening the
/// picker already on that type.
fn outcome_card(ui: &mut Ui, t: ProjectType, w: f32, h: f32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let hov = resp.hovered();
    if hov {
        ui.painter().add(shadow(12, 22).as_shape(r, CornerRadius::same(13)));
    }
    ui.painter().rect_filled(r, 13.0, SURFACE());
    ui.painter().rect_stroke(r, 13.0, Stroke::new(if hov { 1.6 } else { 1.0 }, if hov { ACCENT } else { BORDER() }), StrokeKind::Inside);
    let disc = Rect::from_min_size(r.min + vec2(16.0, 16.0), vec2(40.0, 40.0));
    ui.painter().rect_filled(disc, 11.0, ACCENT_SOFT());
    draw_template_icon(ui.painter(), disc.shrink(9.0), type_icon(t), ACCENT_DARK());
    ui.painter().text(pos2(r.left() + 16.0, r.top() + 72.0), Align2::LEFT_TOP, t.label(), FontId::proportional(14.5), INK());
    let g = ui.painter().layout(outcome_blurb(t).to_string(), FontId::proportional(11.5), MUTED(), w - 32.0);
    ui.painter().galley(pos2(r.left() + 16.0, r.top() + 94.0), g, MUTED());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A quick-start row in the Console iteration: icon disc, title, one-line hint and a chevron.
fn quick_row(ui: &mut Ui, title: &str, sub: &str, icon: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 10.0, SUBTLE());
    }
    let disc = Rect::from_center_size(r.left_center() + vec2(24.0, 0.0), vec2(36.0, 36.0));
    ui.painter().rect_filled(disc, 10.0, ACCENT_SOFT());
    draw_icon(ui.painter(), disc.center(), icon, ACCENT_DARK());
    ui.painter().text(pos2(disc.right() + 12.0, r.center().y - 9.0), Align2::LEFT_CENTER, title, FontId::proportional(13.5), INK());
    ui.painter().text(pos2(disc.right() + 12.0, r.center().y + 9.0), Align2::LEFT_CENTER, sub, FontId::proportional(11.0), MUTED());
    ui.painter().text(pos2(r.right() - 14.0, r.center().y), Align2::RIGHT_CENTER, "›", FontId::proportional(20.0), MUTED());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The machine-status pill in the Console header (click to open the machine panel).
fn machine_pill(ui: &mut Ui, connected: &Option<String>, connecting: bool) -> egui::Response {
    let (dot, txt) = match (connected, connecting) {
        (Some(n), _) => (Color32::from_rgb(0x34, 0xd3, 0x99), n.clone()),
        (None, true) => (Color32::from_rgb(0xf0, 0xb4, 0x29), "Connecting…".to_string()),
        (None, false) => (Color32::from_rgb(0xf0, 0x6b, 0x6b), "Not connected".to_string()),
    };
    let font = FontId::proportional(12.5);
    let g = ui.painter().layout_no_wrap(txt.clone(), font.clone(), INK());
    let w = g.size().x + 40.0;
    let (r, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    let hov = resp.hovered();
    ui.painter().rect_filled(r, 15.0, if hov { SUBTLE() } else { SURFACE() });
    ui.painter().rect_stroke(r, 15.0, Stroke::new(1.0, BORDER()), StrokeKind::Inside);
    ui.painter().circle_filled(pos2(r.left() + 16.0, r.center().y), 4.5, dot);
    ui.painter().text(pos2(r.left() + 26.0, r.center().y), Align2::LEFT_CENTER, txt, font, INK());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The machine card in the Console left column: connection state plus a connect / open action.
fn machine_card(ui: &mut Ui, connected: &Option<String>, connecting: bool) -> Option<HomeAct> {
    let mut act = None;
    card(ui, |ui| {
        ui.label(RichText::new("Machine").size(14.0).strong().color(INK()));
        ui.add_space(8.0);
        let (dot, title) = match (connected, connecting) {
            (Some(n), _) => (Color32::from_rgb(0x34, 0xd3, 0x99), n.clone()),
            (None, true) => (Color32::from_rgb(0xf0, 0xb4, 0x29), "Connecting…".to_string()),
            (None, false) => (Color32::from_rgb(0xf0, 0x6b, 0x6b), "Not connected".to_string()),
        };
        ui.horizontal(|ui| {
            let (d, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
            ui.painter().circle_filled(d.center(), 5.0, dot);
            ui.label(RichText::new(title).size(13.0).color(INK()));
        });
        ui.add_space(4.0);
        ui.label(RichText::new("Connect over USB to cut, draw and engrave.").size(11.5).color(MUTED()));
        ui.add_space(10.0);
        if connected.is_some() {
            if secondary_button(ui, "Open machine panel").clicked() {
                act = Some(HomeAct::OpenMachine);
            }
        } else if primary_button(ui, "Connect machine").clicked() {
            act = Some(HomeAct::Connect);
        }
    });
    act
}
