#![windows_subsystem = "windows"]
mod store;
use eframe::egui::{
    self, Align2, Color32, FontFamily, FontId, Pos2, RichText, Sense, Stroke, StrokeKind, Vec2,
};
use store::*;

const GOLD: Color32 = Color32::from_rgb(0xE8, 0xB9, 0x4A);
const GOLD_DIM: Color32 = Color32::from_rgb(0x8A, 0x6E, 0x32);
const INK: Color32 = Color32::from_rgb(0x0B, 0x13, 0x24);
const CARD: Color32 = Color32::from_rgb(0x10, 0x1C, 0x36);
const FIELD: Color32 = Color32::from_rgb(0x0A, 0x12, 0x22);
const LINE: Color32 = Color32::from_rgb(0x26, 0x38, 0x5E);
const MUTED: Color32 = Color32::from_rgb(0x8F, 0x9B, 0xB5);
const GREEN: Color32 = Color32::from_rgb(0x5C, 0xD6, 0x9B);
const RED: Color32 = Color32::from_rgb(0xE0, 0x6C, 0x6C);

fn setup_fonts(ctx: &egui::Context) -> FontFamily {
    let mut fonts = egui::FontDefinitions::default();
    let win = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let fdir = std::path::Path::new(&win).join("Fonts");
    if let Ok(b) = std::fs::read(fdir.join("segoeui.ttf")) {
        fonts.font_data.insert(
            "ui".into(),
            std::sync::Arc::new(egui::FontData::from_owned(b)),
        );
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, "ui".into());
    }
    let mut serif = FontFamily::Proportional;
    if let Ok(b) = std::fs::read(fdir.join("georgiab.ttf")) {
        fonts.font_data.insert(
            "serif".into(),
            std::sync::Arc::new(egui::FontData::from_owned(b)),
        );
        let fam = FontFamily::Name("serif".into());
        fonts.families.insert(fam.clone(), vec!["serif".into()]);
        serif = fam;
    }
    ctx.set_fonts(fonts);
    serif
}

// ---------- widgets dessinés à la main ----------

fn pill_button(ui: &mut egui::Ui, text: &str, primary: bool, enabled: bool, size: Vec2) -> bool {
    let (rect, resp) = ui.allocate_exact_size(
        size + Vec2::splat(4.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let hot = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hot"), enabled && resp.hovered(), 0.14);
    let down = ui.ctx().animate_bool_with_time(
        resp.id.with("down"),
        enabled && resp.is_pointer_button_down_on(),
        0.07,
    );
    let rect = rect.shrink(2.0).expand(hot * 1.5 - down * 1.5);
    let r = (size.y / 2.0) as u8;
    let p = ui.painter();
    if primary {
        if hot > 0.0 {
            p.rect_filled(
                rect.expand(3.0 * hot),
                r + 3,
                GOLD.gamma_multiply(0.18 * hot),
            );
        }
        let base = GOLD.lerp_to_gamma(Color32::from_rgb(0xF4, 0xCE, 0x78), hot);
        p.rect_filled(
            rect,
            r,
            if enabled {
                base
            } else {
                base.gamma_multiply(0.35)
            },
        );
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            text,
            FontId::proportional(16.0),
            INK,
        );
    } else {
        p.rect_filled(
            rect,
            r,
            CARD.lerp_to_gamma(Color32::from_rgb(0x1E, 0x32, 0x5C), hot),
        );
        p.rect_stroke(
            rect,
            r,
            Stroke::new(1_f32, LINE.lerp_to_gamma(GOLD, hot * 0.8)),
            StrokeKind::Inside,
        );
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            text,
            FontId::proportional(13.0),
            if enabled { Color32::WHITE } else { MUTED },
        );
    }
    if hot > 0.0 {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    enabled && resp.clicked()
}

fn toggle(ui: &mut egui::Ui, on: &mut bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(40.0, 22.0), Sense::click());
    let mut changed = false;
    if resp.clicked() {
        *on = !*on;
        changed = true;
    }
    let t = ui.ctx().animate_bool_responsive(resp.id, *on);
    let bg = Color32::from_rgb(0x2A, 0x3A, 0x5E).lerp_to_gamma(GOLD, t);
    ui.painter().rect_filled(rect, 11, bg);
    let x = egui::lerp((rect.left() + 11.0)..=(rect.right() - 11.0), t);
    ui.painter().circle_filled(
        Pos2::new(x, rect.center().y),
        8.0,
        if *on {
            Color32::WHITE
        } else {
            Color32::from_rgb(0xB8, 0xC2, 0xD8)
        },
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    changed
}

fn small_icon_button(ui: &mut egui::Ui, text: &str, enabled: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(28.0, 26.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let hot = enabled && resp.hovered();
    ui.painter().rect_filled(
        rect,
        8,
        if hot {
            Color32::from_rgb(0x24, 0x38, 0x66)
        } else {
            FIELD
        },
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(12.0),
        if enabled {
            Color32::WHITE
        } else {
            Color32::from_rgb(0x40, 0x4C, 0x66)
        },
    );
    if hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    enabled && resp.clicked()
}

fn chip(ui: &mut egui::Ui, text: &str) {
    let font = FontId::proportional(12.);
    let color = match text {
        "Weapons" | "Outfits" | "Seals" => GOLD,
        "Review" => RED,
        "Models" | "Textures" => GREEN,
        _ => Color32::from_rgb(179, 198, 231),
    };
    let label = ui.painter().layout_no_wrap(text.into(), font, color);
    let (rect, _) = ui.allocate_exact_size(label.size() + Vec2::new(17., 8.), Sense::hover());
    ui.painter().rect_filled(rect, 7, FIELD);
    ui.painter()
        .rect_stroke(rect, 7, Stroke::new(1_f32, LINE), StrokeKind::Inside);
    ui.painter()
        .galley(rect.center() - label.size() * 0.5, label, color);
}
mod scan;
mod update;
use scan::*;
use std::{
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};
type Job = mpsc::Receiver<(Vec<String>, Vec<String>)>;
#[derive(Default)]
enum Dialog {
    #[default]
    None,
    Settings,
    Archive(String),
    Details(String),
    Review,
    Delete,
    Update,
}
struct App {
    cfg: Config,
    mods: Catalog,
    overlap: Conflicts,
    serif: FontFamily,
    selected: String,
    query: String,
    filter: String,
    category: String,
    status: String,
    err: bool,
    name: String,
    dialog: Dialog,
    save296: bool,
    exes: Vec<String>,
    job: Option<Job>,
    last: Option<Instant>,
    undo: Option<Profile>,
    t0: Instant,
    toast: Option<(String, bool, Instant)>,
    help: bool,
    sel_at: Instant,
    scroll_to: Option<usize>,
    last_launch: Option<String>,
    close_now: bool,
    hero_icon: egui::TextureHandle,
    /// Réponse de la vérification GitHub au lancement.
    update_check: Option<mpsc::Receiver<Result<Option<update::Release>, String>>>,
    update: Option<update::Release>,
    /// Téléchargement en cours ; renvoie l'exe à relancer.
    update_job: Option<mpsc::Receiver<Result<PathBuf, String>>>,
    update_err: String,
    update_shown: bool,
}
fn open(dir: PathBuf) {
    if dir.is_dir() {
        let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
    }
}
fn running() -> Result<bool, String> {
    use std::os::windows::process::CommandExt;
    let cmd = PathBuf::from(std::env::var_os("SystemRoot").ok_or("Missing Windows directory")?)
        .join("System32/tasklist.exe");
    let res = std::process::Command::new(cmd)
        .args(["/NH", "/FO", "CSV"])
        .creation_flags(0x08000000)
        .output()
        .map_err(|e| e.to_string())?;
    if !res.status.success() {
        return Err("Unable to check running games.".into());
    }
    Ok(String::from_utf8_lossy(&res.stdout).lines().any(|s| {
        s.trim_start_matches('"')
            .to_ascii_lowercase()
            .starts_with("ageofcalamityrecomp")
    }))
}
fn clock() -> String {
    #[repr(C)]
    struct St { y: u16, mo: u16, dw: u16, d: u16, h: u16, mi: u16, s: u16, ms: u16 }
    #[link(name = "kernel32")]
    extern "system" { fn GetLocalTime(t: *mut St); }
    let mut t = St { y: 0, mo: 0, dw: 0, d: 0, h: 0, mi: 0, s: 0, ms: 0 };
    unsafe { GetLocalTime(&mut t) };
    format!("{:02}:{:02}", t.h, t.mi)
}
/// "1.0.0" -> "1.0" (zéro final retiré).
fn short_version() -> &'static str {
    let v = update::VERSION;
    v.strip_suffix(".0").unwrap_or(v)
}
fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    1. - (1. - x).powi(3)
}
fn card<R>(ui: &mut egui::Ui, heading: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1_f32, LINE))
        .corner_radius(14.)
        .inner_margin(16.)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            title(ui, heading);
            ui.add_space(2.);
            add(ui)
        })
        .inner
}
/// Résumé en mots simples de ce que fait un mod.
fn summary(m: &Info) -> String {
    let mut v: Vec<&str> = vec![];
    if !m.weapons.is_empty() {
        v.push("Adds a new weapon");
    }
    let tag = |t: &str| m.tags.contains(t);
    if tag("Outfits") { v.push("Outfits") }
    if tag("Models") { v.push("3D models") }
    if tag("Textures") { v.push("Textures") }
    if tag("Cheats") { v.push("Cheats") }
    if tag("ExeFS") { v.push("Game code patch") }
    if tag("Audio") { v.push("Sounds") }
    if tag("Video") { v.push("Videos") }
    if v.is_empty() {
        v.push("Game data");
    }
    v.truncate(3);
    v.join("  ·  ")
}
fn paint_hero(ui: &mut egui::Ui, serif: &FontFamily, icon: &egui::TextureHandle, active: usize, count: usize, t: f32) {
    let rect = ui.max_rect();
    let p = ui.painter();
    let (top, bot) = (Color32::from_rgb(0x1A, 0x34, 0x60), Color32::from_rgb(0x0A, 0x12, 0x22));
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bot);
    mesh.colored_vertex(rect.left_bottom(), bot);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(mesh));
    p.line_segment([rect.left_top(), rect.left_bottom()], Stroke::new(1_f32, GOLD_DIM.gamma_multiply(0.7)));
    let c = rect.center() - Vec2::new(0., 84.);
    for (i, r) in [150.0f32, 118., 86., 56.].iter().enumerate() {
        let wave = (t * 0.7 - i as f32 * 0.55).sin() * 0.5 + 0.5;
        let r = *r + wave * 4.;
        let pts = vec![c + Vec2::new(0., -r), c + Vec2::new(r, 0.), c + Vec2::new(0., r), c + Vec2::new(-r, 0.)];
        let a = (20. + i as f32 * 9. + wave * 20.) as u8;
        p.add(egui::Shape::closed_line(pts, egui::epaint::PathStroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0xE8, 0xB9, 0x4A, a))));
    }
    p.circle_filled(c, 66., Color32::from_rgba_unmultiplied(0xE8, 0xB9, 0x4A, 16));
    let breathe = 1. + (t * 1.1).sin() * 0.015;
    p.image(icon.id(), egui::Rect::from_center_size(c, Vec2::splat(112. * breathe)), egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)), Color32::WHITE);
    let c = c + Vec2::new(0., 150.);
    p.text(c + Vec2::new(0., -20.), Align2::CENTER_CENTER, "AOC", FontId::new(56., serif.clone()), GOLD);
    p.text(c + Vec2::new(0., 26.), Align2::CENTER_CENTER, "M O D   L O A D E R", FontId::proportional(13.), Color32::WHITE);
    let line = match count {
        0 => "Add your first mod".to_string(),
        _ => format!("{active} of {count} mods on"),
    };
    p.text(c + Vec2::new(0., 54.), Align2::CENTER_CENTER, line, FontId::proportional(13.), MUTED);
    let badge = egui::Rect::from_center_size(Pos2::new(rect.center().x, rect.bottom() - 46.), Vec2::new(120., 28.));
    p.rect_stroke(badge, 14, Stroke::new(1_f32, GOLD), StrokeKind::Inside);
    p.text(badge.center(), Align2::CENTER_CENTER, format!("VERSION  {}", short_version()), FontId::proportional(12.), GOLD);
}
/// Titre d'une fenêtre avec une croix ; renvoie vrai si la croix est cliquée.
fn heading(ui: &mut egui::Ui, serif: &FontFamily, text: &str) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(text).font(FontId::new(22., serif.clone())).color(Color32::WHITE));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            close = small_icon_button(ui, "✕", true);
        });
    });
    ui.add_space(6.);
    close
}
fn section(ui: &mut egui::Ui, title_text: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(FIELD)
        .stroke(Stroke::new(1_f32, LINE))
        .corner_radius(12.)
        .inner_margin(10.)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            title(ui, title_text);
            ui.add_space(1.);
            add(ui)
        });
}
fn option(ui: &mut egui::Ui, value: &mut bool, name: &str, hint: &str) {
    ui.horizontal(|ui| {
        toggle(ui, value);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.;
            ui.label(RichText::new(name).color(Color32::WHITE).size(14.));
            ui.label(RichText::new(hint).color(MUTED).size(12.));
        });
    });
}
fn msg(ui: &mut egui::Ui, text: impl Into<String>, color: Color32) {
    ui.label(RichText::new(text).size(13.).color(color));
}
fn title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).strong().color(GOLD).size(12.));
}
impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, String> {
        let ctx = &cc.egui_ctx;
        let serif = setup_fonts(ctx);
        let mut v = egui::Visuals::dark();
        v.panel_fill = INK;
        v.window_fill = CARD;
        v.extreme_bg_color = FIELD;
        v.widgets.inactive.weak_bg_fill = LINE;
        v.selection.bg_fill = Color32::from_rgb(44, 68, 106);
        v.selection.stroke = Stroke::new(1_f32, GOLD);
        ctx.set_visuals(v);
        ctx.style_mut(|s| {
            s.spacing.item_spacing = Vec2::new(8., 7.);
            s.spacing.button_padding = Vec2::new(10., 6.);
        });
        let mut a = Self {
            cfg: Config::load()?,
            mods: Default::default(),
            overlap: Default::default(),
            serif,
            selected: String::new(),
            query: String::new(),
            filter: "All".into(),
            category: "All types".into(),
            status: String::new(),
            err: false,
            name: String::new(),
            dialog: Dialog::None,
            save296: false,
            exes: vec![],
            job: None,
            last: None,
            undo: None,
            t0: Instant::now(),
            toast: None,
            help: false,
            sel_at: Instant::now(),
            scroll_to: None,
            last_launch: None,
            close_now: false,
            hero_icon: ctx.load_texture(
                "hero-icon",
                egui::ColorImage::from_rgba_unmultiplied([128, 128], include_bytes!("../icon/hero.rgba")),
                egui::TextureOptions::LINEAR,
            ),
            update_check: None,
            update: None,
            update_job: None,
            update_err: String::new(),
            update_shown: false,
        };
        update::cleanup();
        if a.cfg.check_updates {
            let (tx, rx) = mpsc::channel();
            let c = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(update::check());
                c.request_repaint();
            });
            a.update_check = Some(rx);
        }
        a.reload()?;
        Ok(a)
    }
    fn p(&self) -> &Profile {
        &self.cfg.profiles[self.cfg.current]
    }
    fn say(&mut self, s: impl Into<String>, err: bool) {
        self.status = s.into();
        self.err = err;
        if !self.status.is_empty() {
            self.toast = Some((self.status.clone(), err, Instant::now()))
        }
    }
    fn select(&mut self, n: &str) {
        if self.selected != n {
            self.selected = n.to_owned();
            self.sel_at = Instant::now()
        }
    }
    fn toggle_mod(&mut self, n: &str) {
        let Some(m) = self.mods.get(n) else { return };
        let on = !self.p().disabled.iter().any(|d| d == n);
        let blocked = m.blocked();
        self.select(n);
        if !on && blocked {
            self.say("Check the mod details before enabling.", true)
        } else {
            let n = n.to_owned();
            self.edit(|p| {
                if on {
                    p.disabled.push(n.clone())
                } else {
                    p.disabled.retain(|d| d != &n)
                }
            });
            self.say(if on { "Mod disabled." } else { "Mod enabled." }, false)
        }
    }
    fn move_mod(&mut self, n: &str, to: usize) {
        let n = n.to_owned();
        self.select(&n);
        self.edit(|p| {
            if let Some(i) = p.order.iter().position(|v| v == &n) {
                let v = p.order.remove(i);
                let to = to.min(p.order.len());
                p.order.insert(to, v)
            }
        });
        if let Some(i) = self.p().order.iter().position(|v| v == &n) {
            self.scroll_to = Some(i)
        }
    }
    fn save(&mut self) {
        self.overlap = conflicts(self.p(), &self.mods);
        if let Err(e) = self.cfg.save() {
            self.say(format!("Could not save profile: {e}"), true)
        }
    }
    fn reload(&mut self) -> Result<(), String> {
        let list = list_library()?;
        self.cfg.sync(&list);
        self.mods = catalog(&list, &self.cfg.game_dir);
        self.save296 = save_296(&self.cfg.game_dir);
        self.exes = self.cfg.exes();
        self.overlap = conflicts(self.p(), &self.mods);
        if !self.mods.contains_key(&self.selected) {
            self.select_active()
        }
        if !self
            .mods
            .values()
            .any(|m| m.tags.contains(self.category.as_str()))
        {
            self.category = "All types".into()
        }
        self.undo = None;
        Ok(())
    }
    fn select_active(&mut self) {
        let p = self.p();
        self.selected = p
            .order
            .iter()
            .find(|n| !p.disabled.contains(n))
            .or(p.order.first())
            .cloned()
            .unwrap_or_default();
    }
    fn refresh(&mut self) {
        match self.reload() {
            Ok(()) => self.save(),
            Err(e) => self.say(e, true),
        }
    }
    fn edit(&mut self, change: impl FnOnce(&mut Profile)) {
        self.undo = Some(self.p().clone());
        change(self.cfg.profile());
        self.say("", false);
        self.save()
    }
    fn import_many(&mut self, items: Vec<PathBuf>, ctx: &egui::Context) {
        if items.is_empty() || self.job.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.job = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let (mut ok, mut errs) = (vec![], vec![]);
            for f in items {
                match import(&f) {
                    Ok(n) => ok.push(n),
                    Err(e) => errs.push(e),
                }
            }
            let _ = tx.send((ok, errs));
            ctx.request_repaint();
        });
    }
    fn inspect_job(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.job else { return };
        match rx.try_recv() {
            Ok((ok, errors)) => {
                self.job = None;
                self.refresh();
                if let Some(n) = ok.last() {
                    self.selected = n.clone();
                    self.query.clear();
                    self.filter = "All".into();
                    self.category = "All types".into()
                }
                self.say(
                    format!(
                        "{} imported, off by default. {}",
                        ok.len(),
                        errors.join(" · ")
                    ),
                    !errors.is_empty(),
                );
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.job = None;
                self.refresh();
                self.say("Import interrupted.", true)
            }
            _ => ctx.request_repaint_after(Duration::from_millis(250)),
        }
    }
    fn play(&mut self, approved: bool) {
        if self.job.is_some()
            || self
                .last
                .is_some_and(|t| t.elapsed() < Duration::from_secs(12))
        {
            return;
        }
        let previous = self.overlap.clone();
        if let Err(e) = self.reload() {
            self.say(e, true);
            return;
        }
        if let Some(s) = guard(self.p(), &self.mods, self.save296) {
            self.say(s, true);
            return;
        }
        if !self.overlap.is_empty() && (!approved || previous != self.overlap) {
            self.dialog = Dialog::Review;
            return;
        }
        match running() {
            Ok(false) => (),
            Ok(true) => {
                self.say(
                    "Recomp is already running. A second instance was not started.",
                    true,
                );
                return;
            }
            Err(e) => {
                self.say(e, true);
                return;
            }
        }
        if !self.exes.contains(&self.cfg.exe) {
            self.dialog = Dialog::Settings;
            return;
        }
        if let Err(e) = self.cfg.save() {
            self.say(e, true);
            return;
        }
        if self.cfg.backup_saves {
            if let Err(e) = backup_saves(&self.cfg.game_dir, self.cfg.keep_backups) {
                self.say(format!("Backup failed: {e}"), true);
                return;
            }
        }
        match launch(&self.cfg) {
            Ok(()) => {
                self.last = Some(Instant::now());
                self.last_launch = Some(clock());
                self.say("Game started. Press F2 in standard Recomp for active mods.", false);
                if self.cfg.close_on_launch {
                    self.close_now = true
                }
            }
            Err(e) => self.say(e, true),
        }
    }
    fn settings(&mut self, ui: &mut egui::Ui) {
        ui.set_width(500.);
        if heading(ui, &self.serif, "Settings") {
            self.close_dialog();
        }
        let max_h = ui.ctx().screen_rect().height() - 140.;
        egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
            section(ui, "GAME", |ui| {
                ui.horizontal(|ui| {
                    let w = ui.available_width() - 98.;
                    ui.add_sized([w, 30.], egui::TextEdit::singleline(&mut self.cfg.game_dir).margin(egui::Margin::symmetric(10, 6)));
                    if pill_button(ui, "BROWSE", false, true, Vec2::new(86., 30.)) {
                        if let Some(d) = rfd::FileDialog::new().pick_folder() {
                            self.cfg.game_dir = d.display().to_string();
                            self.exes = self.cfg.exes()
                        }
                    }
                });
                let exes = self.cfg.exes();
                ui.horizontal(|ui| {
                    ui.spacing_mut().interact_size.y = 28.;
                    msg(ui, "Game version", MUTED);
                    egui::ComboBox::from_id_salt("exe")
                        .width(ui.available_width() - 8.)
                        .selected_text(&self.cfg.exe)
                        .show_ui(ui, |ui| {
                            for n in &exes {
                                ui.selectable_value(&mut self.cfg.exe, n.clone(), n);
                            }
                        });
                });
                if !exes.contains(&self.cfg.exe) {
                    msg(ui, "Choose a valid Recomp executable.", RED)
                }
            });
            section(ui, "WHEN YOU PRESS PLAY", |ui| {
                option(ui, &mut self.cfg.backup_saves, "Back up my save first", "Only when it changed since the last copy.");
                ui.horizontal(|ui| {
                    ui.spacing_mut().interact_size.y = 24.;
                    ui.add_space(50.);
                    msg(ui, "Keep the last", MUTED);
                    ui.add(egui::DragValue::new(&mut self.cfg.keep_backups).range(1..=50));
                    msg(ui, "copies, plus one per day for a week", MUTED);
                });
                option(ui, &mut self.cfg.close_on_launch, "Close the launcher", "Once the game has started.");
                option(ui, &mut self.cfg.compact, "Compact mod list", "Shorter rows, more mods on screen.");
            });
            section(ui, "UPDATES", |ui| {
                option(ui, &mut self.cfg.check_updates, "Check for updates at start", &format!("Looks for a newer release on github.com/{}.", update::REPO));
                ui.horizontal(|ui| {
                    ui.add_space(50.);
                    msg(ui, format!("Version {}", update::VERSION), MUTED);
                    if !self.cfg.skip_update.is_empty() {
                        msg(ui, format!("·  skipped {}", self.cfg.skip_update), MUTED);
                        if ui.link("Undo").clicked() {
                            self.cfg.skip_update.clear()
                        }
                    }
                });
            });
            section(ui, "SAVES AND FILES", |ui| {
                ui.horizontal(|ui| {
                    if pill_button(ui, "BACK UP NOW", false, true, Vec2::new(122., 30.)) {
                        match backup_saves(&self.cfg.game_dir, self.cfg.keep_backups) {
                            Ok(Backup::Created(_)) => self.say("Backup created.", false),
                            Ok(Backup::Unchanged) => self.say("Save unchanged: the last copy is still current.", false),
                            Ok(Backup::NoSave) => self.say("No save folder found.", true),
                            Err(e) => self.say(e, true),
                        }
                    }
                    if pill_button(ui, "BACKUPS", false, true, Vec2::new(94., 30.)) {
                        open_folder(data_dir().join("backups"))
                    }
                    if pill_button(ui, "REMOVED MODS", false, true, Vec2::new(122., 30.)) {
                        open_folder(data_dir().join("archive"))
                    }
                    if pill_button(ui, "LOGS", false, true, Vec2::new(64., 30.)) {
                        open(Path::new(&self.cfg.game_dir).join("logs"))
                    }
                });
            });
            section(ui, "PROFILES", |ui| {
                msg(ui, format!("Current profile: {}", self.p().name), Color32::WHITE);
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [175., 30.],
                        egui::TextEdit::singleline(&mut self.name).hint_text("New name").margin(egui::Margin::symmetric(10, 6)),
                    );
                    let n = self.name.trim().to_owned();
                    let valid = !n.is_empty() && !self.cfg.profiles.iter().any(|p| p.name.eq_ignore_ascii_case(&n));
                    if pill_button(ui, "COPY", false, valid, Vec2::new(72., 30.)) {
                        let mut p = self.p().clone();
                        p.name = n.clone();
                        self.cfg.profiles.push(p);
                        self.cfg.current = self.cfg.profiles.len() - 1;
                        self.undo = None;
                        self.name.clear();
                        self.save()
                    }
                    if pill_button(ui, "RENAME", false, valid, Vec2::new(84., 30.)) {
                        self.cfg.profile().name = n;
                        self.undo = None;
                        self.name.clear();
                        self.save()
                    }
                    if pill_button(ui, "DELETE", false, self.cfg.profiles.len() > 1, Vec2::new(80., 30.)) {
                        self.dialog = Dialog::Delete
                    }
                });
            });
        });
        ui.add_space(8.);
        ui.horizontal(|ui| {
            if ui.link("Keyboard shortcuts").clicked() {
                self.help = true
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if pill_button(ui, "DONE", true, true, Vec2::new(130., 38.)) {
                    self.close_dialog();
                }
            });
        });
    }
    fn poll_update(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.update_check {
            if let Ok(res) = rx.try_recv() {
                self.update_check = None;
                if let Ok(Some(r)) = res {
                    if r.tag != self.cfg.skip_update {
                        self.update = Some(r);
                    }
                }
            }
        }
        if self.update.is_some() && self.update_job.is_none() && matches!(self.dialog, Dialog::None) && self.job.is_none()
            && self.update_err.is_empty() && !self.update_shown
        {
            self.update_shown = true;
            self.dialog = Dialog::Update;
        }
        if let Some(rx) = &self.update_job {
            match rx.try_recv() {
                Ok(Ok(exe)) => {
                    self.update_job = None;
                    match std::process::Command::new(&exe).arg("--updated").spawn() {
                        Ok(_) => self.close_now = true,
                        Err(e) => self.update_err = format!("Updated. Start the launcher again ({e})."),
                    }
                }
                Ok(Err(e)) => {
                    self.update_job = None;
                    self.update_err = e;
                }
                Err(mpsc::TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(100)),
                Err(_) => self.update_job = None,
            }
        }
    }
    fn update_dialog(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(r) = self.update.clone() else {
            self.dialog = Dialog::None;
            return;
        };
        ui.set_width(440.);
        let busy = self.update_job.is_some();
        if heading(ui, &self.serif, "Update available") && !busy {
            self.dialog = Dialog::None;
        }
        msg(ui, format!("AoC Mod Loader {} is ready to download. You have {}.", r.tag, update::VERSION), Color32::WHITE);
        if !r.notes.trim().is_empty() {
            ui.add_space(4.);
            section(ui, "WHAT'S NEW", |ui| {
                egui::ScrollArea::vertical().max_height(170.).show(ui, |ui| msg(ui, r.notes.trim(), MUTED));
            });
        }
        ui.add_space(4.);
        if busy {
            msg(ui, "Downloading and checking the file…", GOLD);
            ctx.request_repaint_after(Duration::from_millis(100));
        } else if !self.update_err.is_empty() {
            msg(ui, &self.update_err, RED);
        } else {
            msg(ui, "The launcher restarts by itself. Your mods and profiles stay as they are.", MUTED);
        }
        ui.add_space(6.);
        ui.horizontal(|ui| {
            if pill_button(ui, if self.update_err.is_empty() { "UPDATE" } else { "TRY AGAIN" }, true, !busy, Vec2::new(130., 38.)) {
                self.update_err.clear();
                let (tx, rx) = mpsc::channel();
                let c = ctx.clone();
                let rel = r.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(update::install(&rel));
                    c.request_repaint();
                });
                self.update_job = Some(rx);
            }
            if pill_button(ui, "NOT NOW", false, !busy, Vec2::new(96., 38.)) {
                self.dialog = Dialog::None;
            }
            if pill_button(ui, "SKIP THIS VERSION", false, !busy, Vec2::new(150., 38.)) {
                self.cfg.skip_update = r.tag.clone();
                self.update = None;
                self.dialog = Dialog::None;
                self.save();
            }
        });
    }
    /// Fermeture d'une fenêtre ; les réglages sont enregistrés.
    fn close_dialog(&mut self) {
        if self.update_job.is_some() {
            return;
        }
        if matches!(self.dialog, Dialog::Settings) {
            self.dialog = Dialog::None;
            self.refresh()
        } else {
            self.dialog = Dialog::None
        }
    }
    fn details(&mut self, ui: &mut egui::Ui, name: String) {
        ui.set_width(470.);
        if heading(ui, &self.serif, &name) {
            self.dialog = Dialog::None;
            return;
        }
        let Some(m) = self.mods.get(&name) else {
            msg(ui, "This mod is no longer in the library.", MUTED);
            if ui.button("Close").clicked() {
                self.dialog = Dialog::None
            }
            return;
        };
        let on = !self.p().disabled.contains(&name);
        let blocked = m.blocked();
        msg(ui, summary(m), GOLD);
        msg(ui, format!("{} files  ·  {:.1} MB  ·  {}", m.count, m.size as f64 / 1048576., if on { "On" } else { "Off" }), MUTED);
        if blocked {
            for note in &m.notes {
                msg(ui, note, RED)
            }
        }
        let mut shared: std::collections::BTreeSet<&String> = Default::default();
        for other in &self.p().order {
            if other == &name || self.p().disabled.contains(other) {
                continue;
            }
            if self.mods.get(other).is_some_and(|o| m.paths.iter().any(|f| o.paths.binary_search(f).is_ok())) {
                shared.insert(other);
            }
        }
        if shared.is_empty() {
            msg(ui, "No conflict with the mods that are on.", GREEN)
        } else {
            msg(ui, "Changes the same files as the mods below. The one higher in the list wins:", GOLD);
            for n in &shared {
                msg(ui, format!("•  {n}"), Color32::WHITE)
            }
        }
        ui.collapsing("Technical details", |ui| {
            ui.horizontal_wrapped(|ui| {
                for tag in &m.tags {
                    chip(ui, tag)
                }
            });
            for note in &m.notes {
                msg(ui, note, MUTED)
            }
            egui::ScrollArea::vertical().max_height(150.).show(ui, |ui| {
                for f in &m.paths {
                    msg(ui, f, MUTED)
                }
            });
        });
        ui.add_space(8.);
        ui.horizontal(|ui| {
            if pill_button(ui, "TURN ON AND PUT FIRST", true, !blocked, Vec2::new(210., 36.)) {
                let n = name.clone();
                self.edit(|p| {
                    p.order.retain(|x| x != &n);
                    p.order.insert(0, n.clone());
                    p.disabled.retain(|x| x != &n)
                });
                self.say("Mod is on and first.", false);
                self.dialog = Dialog::None
            }
            if pill_button(ui, "FOLDER", false, true, Vec2::new(76., 36.)) {
                open(library_dir().join(&name))
            }
            if pill_button(ui, "REMOVE", false, true, Vec2::new(76., 36.)) {
                self.dialog = Dialog::Archive(name.clone())
            }
            if pill_button(ui, "CLOSE", false, true, Vec2::new(70., 36.)) {
                self.dialog = Dialog::None
            }
        });
    }
}
fn open_folder(path: PathBuf) {
    if std::fs::create_dir_all(&path).is_ok() {
        open(path)
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.close_now {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        let now_t = self.t0.elapsed().as_secs_f32();
        let appear = ease(now_t / 0.5);
        if appear < 1. {
            ctx.request_repaint()
        }
        // Échap : fermer une fenêtre ou l'aide
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            if self.help {
                self.help = false
            } else if !matches!(self.dialog, Dialog::None) {
                self.close_dialog()
            } else if !self.query.is_empty() {
                self.query.clear()
            }
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F1)) {
            self.help = !self.help
        }
        self.inspect_job(ctx);
        self.poll_update(ctx);
        if self.job.is_none() && matches!(self.dialog, Dialog::None) {
            self.import_many(
                ctx.input(|i| {
                    i.raw
                        .dropped_files
                        .iter()
                        .filter_map(|f| f.path.clone())
                        .collect()
                }),
                ctx,
            );
        }
        let locked = !matches!(self.dialog, Dialog::None);
        let count = self.mods.len();
        let active = self
            .p()
            .order
            .iter()
            .filter(|n| !self.p().disabled.contains(n))
            .count();
        let collisions = self.overlap.len();
        egui::SidePanel::right("hero")
            .exact_width(300.)
            .resizable(false)
            .frame(egui::Frame::new())
            .show(ctx, |ui| {
                paint_hero(ui, &self.serif, &self.hero_icon, active, count, now_t);
                ctx.request_repaint_after(Duration::from_millis(33));
            });
        egui::TopBottomPanel::bottom("actions")
            .frame(egui::Frame::new().fill(INK).inner_margin(egui::Margin { left: 30, right: 30, top: 10, bottom: 18 }))
            .show(ctx, |ui| {
                if locked {
                    ui.disable()
                }
                ui.set_opacity(appear);
                let reason = guard(self.p(), &self.mods, self.save296);
                let waiting = self.last.is_some_and(|t| t.elapsed() < Duration::from_secs(12));
                if waiting {
                    ctx.request_repaint_after(Duration::from_secs(1))
                }
                ui.horizontal(|ui| {
                    let ready = !waiting && self.job.is_none() && reason.is_none() && !locked;
                    if ready {
                        let r = egui::Rect::from_min_size(ui.cursor().min, Vec2::new(254., 52.));
                        let k = (now_t * 2.2).sin() * 0.5 + 0.5;
                        ui.painter().rect_filled(r.expand(2. + 4. * k), 30, GOLD.gamma_multiply(0.06 + 0.08 * k));
                    }
                    let label = if waiting { "STARTING…" } else if collisions > 0 { "REVIEW & PLAY" } else { "PLAY" };
                    if pill_button(ui, label, true, !waiting && self.job.is_none() && reason.is_none(), Vec2::new(250., 48.)) {
                        self.play(false)
                    }
                    ui.add_space(6.);
                    if pill_button(ui, "SETTINGS", false, true, Vec2::new(126., 48.)) {
                        self.dialog = Dialog::Settings
                    }
                    ui.add_space(6.);
                    if pill_button(ui, "BACKUPS", false, true, Vec2::new(126., 48.)) {
                        open_folder(data_dir().join("backups"))
                    }
                });
                ui.add_space(6.);
                if self.job.is_some() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        msg(ui, "Importing…", GOLD);
                    });
                } else if let Some(r) = &reason {
                    msg(ui, r, RED)
                } else {
                    let mut line = match active {
                        0 => "Ready. No mods are on, the game starts unmodified.".to_string(),
                        1 => "Ready to play with 1 mod.".to_string(),
                        n => format!("Ready to play with {n} mods."),
                    };
                    if collisions > 0 {
                        line = "Some mods change the same files. Check the order before playing.".into();
                    }
                    if let Some(t) = &self.last_launch {
                        line += &format!("   Last launch at {t}.");
                    }
                    msg(ui, line, if collisions > 0 { GOLD } else { GREEN })
                }
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(INK).inner_margin(egui::Margin { left: 30, right: 30, top: 22, bottom: 4 }))
            .show(ctx, |ui| {
                if locked {
                    ui.disable()
                }
                ui.set_opacity(appear);
                ui.add_space((1. - appear) * 10.);
                ui.label(RichText::new("AGE OF CALAMITY  ·  RECOMP").color(GOLD).strong().size(12.5));
                ui.label(RichText::new("Mod Library").font(FontId::new(32., self.serif.clone())).color(Color32::WHITE));
                msg(ui, "Turn your mods on, then press Play. The game files are never modified.", MUTED);
                ui.add_space(6.);

                // ---- carte du jeu
                card(ui, "GAME LOCATION", |ui| {
                    ui.horizontal(|ui| {
                        let mut dir = self.cfg.game_dir.clone();
                        let w = ui.available_width() - 98.;
                        if ui.add_sized([w, 30.], egui::TextEdit::singleline(&mut dir).margin(egui::Margin::symmetric(10, 6))).changed() {
                            self.cfg.game_dir = dir;
                        }
                        if pill_button(ui, "BROWSE", false, true, Vec2::new(86., 30.)) {
                            if let Some(d) = rfd::FileDialog::new().pick_folder() {
                                self.cfg.game_dir = d.display().to_string();
                                self.refresh()
                            }
                        }
                    });
                    if self.exes.contains(&self.cfg.exe) {
                        msg(ui, "●  Game found, ready to start.", GREEN)
                    } else {
                        msg(ui, "●  No game found here. Choose the AgeOfCalamityRecomp folder.", RED)
                    }
                });
                ui.add_space(2.);

                // ---- carte des mods
                let q = self.query.to_lowercase();
                let rows: Vec<_> = self
                    .p()
                    .order
                    .iter()
                    .enumerate()
                    .filter_map(|(i, n)| {
                        let on = !self.p().disabled.contains(n);
                        let m = self.mods.get(n)?;
                        let hit = m.paths.iter().any(|f| self.overlap.contains_key(f)) && on;
                        let valid = match self.filter.as_str() {
                            "On" => on,
                            "Off" => !on,
                            _ => true,
                        };
                        (valid && (q.is_empty() || n.to_lowercase().contains(&q) || summary(m).to_lowercase().contains(&q) || m.paths.iter().any(|s| s.contains(&q))))
                            .then(|| (i, n.clone(), on, hit))
                    })
                    .collect();
                // ---- clavier (hors champs de texte et fenêtres)
                if !locked && !self.help && !ctx.wants_keyboard_input() {
                    let pos = rows.iter().position(|r| r.1 == self.selected);
                    let (down, up, space, alt_up, alt_down, del, undo, f5, play, home, end) = ctx.input_mut(|i| (
                        i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                        i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                        i.consume_key(egui::Modifiers::NONE, egui::Key::Space),
                        i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowUp),
                        i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowDown),
                        i.consume_key(egui::Modifiers::NONE, egui::Key::Delete),
                        i.consume_key(egui::Modifiers::CTRL, egui::Key::Z),
                        i.consume_key(egui::Modifiers::NONE, egui::Key::F5),
                        i.consume_key(egui::Modifiers::CTRL, egui::Key::Enter),
                        i.consume_key(egui::Modifiers::ALT, egui::Key::Home),
                        i.consume_key(egui::Modifiers::ALT, egui::Key::End),
                    ));
                    if (down || up) && !rows.is_empty() {
                        let j = match pos {
                            None => 0,
                            Some(p) if down => (p + 1).min(rows.len() - 1),
                            Some(p) => p.saturating_sub(1),
                        };
                        let n = rows[j].1.clone();
                        self.select(&n);
                        self.scroll_to = Some(j)
                    }
                    if let Some(p) = pos {
                        let (i, n) = (rows[p].0, rows[p].1.clone());
                        if space { self.toggle_mod(&n) }
                        if alt_up && i > 0 { self.move_mod(&n, i - 1) }
                        if alt_down && i + 1 < count { self.move_mod(&n, i + 1) }
                        if home { self.move_mod(&n, 0) }
                        if end { self.move_mod(&n, usize::MAX) }
                        if del { self.dialog = Dialog::Archive(n) }
                    }
                    if undo {
                        if let Some(u) = self.undo.take() {
                            *self.cfg.profile() = u;
                            self.say("Change undone.", false);
                            self.save()
                        }
                    }
                    if f5 { self.say("Library refreshed.", false); self.refresh() }
                    if play { self.play(false) }
                }

                let card_frame = egui::Frame::new().fill(CARD).stroke(Stroke::new(1_f32, LINE)).corner_radius(14.).inner_margin(16.);
                let card_h = ui.available_height();
                card_frame.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_min_height((card_h - 36.).max(150.));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().interact_size.y = 28.;
                        ui.spacing_mut().button_padding = Vec2::new(12., 5.);
                        ui.set_height(30.);
                        title(ui, "MODS");
                        chip(ui, &format!("{active} of {count} on"));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.menu_button("More", |ui| {
                                if ui.button("Turn all shown on").clicked() {
                                    let ok: Vec<String> = rows.iter().map(|r| r.1.clone()).filter(|n| self.mods.get(n).is_some_and(|m| !m.blocked())).collect();
                                    self.edit(|p| p.disabled.retain(|d| !ok.contains(d)));
                                    ui.close_menu()
                                }
                                if ui.button("Turn all shown off").clicked() {
                                    let shown: Vec<String> = rows.iter().map(|r| r.1.clone()).collect();
                                    self.edit(|p| for n in &shown { if !p.disabled.contains(n) { p.disabled.push(n.clone()) } });
                                    ui.close_menu()
                                }
                                if ui.add_enabled(self.undo.is_some(), egui::Button::new("Undo last change")).clicked() {
                                    if let Some(u) = self.undo.take() {
                                        *self.cfg.profile() = u;
                                        self.say("Change undone.", false);
                                        self.save()
                                    }
                                    ui.close_menu()
                                }
                                ui.separator();
                                if ui.button("Refresh list").clicked() { self.say("Library refreshed.", false); self.refresh(); ui.close_menu() }
                                if ui.button("Open mods folder").clicked() { open(library_dir()); ui.close_menu() }
                                if ui.button("Keyboard shortcuts").clicked() { self.help = true; ui.close_menu() }
                            });
                            let idx = self.cfg.current;
                            egui::ComboBox::from_id_salt("profile")
                                .width(120.)
                                .selected_text(&self.p().name)
                                .show_ui(ui, |ui| {
                                    for (i, p) in self.cfg.profiles.iter().enumerate() {
                                        ui.selectable_value(&mut self.cfg.current, i, &p.name);
                                    }
                                });
                            if idx != self.cfg.current {
                                self.undo = None;
                                self.select_active();
                                self.say("", false);
                                self.save()
                            }
                            msg(ui, "Profile", MUTED);
                        });
                    });
                    ui.add_space(4.);
                    ui.horizontal(|ui| {
                        if pill_button(ui, "+ ADD ZIP", false, self.job.is_none(), Vec2::new(90., 28.)) {
                            if let Some(z) = rfd::FileDialog::new().add_filter("ZIP", &["zip"]).pick_files() {
                                self.import_many(z, ctx)
                            }
                        }
                        if pill_button(ui, "+ ADD FOLDER", false, self.job.is_none(), Vec2::new(112., 28.)) {
                            if let Some(d) = rfd::FileDialog::new().pick_folder() {
                                self.import_many(vec![d], ctx)
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            for k in ["Off", "On", "All"] {
                                let sel = self.filter == k;
                                if ui.selectable_label(sel, k).clicked() {
                                    self.filter = k.into()
                                }
                            }
                            let w = ui.available_width().min(170.);
                            let search = ui.add(egui::TextEdit::singleline(&mut self.query).hint_text("Search").margin(egui::Margin::symmetric(10, 4)).desired_width(w));
                            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::F)) {
                                search.request_focus()
                            }
                        });
                    });
                    ui.add_space(6.);

                    if rows.is_empty() {
                        ui.add_space(28.);
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new(if count == 0 { "No mods yet" } else { "Nothing matches" }).size(17.).color(Color32::WHITE));
                            msg(ui, if count == 0 { "Drag a mod folder or ZIP onto this window." } else { "Try another search or filter." }, MUTED)
                        });
                        return;
                    }
                    let row_h = if self.cfg.compact { 44. } else { 62. };
                    let mut area = egui::ScrollArea::vertical().id_salt("mods").auto_shrink([false, false]);
                    if let Some(j) = self.scroll_to.take() {
                        let view = ui.available_height();
                        let off = ctx.data(|d| d.get_temp::<f32>(egui::Id::new("mods_off"))).unwrap_or(0.);
                        let top = j as f32 * row_h;
                        if top < off {
                            area = area.vertical_scroll_offset(top)
                        } else if top + row_h > off + view {
                            area = area.vertical_scroll_offset(top + row_h - view)
                        }
                    }
                    let out = area.show_rows(ui, row_h - 2., rows.len(), |ui, range| {
                        for (i, n, on, hit) in &rows[range] {
                            let m = &self.mods[n];
                            let selected = *n == self.selected;
                            let blocked = m.blocked();
                            let mut flip = false;
                            let mut move_to = None;
                            let mut menu: Option<&'static str> = None;
                            let sub = if blocked {
                                "Needs a look before it can be turned on".to_string()
                            } else if *hit {
                                "Shares files with another mod".to_string()
                            } else {
                                summary(m)
                            };
                            let color = if blocked { RED } else if *hit { GOLD } else if *on { GREEN } else { MUTED };
                            let row_id = egui::Id::new(("row", n));
                            let was_hot = ctx.data(|d| d.get_temp::<bool>(row_id)).unwrap_or(false);
                            let hot = ctx.animate_bool_with_time(row_id.with("a"), was_hot, 0.12);
                            let sel = ctx.animate_bool_with_time(row_id.with("s"), selected, 0.18);
                            let onk = ctx.animate_bool_with_time(row_id.with("o"), *on, 0.2);
                            let inner_h = row_h - 20.;
                            let fr = ui.push_id(n, |ui| {
                                egui::Frame::new()
                                    .fill(FIELD.lerp_to_gamma(Color32::from_rgb(18, 31, 56), hot).lerp_to_gamma(Color32::from_rgb(24, 42, 72), sel))
                                    .stroke(Stroke::new(1_f32, LINE.lerp_to_gamma(GOLD_DIM, sel.max(hot * 0.5))))
                                    .corner_radius(10.)
                                    .inner_margin(egui::Margin { left: 14, right: 10, top: 8, bottom: 8 })
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.set_height(inner_h);
                                            let mut v = *on;
                                            if toggle(ui, &mut v) {
                                                flip = true
                                            }
                                            let right = if count > 1 { 160. } else { 90. };
                                            let width = (ui.available_width() - right).max(110.);
                                            let (r, s) = ui.allocate_exact_size(Vec2::new(width, inner_h), Sense::click());
                                            if s.clicked() {
                                                self.selected = n.clone();
                                                self.sel_at = Instant::now()
                                            }
                                            if s.double_clicked() {
                                                flip = true
                                            }
                                            let s = s.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Double-click to turn on or off · right-click for more");
                                            s.context_menu(|ui| {
                                                ui.set_min_width(190.);
                                                if ui.button(if *on { "Turn off" } else { "Turn on" }).clicked() { menu = Some("flip"); ui.close_menu() }
                                                if ui.button("Turn on and put first").clicked() { menu = Some("top_on"); ui.close_menu() }
                                                ui.separator();
                                                if ui.add_enabled(*i > 0, egui::Button::new("Move to top")).clicked() { menu = Some("top"); ui.close_menu() }
                                                if ui.add_enabled(i + 1 < count, egui::Button::new("Move to bottom")).clicked() { menu = Some("bottom"); ui.close_menu() }
                                                ui.separator();
                                                if ui.button("Details").clicked() { menu = Some("details"); ui.close_menu() }
                                                if ui.button("Open folder").clicked() { menu = Some("open"); ui.close_menu() }
                                                if ui.button("Copy name").clicked() { menu = Some("copy"); ui.close_menu() }
                                                if ui.button("Remove from list…").clicked() { menu = Some("archive"); ui.close_menu() }
                                            });
                                            let painter = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
                                            let name_col = MUTED.lerp_to_gamma(Color32::WHITE, onk.max(hot).max(sel));
                                            let dx = hot * 2.;
                                            if self.cfg.compact {
                                                painter.text(r.left_center() + Vec2::new(dx, 0.), Align2::LEFT_CENTER, n, FontId::proportional(14.), name_col);
                                            } else {
                                                painter.text(r.left_top() + Vec2::new(dx, 2.), Align2::LEFT_TOP, n, FontId::proportional(15.5), name_col);
                                                painter.text(r.left_bottom() + Vec2::new(dx, 0.), Align2::LEFT_BOTTOM, &sub, FontId::proportional(12.), color);
                                            }
                                            if pill_button(ui, "DETAILS", false, true, Vec2::new(74., 26.)) {
                                                menu = Some("details")
                                            }
                                            if count > 1 {
                                                if small_icon_button(ui, "▲", *i > 0) { move_to = Some(i - 1) }
                                                if small_icon_button(ui, "▼", i + 1 < count) { move_to = Some(i + 1) }
                                            }
                                        });
                                    })
                            });
                            let rr = fr.inner.response.rect;
                            if sel > 0.01 {
                                let h = (rr.height() - 16.) * sel;
                                let bar = egui::Rect::from_center_size(Pos2::new(rr.left() + 4., rr.center().y), Vec2::new(3., h));
                                ui.painter().rect_filled(bar, 2, GOLD.gamma_multiply(sel));
                            }
                            let now_hot = ui.rect_contains_pointer(rr);
                            ctx.data_mut(|d| d.insert_temp(row_id, now_hot));
                            if now_hot != was_hot || (hot > 0. && hot < 1.) || (sel > 0. && sel < 1.) || (onk > 0. && onk < 1.) {
                                ctx.request_repaint()
                            }
                            if flip { self.toggle_mod(n) }
                            if let Some(j) = move_to {
                                self.select(n);
                                self.edit(|p| p.order.swap(*i, j))
                            }
                            match menu {
                                Some("flip") => self.toggle_mod(n),
                                Some("top_on") => {
                                    if blocked {
                                        self.say("Check the mod details before turning it on.", true)
                                    } else {
                                        let nn = n.clone();
                                        self.select(n);
                                        self.edit(|p| {
                                            p.order.retain(|x| x != &nn);
                                            p.order.insert(0, nn.clone());
                                            p.disabled.retain(|x| x != &nn)
                                        });
                                        self.scroll_to = Some(0)
                                    }
                                }
                                Some("top") => self.move_mod(n, 0),
                                Some("bottom") => self.move_mod(n, usize::MAX),
                                Some("details") => {
                                    self.select(n);
                                    self.dialog = Dialog::Details(n.clone())
                                }
                                Some("open") => open(library_dir().join(n)),
                                Some("copy") => {
                                    ctx.copy_text(n.clone());
                                    self.say("Name copied.", false)
                                }
                                Some("archive") => self.dialog = Dialog::Archive(n.clone()),
                                _ => (),
                            }
                        }
                    });
                    ctx.data_mut(|d| d.insert_temp(egui::Id::new("mods_off"), out.state.offset.y));
                });

                if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
                    let r = ui.max_rect();
                    let k = (now_t * 4.).sin() * 0.5 + 0.5;
                    ui.painter().rect_filled(r, 10, INK.gamma_multiply(0.85));
                    ui.painter().rect_stroke(r.shrink(2.), 10, Stroke::new(2. + k, GOLD.gamma_multiply(0.6 + 0.4 * k)), StrokeKind::Inside);
                    ui.painter().text(r.center() - Vec2::new(0., 10.), Align2::CENTER_CENTER, "Drop to add", FontId::new(26., self.serif.clone()), GOLD);
                    ui.painter().text(r.center() + Vec2::new(0., 20.), Align2::CENTER_CENTER, "Mod folders and ZIP files. New mods start turned off.", FontId::proportional(13.), MUTED);
                    ctx.request_repaint()
                }
            });
        // fond assombri (fondu) derrière les fenêtres
        let dim = ctx.animate_bool_with_time(egui::Id::new("dim"), locked || self.help, 0.18);
        if dim > 0. {
            let screen = ctx.screen_rect();
            egui::Area::new(egui::Id::new("backdrop"))
                .order(egui::Order::Middle)
                .fixed_pos(screen.min)
                .interactable(false)
                .show(ctx, |ui| {
                    ui.painter().rect_filled(screen, 0, Color32::from_black_alpha((150. * dim) as u8));
                });
            if dim < 1. {
                ctx.request_repaint()
            }
        }
        if self.help {
            let mut open = true;
            egui::Window::new("Keyboard shortcuts")
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .anchor(Align2::CENTER_CENTER, [0., 0.])
                .show(ctx, |ui| {
                    ui.set_width(360.);
                    egui::Grid::new("keys").num_columns(2).spacing([24., 8.]).show(ui, |ui| {
                        for (k, v) in [
                            ("↑ / ↓", "Select the previous / next mod"),
                            ("Space", "Enable or disable the selected mod"),
                            ("Double-click", "Enable or disable a mod"),
                            ("Right-click", "More actions on a mod"),
                            ("Alt + ↑ / ↓", "Move the selected mod up / down"),
                            ("Alt + Home / End", "Move it to the top / bottom"),
                            ("Delete", "Archive the selected mod"),
                            ("Ctrl + F", "Search"),
                            ("Ctrl + Z", "Undo the last change"),
                            ("F5", "Refresh the library"),
                            ("Ctrl + Enter", "Play"),
                            ("Esc", "Close a window / clear the search"),
                            ("F1", "Show this list"),
                        ] {
                            ui.label(RichText::new(k).strong().color(GOLD));
                            ui.label(v);
                            ui.end_row();
                        }
                    });
                });
            if !open {
                self.help = false
            }
        }
        // notification animée en bas à droite
        if let Some((text, err, at)) = self.toast.clone() {
            let age = at.elapsed().as_secs_f32();
            let life = if err { 6. } else { 3.5 };
            if age > life + 0.4 {
                self.toast = None
            } else {
                let k = ease(age / 0.25).min(ease((life + 0.4 - age) / 0.4));
                let screen = ctx.screen_rect();
                egui::Area::new(egui::Id::new("toast"))
                    .order(egui::Order::Tooltip)
                    .anchor(Align2::RIGHT_BOTTOM, [-24., -108. + (1. - k) * 24.])
                    .interactable(false)
                    .show(ctx, |ui| {
                        ui.set_opacity(k);
                        let _ = screen;
                        egui::Frame::new()
                            .fill(CARD)
                            .stroke(Stroke::new(1_f32, if err { RED } else { GOLD_DIM }))
                            .corner_radius(10.)
                            .inner_margin(egui::Margin::symmetric(16, 10))
                            .show(ui, |ui| {
                                ui.set_max_width(360.);
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(if err { "!" } else { "✓" }).strong().color(if err { RED } else { GREEN }));
                                    ui.label(RichText::new(&text).color(Color32::WHITE).size(13.));
                                });
                            });
                    });
                ctx.request_repaint()
            }
        }
        if locked {
            let heading_text = match self.dialog {
                Dialog::Review => "Review load order",
                Dialog::Update => "Update available",
                Dialog::Settings => "Settings",
                Dialog::Details(ref n) => n.as_str(),
                Dialog::Archive(_) => "Archive mod?",
                _ => "Delete profile?",
            };
            let frame = egui::Frame::new().fill(CARD).stroke(Stroke::new(1_f32, GOLD_DIM)).corner_radius(16.).inner_margin(18.);
            let title_text = heading_text.to_owned();
            let window = egui::Window::new(&title_text).id(egui::Id::new("dialog")).title_bar(false).frame(frame).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER,[0.,0.]).show(ctx,|ui|{
    match &self.dialog{
     Dialog::Settings=>{self.settings(ui);return}
     Dialog::Update=>{self.update_dialog(ui,ctx);return}
     Dialog::Details(n)=>{let n=n.clone();self.details(ui,n);return}
     Dialog::Review=>{
      ui.set_width(490.);
      if heading(ui,&self.serif,"Review load order"){self.dialog=Dialog::None}
      msg(ui,"Shared files load from the first mod only. Archives are not merged.",GOLD);
      egui::ScrollArea::vertical().max_height(280.).show(ui,|ui|{
       for (f,n) in &self.overlap{ui.label(f);msg(ui,format!("Winner · {}",n[0]),GREEN);msg(ui,format!("Overridden · {}",n[1..].join(", ")),MUTED)}
      });
      if ui.button("Play with this order").clicked(){self.dialog=Dialog::None;self.play(true)}
     }
     Dialog::Archive(n)=>{
      ui.set_width(390.);ui.label(RichText::new("Remove this mod?").font(FontId::new(22.,self.serif.clone())).color(Color32::WHITE));ui.label(format!("Move {n} out of all profiles? You can move its folder back from Settings → Archive."));
      if ui.button("Move to archive").clicked(){let result=match running(){Ok(false)=>archive(n),Ok(true)=>Err("Close Recomp before archiving mods.".into()),Err(e)=>Err(e)};self.dialog=Dialog::None;match result{Ok(_)=>{self.say("Mod archived.",false);self.refresh()},Err(e)=>self.say(e,true)}}
     }
     Dialog::Delete=>{ui.set_width(390.);ui.label(RichText::new("Delete profile?").font(FontId::new(22.,self.serif.clone())).color(Color32::WHITE));ui.label(format!("Remove profile {}? Mods stay installed.",self.p().name));if ui.button("Delete profile").clicked(){self.cfg.profiles.remove(self.cfg.current);self.cfg.current=0;self.undo=None;self.select_active();self.save();self.dialog=Dialog::None}}
     _=>()
    }
    if ui.button("Cancel").on_hover_text("Esc").clicked(){self.close_dialog()}
   });
            // clic dans le vide : fermer (sauf si une liste déroulante est ouverte)
            if let Some(w) = window {
                let pos = ctx.input(|i| i.pointer.any_pressed().then(|| i.pointer.interact_pos()).flatten());
                if let Some(pos) = pos {
                    if !w.response.rect.contains(pos) && !ctx.memory(|m| m.any_popup_open()) && !self.help {
                        self.close_dialog()
                    }
                }
            }
        }
    }
}
fn main() -> eframe::Result {
    if std::env::args().any(|a| a == "--audit") {
        let cfg = Config::load().expect("config");
        let names = list_library().expect("library");
        let mods = catalog(&names, &cfg.game_dir);
        let p = &cfg.profiles[cfg.current];
        let check = save_296(&cfg.game_dir);
        println!(
            "mods={} conflicts={} save296={} guard={:?}",
            mods.len(),
            conflicts(p, &mods).len(),
            check,
            guard(p, &mods, check)
        );
        for (n, m) in mods {
            println!("{} {:?} {:?} {}", n, m.tags, m.notes, m.count)
        }
        return Ok(());
    }
    // One launcher per Windows session. Windows releases the handle when the process exits.
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn CreateMutexW(
                sa: *const std::ffi::c_void,
                owner: i32,
                name: *const u16,
            ) -> *mut std::ffi::c_void;
            fn GetLastError() -> u32;
            fn CloseHandle(h: *mut std::ffi::c_void) -> i32;
        }
        let name: Vec<u16> = "Local\\ACRModLauncher_02"
            .encode_utf16()
            .chain(Some(0))
            .collect();
        // Après une mise à jour, l'ancien exe se ferme : attendre qu'il libère le verrou.
        let tries = if std::env::args().any(|a| a == "--updated") { 100 } else { 1 };
        let mut exists = true;
        for i in 0..tries {
            exists = unsafe {
                let h = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
                let e = !h.is_null() && GetLastError() == 183;
                if e && !h.is_null() && i + 1 < tries {
                    CloseHandle(h);
                }
                e
            };
            if !exists {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        if exists {
            rfd::MessageDialog::new()
                .set_title("AoC Mod Loader")
                .set_description("The launcher is already open.")
                .show();
            return Ok(());
        }
    }
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1060., 740.])
            .with_min_inner_size([980., 660.])
            .with_title(format!("AoC Mod Loader  ·  {}", short_version()))
            .with_icon(std::sync::Arc::new(egui::IconData {
                rgba: include_bytes!("../icon/window.rgba").to_vec(),
                width: 128,
                height: 128,
            })),
        ..Default::default()
    };
    eframe::run_native(
        "AoC Mod Launcher",
        opts,
        Box::new(|cc| {
            App::new(cc)
                .map(|a| Box::new(a) as Box<dyn eframe::App>)
                .map_err(|e| {
                    rfd::MessageDialog::new()
                        .set_title("Launcher setup error")
                        .set_description(&e)
                        .show();
                    e.into()
                })
        }),
    )
}
