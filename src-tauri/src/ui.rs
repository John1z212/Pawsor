//! Pawsor settings window built in pure Rust (eframe/egui) without WebView2.
use crate::{pack::{self, Pack}, pointer::{self, PointerCache}, rig::{self, PoseBlender}, rig_gl::GpuRig, settings::{self, Settings}, sound, WM_RELOAD};
use eframe::egui::{self, Color32, ColorImage, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Vec2};
use image::{ImageReader, RgbaImage};
use std::{collections::HashMap, fs, io::Cursor, path::{Path, PathBuf}, sync::Arc, time::{Duration, Instant, SystemTime}};
use windows::{core::*, Win32::{Foundation::*, System::Threading::{CreateMutexW, GetCurrentProcess, SetProcessWorkingSetSize}, UI::{Controls::Dialogs::*, WindowsAndMessaging::*}}};

const PAGE: Color32 = Color32::from_rgb(0xf2, 0xf4, 0xf7);
const SHEET: Color32 = Color32::from_rgb(0xf8, 0xf9, 0xfb);
const CARD: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
const CARD_LINE: Color32 = Color32::from_rgb(0xe3, 0xe7, 0xec);
const PILL_BG: Color32 = Color32::from_rgb(0xf1, 0xf3, 0xf6);
const INK: Color32 = Color32::from_rgb(0x16, 0x18, 0x1d);
const SOFT: Color32 = Color32::from_rgb(0x64, 0x6f, 0x79);
const LINE: Color32 = Color32::from_rgb(0xed, 0xf0, 0xf3);
const EYE: Color32 = Color32::from_rgb(0xbe, 0xe6, 0x9b);
const LIVE: Color32 = Color32::from_rgb(0x22, 0xc5, 0x5e);
const YARN: Color32 = Color32::from_rgb(0xd1, 0x3b, 0x45);
const TRACK_OFF: Color32 = Color32::from_rgb(0xc5, 0xcd, 0xd4);

fn f_bold(sz: f32) -> FontId { FontId::new(sz, FontFamily::Name("bold".into())) }
fn f_semi(sz: f32) -> FontId { FontId::new(sz, FontFamily::Name("semi".into())) }
fn f_reg(sz: f32) -> FontId { FontId::proportional(sz) }

const DIRS: [&str; 8] = ["Front", "Front-right", "Right", "Back-right", "Back", "Back-left", "Left", "Front-left"];

const MOVES: [(&str, &str, &str); 27] = [
    ("idle", "Idle", "breathe & idle"), ("walk", "Move cursor", "walk / glide"), ("run", "Swipe fast", "sprint"), ("skid", "Stop suddenly", "brake skid"),
    ("left", "Left click", "left tap"), ("right", "Right click", "right tap"), ("both", "Middle click", "double slam"), ("double", "Double click", "pounce"),
    ("hold", "Hold still", "crouch & wiggle"), ("rage", "Rapid clicks", "angry / threat pose"), ("drag", "Drag", "tug toy"), ("file", "Drag file", "carry paper"),
    ("roll", "Scroll wheel", "unique scroll trick"), ("hop", "Back / Forward", "happy hop"), ("purr", "Gentle wiggle", "happy hearts"), ("dizzy", "Hard shake", "spin & tumble"),
    ("chase", "Move in circles", "spin chase"), ("bump", "Hit screen edge", "head bonk"), ("hand", "Hover link", "point paw"), ("no", "Disabled area", "shake head"),
    ("loading", "System busy", "waiting"), ("meow", "Change volume", "voice bubble"), ("sit", "Idle 6s", "sit / chill"), ("play", "Idle 13s", "play with toy"),
    ("lie", "Idle 25s", "lie down"), ("sleep", "Idle longer", "fall asleep"), ("wake", "Move while asleep", "stretch & wake"),
];

static ICON_PNG: &[u8] = include_bytes!("../icons/icon.png");

pub fn run(dir: PathBuf, hotkey_ok: bool, check_now: bool) {
    // Prevent opening two settings windows at once (uses a dedicated mutex so browser tabs with the same title do not collide)
    let _mutex = unsafe {
        let m = CreateMutexW(None, false, w!("Local\\vn.pawsor.app.settings")).ok();
        if GetLastError() == ERROR_ALREADY_EXISTS { return; }
        m
    };
    let icon = ImageReader::new(Cursor::new(ICON_PNG)).with_guessed_format().ok()
        .and_then(|r| r.decode().ok()).map(|im| {
            let rgba = im.into_rgba8();
            let (width, height) = rgba.dimensions();
            egui::IconData { rgba: rgba.into_raw(), width, height }
        });
    let mut vp = egui::ViewportBuilder::default()
        .with_title("Pawsor")
        .with_inner_size([960.0, 700.0])
        .with_min_inner_size([840.0, 580.0])
        .with_drag_and_drop(true);
    if let Some(ic) = icon { vp = vp.with_icon(Arc::new(ic)); }
    // Windows DWM already composites windowed OpenGL tear-free; disabling wglSwapInterval avoids driver VSync spin-wait CPU burn!
    let opts = eframe::NativeOptions { viewport: vp, vsync: false, ..Default::default() };
    if let Err(e) = eframe::run_native("Pawsor", opts, Box::new(move |cc| {
        setup_style(&cc.egui_ctx);
        let gpu = cc.gl.clone().and_then(GpuRig::from_glow);
        Ok(Box::new(AppUi::new(dir, hotkey_ok, check_now, gpu)))
    })) {
        let _ = fs::write(std::env::temp_dir().join("pawsor-error.txt"), format!("egui error: {e}"));
    }
}

fn setup_style(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let win_fonts = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into())).join("Fonts");
    for (name, file) in [
        ("segoe", "segoeui.ttf"),
        ("segoe_semi", "seguisb.ttf"),
        ("segoe_bold", "segoeuib.ttf"),
    ] {
        if let Ok(bytes) = fs::read(win_fonts.join(file)) {
            fonts.font_data.insert(name.into(), Arc::new(FontData::from_owned(bytes)));
        }
    }
    if !fonts.font_data.contains_key("segoe") {
        if let Ok(bytes) = fs::read(win_fonts.join("arial.ttf")) {
            fonts.font_data.insert("arial".into(), Arc::new(FontData::from_owned(bytes)));
        }
    }
    let reg = if fonts.font_data.contains_key("segoe") { "segoe" } else if fonts.font_data.contains_key("arial") { "arial" } else { "" };
    if !reg.is_empty() {
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, reg.into());
    }
    let bold_list = fonts.families.entry(FontFamily::Name("bold".into())).or_default();
    if fonts.font_data.contains_key("segoe_bold") { bold_list.push("segoe_bold".into()); }
    if fonts.font_data.contains_key("segoe_semi") { bold_list.push("segoe_semi".into()); }
    if !reg.is_empty() { bold_list.push(reg.into()); }
    let semi_list = fonts.families.entry(FontFamily::Name("semi".into())).or_default();
    if fonts.font_data.contains_key("segoe_semi") { semi_list.push("segoe_semi".into()); }
    if fonts.font_data.contains_key("segoe_bold") { semi_list.push("segoe_bold".into()); }
    if !reg.is_empty() { semi_list.push(reg.into()); }
    ctx.set_fonts(fonts);

    let mut v = egui::Visuals::light();
    v.panel_fill = SHEET;
    v.window_fill = SHEET;
    v.override_text_color = Some(INK);
    v.selection.bg_fill = EYE;
    v.selection.stroke = Stroke::new(1.0_f32, INK);
    v.widgets.inactive.bg_fill = PILL_BG;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, CARD_LINE);
    v.widgets.hovered.bg_fill = Color32::from_rgb(0xe8, 0xec, 0xf0);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, SOFT);
    v.widgets.active.bg_fill = INK;
    v.widgets.active.fg_stroke = Stroke::new(1.5_f32, EYE);
    ctx.set_visuals(v);
}

struct AppUi {
    dir: PathBuf,
    settings: Settings,
    models: Vec<Pack>,
    hotkey_ok: bool,
    dir_idx: usize,
    preview_yaw: f32,
    clip: String,
    clip_from: Instant,
    gpu: Option<GpuRig>,
    blender: PoseBlender,
    rt_buf: Vec<u32>,
    last_frame: Instant,
    sheet_key: (String, String),
    sheet_img: Option<RgbaImage>,
    frame_key: (String, String, usize, u32, String, u32, u64, String),
    preview_tex: Option<TextureHandle>,
    ptr_cache: PointerCache,
    ptr_ver: u64,
    ptr_tex: Option<TextureHandle>,
    ptr_tex_ver: u64,
    icons: HashMap<String, Option<TextureHandle>>,
    icon_rx: Option<std::sync::mpsc::Receiver<Vec<(String, ColorImage)>>>,
    self_hwnd: HWND,
    vis_cache: (Option<Instant>, bool),
    confirm_del: Option<(String, Instant)>,
    error: Option<String>,
    last_mtime: Option<SystemTime>,
    last_poll: Instant,
    last_preview: Option<Instant>,
    pet_name_dirty: bool,
    pet_name_focused: bool,
    upd_state: UpdateState,
    upd_rx: Option<std::sync::mpsc::Receiver<Option<crate::updater::ReleaseInfo>>>,
    dl_rx: Option<std::sync::mpsc::Receiver<std::result::Result<crate::updater::PreparedUpdate, String>>>,
    upd_auto: bool,
    models_zone_rect: Rect,
}

enum UpdateState {
    Idle,
    Checking,
    UpToDate,
    Available(crate::updater::ReleaseInfo),
    Downloading(crate::updater::ReleaseInfo),
    InstallErr(crate::updater::ReleaseInfo, String),
    Err,
}

impl AppUi {
    fn new(dir: PathBuf, hotkey_ok: bool, check_now: bool, gpu: Option<GpuRig>) -> Self {
        let models_dir = dir.join("models");
        let _ = pack::install_builtin(&models_dir);
        let mut settings = settings::load(&dir);
        let models = pack::list(&models_dir);
        if !models.iter().any(|m| m.id == settings.model) {
            settings.model = pack::BUILTIN.into();
        }
        let last_mtime = fs::metadata(dir.join("settings.json")).and_then(|m| m.modified()).ok();
        let mut ptr_cache = PointerCache::default();
        let loaded_ptr = pointer::load(&dir);
        if settings.pointer == "custom" && loaded_ptr.is_none() {
            settings.pointer = "cat".into();
        }
        ptr_cache.set(loaded_ptr);
        // Pre-decode all model icons on a background thread so the first Settings frame renders immediately
        let icon_ids: Vec<String> = models.iter().map(|m| m.id.clone()).collect();
        let icon_dir = models_dir.clone();
        let (itx, irx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut decoded = Vec::with_capacity(icon_ids.len());
            for id in icon_ids {
                let bytes = pack::builtin_icon(&id).map(|b| b.to_vec())
                    .or_else(|| fs::read(icon_dir.join(&id).join("icon.png")).ok());
                if let Some(im) = bytes
                    .and_then(|b| ImageReader::new(Cursor::new(b)).with_guessed_format().ok())
                    .and_then(|r| r.decode().ok())
                {
                    // Thumbnails render at 60pt (~105px at 175% DPI): resize to 96x96 -> ~7x less GPU texture RAM!
                    let im = if im.width() > 96 || im.height() > 96 {
                        im.resize(96, 96, image::imageops::FilterType::Triangle)
                    } else { im };
                    let rgba = im.into_rgba8();
                    let (w, h) = rgba.dimensions();
                    decoded.push((id, ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba)));
                }
            }
            let _ = itx.send(decoded);
        });
        // Check immediately if opened from an update toast; otherwise defer by 2.5s to keep window launch snappy
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            if !check_now { std::thread::sleep(Duration::from_millis(2500)); }
            let _ = tx.send(crate::updater::fetch_latest_release());
        });
        AppUi {
            dir, settings, models, hotkey_ok, dir_idx: 7, preview_yaw: 7.0 * std::f32::consts::FRAC_PI_4,
            clip: "idle".into(), clip_from: Instant::now(), gpu, blender: PoseBlender::new(),
            rt_buf: vec![0u32; 256 * 256], last_frame: Instant::now(),
            sheet_key: (String::new(), String::new()), sheet_img: None, frame_key: (String::new(), String::new(), 0, u32::MAX, String::new(), 0, 0, String::new()),
            preview_tex: None, ptr_cache, ptr_ver: 1, ptr_tex: None, ptr_tex_ver: 0, icons: HashMap::new(), icon_rx: Some(irx), self_hwnd: HWND::default(), vis_cache: (None, true), confirm_del: None, error: None,
            last_mtime, last_poll: Instant::now(), last_preview: None, pet_name_dirty: false, pet_name_focused: false,
            upd_state: if check_now { UpdateState::Checking } else { UpdateState::Idle }, upd_rx: Some(rx), dl_rx: None, upd_auto: !check_now,
            models_zone_rect: Rect::NOTHING,
        }
    }

    fn poll_update(&mut self) {
        if let Some(rx) = &self.upd_rx {
            if let Ok(res) = rx.try_recv() {
                self.upd_rx = None;
                let was_auto = self.upd_auto;
                self.upd_auto = false;
                let cur_v = env!("CARGO_PKG_VERSION");
                self.upd_state = match res {
                    Some(rel) => {
                        if crate::updater::is_newer_version(&rel.tag, cur_v) {
                            UpdateState::Available(rel)
                        } else {
                            UpdateState::UpToDate
                        }
                    }
                    None => if was_auto { UpdateState::Idle } else { UpdateState::Err },
                };
            }
        }
        if let Some(rx) = &self.dl_rx {
            if let Ok(res) = rx.try_recv() {
                self.dl_rx = None;
                let rel = match &self.upd_state {
                    UpdateState::Downloading(r) | UpdateState::Available(r) | UpdateState::InstallErr(r, _) => Some(r.clone()),
                    _ => None,
                };
                match res {
                    Ok(prep) => {
                        if let Err(err) = crate::updater::launch_apply_and_exit(&prep) {
                            if let Some(r) = rel {
                                self.upd_state = UpdateState::InstallErr(r, err);
                            } else {
                                self.upd_state = UpdateState::Err;
                            }
                        }
                    }
                    Err(err) => {
                        if let Some(r) = rel {
                            self.upd_state = UpdateState::InstallErr(r, err);
                        } else {
                            self.upd_state = UpdateState::Err;
                        }
                    }
                }
            }
        }
    }

    fn start_update_download(&mut self, rel: crate::updater::ReleaseInfo) {
        if matches!(self.upd_state, UpdateState::Downloading(_)) { return; }
        let url = rel.url.clone();
        self.upd_state = UpdateState::Downloading(rel);
        let (tx, rx) = std::sync::mpsc::channel();
        self.dl_rx = Some(rx);
        std::thread::spawn(move || { let _ = tx.send(crate::updater::download_and_prepare(&url)); });
    }

    fn models_dir(&self) -> PathBuf { self.dir.join("models") }

    fn current_model(&self) -> &Pack {
        self.models.iter().find(|m| m.id == self.settings.model).unwrap_or(&self.models[0])
    }

    fn commit(&mut self) {
        self.pet_name_dirty = false;
        self.settings = self.settings.clone().clean();
        if !self.models.iter().any(|m| m.id == self.settings.model) {
            self.settings.model = pack::BUILTIN.into();
        }
        self.error = None;
        if let Err(e) = settings::save(&self.dir, &self.settings) {
            self.error = Some(format!("Could not save settings: {e}"));
        }
        self.last_mtime = fs::metadata(self.dir.join("settings.json")).and_then(|m| m.modified()).ok();
        unsafe {
            if let Ok(hwnd) = FindWindowW(w!("PawsorDaemon"), None) {
                if !hwnd.is_invalid() { let _ = PostMessageW(Some(hwnd), WM_RELOAD, WPARAM(0), LPARAM(0)); }
            }
        }
    }

    fn poll_external(&mut self) {
        if self.last_poll.elapsed() < Duration::from_millis(500) { return; }
        self.last_poll = Instant::now();
        let mtime = fs::metadata(self.dir.join("settings.json")).and_then(|m| m.modified()).ok();
        if mtime != self.last_mtime {
            self.last_mtime = mtime;
            let keep_name = if self.pet_name_focused || self.pet_name_dirty { Some(self.settings.pet_name.clone()) } else { None };
            let mut next = settings::load(&self.dir);
            if let Some(n) = keep_name { next.pet_name = n; }
            if next.pointer == "custom" && !self.ptr_cache.has() {
                next.pointer = "cat".into();
            }
            if !self.models.iter().any(|m| m.id == next.model) {
                next.model = pack::BUILTIN.into();
            }
            self.settings = next;
        }
    }

    fn play(&mut self, clip: &str, with_sound: bool) {
        self.clip = clip.into();
        self.clip_from = Instant::now();
        if with_sound && self.settings.sound {
            let m = self.current_model().clone();
            let wav = if pack::is_builtin(&m.id) {
                pack::builtin_sound(&m.id, clip).map(|b| b.to_vec())
            } else {
                m.sounds.get(clip).and_then(|f| fs::read(self.models_dir().join(&m.id).join(f)).ok())
            };
            if let Some(wav) = wav {
                if sound::is_valid_wav(&wav) {
                    sound::play_owned(sound::scaled(wav, self.settings.volume));
                }
            }
        }
    }

    fn import_path(&mut self, path: &std::path::Path) {
        self.error = None;
        const MAX_IMPORT_BYTES: u64 = 64 * 1024 * 1024;
        if let Ok(meta) = fs::metadata(path) {
            if meta.len() > MAX_IMPORT_BYTES {
                self.error = Some("File is too large (maximum 64 MB)".into());
                return;
            }
        }
        let name = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "model".into());
        match fs::read(path).map_err(|e| format!("Could not read file: {e}")).and_then(|b| pack::import(&name, &b, &self.models_dir())) {
            Ok(id) => {
                self.icons.remove(&id);
                self.sheet_key = (String::new(), String::new());
                self.sheet_img = None;
                self.frame_key.0.clear();
                self.last_preview = None;
                self.models = pack::list(&self.models_dir());
                self.settings.model = id;
                self.play("idle", false);
                self.commit();
            }
            Err(e) => self.error = Some(e),
        }
    }

    fn import_pointer_path(&mut self, path: &Path) {
        match pointer::import_file(path) {
            Ok(ptr) => match pointer::save(&self.dir, &ptr) {
                Ok(()) => {
                    self.ptr_cache.set(Some(ptr));
                    self.ptr_ver = self.ptr_ver.wrapping_add(1);
                    self.settings.pointer = "custom".into();
                    self.settings.dot = true;
                    self.error = None;
                    self.commit();
                }
                Err(e) => self.error = Some(e),
            },
            Err(e) => self.error = Some(e),
        }
    }

    fn remove_custom_pointer(&mut self) {
        pointer::remove(&self.dir);
        self.ptr_cache.set(None);
        self.ptr_ver = self.ptr_ver.wrapping_add(1);
        self.ptr_tex = None;
        self.settings.pointer = "cat".into();
        self.settings.dot = true;
        self.error = None;
        self.commit();
    }

    fn set_custom_hotspot(&mut self, hx: u32, hy: u32, persist: bool) {
        let Some(mut ptr) = self.ptr_cache.get().cloned() else { return };
        let hx = hx.min(ptr.w.saturating_sub(1));
        let hy = hy.min(ptr.h.saturating_sub(1));
        let moved = ptr.hot_x != hx || ptr.hot_y != hy;
        if moved {
            ptr.hot_x = hx;
            ptr.hot_y = hy;
            self.ptr_cache.set(Some(ptr));
            self.ptr_ver = self.ptr_ver.wrapping_add(1);
        }
        if persist {
            if let Err(e) = pointer::save_hotspot(&self.dir, hx, hy) {
                self.error = Some(e);
                return;
            }
            self.commit();
        }
    }

    fn remove_model(&mut self, id: &str) {
        if pack::is_builtin(id) || !pack::plain(id) { return; }
        if self.settings.model == id {
            self.settings.model = pack::BUILTIN.into();
            self.play("idle", false);
        }
        self.icons.remove(id);
        self.sheet_key = (String::new(), String::new());
        self.sheet_img = None;
        self.frame_key.0.clear();
        self.last_preview = None;
        self.commit();
        let dir = self.models_dir().join(id);
        let mut last_err = None;
        for attempt in 0..5 {
            match fs::remove_dir_all(&dir) {
                Ok(()) => { last_err = None; break; }
                Err(e) => {
                    last_err = Some(e);
                    if attempt < 4 { std::thread::sleep(Duration::from_millis(40)); }
                }
            }
        }
        if let Some(e) = last_err {
            self.error = Some(format!("Could not delete model: {e}"));
        }
        self.models = pack::list(&self.models_dir());
    }

    fn poll_icons(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.icon_rx {
            if let Ok(list) = rx.try_recv() {
                self.icon_rx = None;
                for (id, ci) in list {
                    if self.models.iter().any(|m| m.id == id) && !self.icons.contains_key(&id) {
                        let tex = ctx.load_texture(format!("icon-{id}"), ci, TextureOptions::LINEAR);
                        self.icons.insert(id, Some(tex));
                    }
                }
                unsafe { let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX); }
            }
        }
    }

    fn icon_tex(&mut self, ctx: &egui::Context, id: &str) -> Option<TextureHandle> {
        if let Some(t) = self.icons.get(id) { return t.clone(); }
        // While the background thread is decoding icons initially, wait a few ms instead of blocking the first frame
        if self.icon_rx.is_some() { return None; }
        let bytes = pack::builtin_icon(id).map(|b| b.to_vec()).or_else(|| fs::read(self.models_dir().join(id).join("icon.png")).ok());
        let tex = bytes
            .and_then(|b| ImageReader::new(Cursor::new(b)).with_guessed_format().ok())
            .and_then(|r| r.decode().ok())
            .map(|im| {
                let im = if im.width() > 96 || im.height() > 96 {
                    im.resize(96, 96, image::imageops::FilterType::Triangle)
                } else { im };
                let rgba = im.into_rgba8();
                let (w, h) = rgba.dimensions();
                ctx.load_texture(format!("icon-{id}"), ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba), TextureOptions::LINEAR)
            });
        self.icons.insert(id.into(), tex.clone());
        tex
    }

    fn update_preview(&mut self, ctx: &egui::Context, focused: bool) -> Duration {
        let dt = self.last_frame.elapsed().as_secs_f32().clamp(0.001, 0.05);
        self.last_frame = Instant::now();
        let (gpu_skin, frame_px, anchor, reach, has_clip, clip_looped, clip_ms) = {
            let m = self.current_model();
            let has = m.clips.contains_key(&self.clip);
            let c = if has { &m.clips[&self.clip] } else { &m.clips["idle"] };
            (m.gpu_skin_id(), m.frame, m.anchor, m.reach, has, c.looped, c.ms)
        };
        if !has_clip { self.clip = "idle".into(); self.clip_from = Instant::now(); }
        let age = self.clip_from.elapsed().as_millis() as u64;
        if self.clip != "idle" && age > if clip_looped { clip_ms.max(3000) } else { clip_ms + 200 } {
            self.clip = "idle".into();
            self.clip_from = Instant::now();
        }
        // Real-time GPU rendering path for 3D models (built-in + imported packs with `gpu_skin`)
        if let Some(skin) = gpu_skin {
            if let Some(gpu) = &mut self.gpu {
                let target = self.dir_idx as f32 * std::f32::consts::FRAC_PI_4;
                let diff = (target - self.preview_yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                let animating = self.clip != "idle" || diff.abs() >= 0.003;
                // Adaptive preview cadence: 60 FPS active, 24 FPS focused idle, 8 FPS unfocused idle
                let target_iv = Duration::from_millis(if animating { 16 } else if focused { 42 } else { 125 });
                if let Some(lp) = self.last_preview {
                    if self.preview_tex.is_some() && lp.elapsed() < target_iv {
                        return target_iv.saturating_sub(lp.elapsed()).max(Duration::from_millis(4));
                    }
                }
                self.last_preview = Some(Instant::now());
                if diff.abs() < 0.003 { self.preview_yaw = target; } else { self.preview_yaw += diff * (1.0 - (-dt / 0.075).exp()); }
                let clip_name = rig::ALL_CLIPS.into_iter().find(|&c| c == self.clip).unwrap_or("idle");
                let sp = rig::clip_spec(clip_name);
                let age = self.clip_from.elapsed().as_secs_f32() * 1000.0;
                let t = if sp.looped { (age % sp.ms as f32) / sp.ms as f32 } else { (age / sp.ms as f32).min(1.0) };
                let (pose3d, _) = self.blender.step_for(skin, clip_name, t, dt);
                let n = 256usize;
                let (rim_c, rim_on) = settings::rim_rgb(&self.settings.rim_color);
                gpu.set_appearance(settings::eye_rgb(&self.settings.eye_left), settings::eye_rgb(&self.settings.eye_right), rim_c, rim_on);
                gpu.render(&pose3d, self.preview_yaw, skin, sp.fx, t, &mut self.rt_buf, n, false);
                if !self.settings.pet_name.is_empty() && matches!(clip_name, "idle" | "sit") {
                    crate::rig_gl::draw_name_tag(&mut self.rt_buf, n, &self.settings.pet_name, false);
                }
                let eff_ptr = if self.settings.pointer == "custom" && !self.ptr_cache.has() { "cat" } else { self.settings.pointer.as_str() };
                if eff_ptr != "off" {
                    let k = n as f32 / frame_px as f32;
                    let cx = (anchor[0] as f32 + reach[0] * self.preview_yaw.sin()) * k;
                    let pk = (1.15 * self.settings.pointer_size as f32 / 100.0).min(1.50);
                    let custom_sp = if eff_ptr == "custom" { self.ptr_cache.scaled(pk, false) } else { None };
                    let pad_bot = custom_sp.map_or(14.0, |sp| (sp.h as f32 - sp.hot_y as f32).max(14.0));
                    let cy = ((anchor[1] as f32 + reach[1] * self.preview_yaw.cos()) * k).min(n as f32 - pad_bot);
                    crate::rig_gl::draw_pointer(&mut self.rt_buf, n, cx, cy, pk, eff_ptr, custom_sp, false);
                }
                let bytes = unsafe { std::slice::from_raw_parts(self.rt_buf.as_ptr().cast::<u8>(), n * n * 4) };
                let ci = ColorImage::from_rgba_premultiplied([n, n], bytes);
                match &mut self.preview_tex {
                    Some(tex) => tex.set(ci, TextureOptions::LINEAR),
                    None => self.preview_tex = Some(ctx.load_texture("preview", ci, TextureOptions::LINEAR)),
                }
                self.frame_key.0.clear();
                return target_iv;
            }
        }
        let m = self.current_model().clone();
        let c = &m.clips[&self.clip];
        let skey = (m.id.clone(), c.sheet.clone());
        if self.sheet_key != skey {
            self.sheet_key = skey;
            self.sheet_img = fs::read(self.models_dir().join(&m.id).join(&c.sheet)).ok()
                .and_then(|b| ImageReader::new(Cursor::new(b)).with_guessed_format().ok())
                .and_then(|r| r.decode().ok())
                .map(|im| im.into_rgba8());
            self.clip_from = Instant::now();
        }
        let age = self.clip_from.elapsed().as_millis() as u64;
        let idx = if c.looped { (age % c.ms * c.frames as u64 / c.ms) as u32 } else { (age * c.frames as u64 / c.ms).min(c.frames as u64 - 1) as u32 };
        let row = if m.directions == 8 { self.dir_idx } else { 0 };
        let eff_ptr = if self.settings.pointer == "custom" && !self.ptr_cache.has() { "cat" } else { self.settings.pointer.as_str() };
        let fkey = (m.id.clone(), self.clip.clone(), row, idx, eff_ptr.to_string(), self.settings.pointer_size, self.ptr_ver, self.settings.pet_name.clone());
        if self.frame_key != fkey {
            if let Some(sheet) = &self.sheet_img {
                let f = m.frame;
                let (x0, y0) = (idx * f, row as u32 * f);
                if x0 + f <= sheet.width() && y0 + f <= sheet.height() {
                    let sub = image::imageops::crop_imm(sheet, x0, y0, f, f).to_image();
                    let n = f as usize;
                    if self.rt_buf.len() < n * n { self.rt_buf.resize(n * n, 0); }
                    let buf = &mut self.rt_buf[..n * n];
                    for (i, p) in sub.pixels().enumerate() {
                        let [r, g, b, a] = p.0;
                        let pr = (r as u32 * a as u32 + 127) / 255;
                        let pg = (g as u32 * a as u32 + 127) / 255;
                        let pb = (b as u32 * a as u32 + 127) / 255;
                        buf[i] = u32::from_le_bytes([pr as u8, pg as u8, pb as u8, a]);
                    }
                    if !self.settings.pet_name.is_empty() && matches!(self.clip.as_str(), "idle" | "sit") {
                        crate::rig_gl::draw_name_tag(buf, n, &self.settings.pet_name, false);
                    }
                    if eff_ptr != "off" {
                        let yaw = if m.directions == 8 { row as f32 * std::f32::consts::FRAC_PI_4 } else { 0.0 };
                        let rx = if m.directions == 8 { m.reach[0] * yaw.sin() } else { 0.0 };
                        let ry = if m.directions == 8 { m.reach[1] * yaw.cos() } else { 0.0 };
                        let cx = m.anchor[0] as f32 + rx;
                        let pk = (n as f32 / 256.0 * 1.15 * self.settings.pointer_size as f32 / 100.0).clamp(0.45, 2.0);
                        let custom_sp = if eff_ptr == "custom" { self.ptr_cache.scaled(pk, false) } else { None };
                        let pad_bot = custom_sp.map_or(14.0, |sp| (sp.h as f32 - sp.hot_y as f32).max(14.0));
                        let cy = (m.anchor[1] as f32 + ry).min(n as f32 - pad_bot);
                        crate::rig_gl::draw_pointer(buf, n, cx, cy, pk, eff_ptr, custom_sp, false);
                    }
                    let bytes = unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), n * n * 4) };
                    let ci = ColorImage::from_rgba_premultiplied([n, n], bytes);
                    match &mut self.preview_tex {
                        Some(t) => t.set(ci, TextureOptions::LINEAR),
                        None => self.preview_tex = Some(ctx.load_texture("preview", ci, TextureOptions::LINEAR)),
                    }
                    self.frame_key = fkey;
                }
            }
        }
        Duration::from_millis((c.ms / c.frames as u64).clamp(16, 60))
    }
}

impl Drop for AppUi {
    fn drop(&mut self) {
        if self.pet_name_dirty { self.commit(); }
        sound::stop();
    }
}

impl eframe::App for AppUi {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_external();
        self.poll_icons(ctx);
        self.poll_update();
        // Pause GPU preview rendering when the window is minimized or completely occluded (~0% CPU/GPU),
        // while still laying out UI panels so taskbar thumbnails / Alt-Tab never flash blank and updates still finish!
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(false));
        let visible = if ctx.input(|i| i.viewport().minimized == Some(true)) {
            false
        } else if focused {
            self.vis_cache = (Some(Instant::now()), true);
            true
        } else if self.vis_cache.0.is_none_or(|t| t.elapsed() >= Duration::from_millis(250)) {
            let v = settings_window_visible(ctx, &mut self.self_hwnd);
            self.vis_cache = (Some(Instant::now()), v);
            v
        } else {
            self.vis_cache.1
        };
        let pred = Duration::try_from_secs_f32(ctx.input(|i| i.predicted_dt)).unwrap_or_default();
        if visible {
            let wait = self.update_preview(ctx, focused);
            // egui 0.31 subtracts `predicted_dt` (~16.67ms) inside `request_repaint_after`,
            // which otherwise turns <=16ms waits into Duration::ZERO (ControlFlow::Poll 100%-core CPU spin).
            ctx.request_repaint_after(wait + pred);
        } else {
            ctx.request_repaint_after(Duration::from_millis(500) + pred);
        }

        // Drag-and-drop into the window: .cur / .ani imports as a custom pointer; other formats import as a model
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if let Some(p) = dropped.first() {
            if pointer::is_cursor_ext(p) { self.import_pointer_path(p); } else { self.import_path(p); }
        }
        let hovering_file = ctx.input(|i| !i.raw.hovered_files.is_empty());

        if self.confirm_del.as_ref().is_some_and(|(_, t)| t.elapsed() > Duration::from_secs(3)) {
            self.confirm_del = None;
        }

        let m = self.current_model().clone();
        let mname = m.name.clone();

        // ---- Left column: preview stage ----
        egui::SidePanel::left("stage")
            .resizable(false)
            .exact_width(326.0)
            .frame(egui::Frame::new().fill(PAGE).stroke(Stroke::new(1.0_f32, CARD_LINE)).inner_margin(egui::Margin::symmetric(20, 18)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let on = self.settings.enabled;
                    let (dr, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                    ui.painter().circle_filled(dr.center(), 4.2, if on { LIVE } else { TRACK_OFF });
                    ui.label(RichText::new("Pawsor").font(f_bold(15.5)).color(INK));
                    egui::Frame::new().fill(CARD).stroke(Stroke::new(1.0_f32, CARD_LINE)).corner_radius(CornerRadius::same(7))
                        .inner_margin(egui::Margin::symmetric(5, 1))
                        .show(ui, |ui| {
                            ui.label(RichText::new(format!("v{}", env!("CARGO_PKG_VERSION"))).font(f_semi(10.5)).color(SOFT));
                        });
                    ui.label(RichText::new(if on { "· On" } else { "· Off" }).font(f_reg(12.0)).color(SOFT));
                });
                ui.add_space(16.0);
                ui.vertical_centered(|ui| {
                    // Clean white studio-style rounded preview pedestal
                    egui::Frame::new().fill(CARD).stroke(Stroke::new(1.0_f32, CARD_LINE)).corner_radius(CornerRadius::same(22))
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            let side = 236.0;
                            let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
                            if let Some(tex) = &self.preview_tex {
                                ui.painter().image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                            }
                        });

                    if m.directions == 8 {
                        ui.add_space(10.0);
                        ui.allocate_ui(Vec2::new(158.0, 30.0), |ui| {
                            egui::Frame::new().fill(CARD).stroke(Stroke::new(1.0_f32, CARD_LINE)).corner_radius(CornerRadius::same(15))
                                .inner_margin(egui::Margin::symmetric(8, 3))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        ui.set_height(22.0);
                                        if ui.add_sized([22.0, 22.0], egui::Button::new(RichText::new("‹").font(f_bold(15.0)).color(INK)).frame(false)).clicked() {
                                            self.dir_idx = (self.dir_idx + 7) % 8;
                                        }
                                        ui.add_sized([86.0, 22.0], egui::Label::new(RichText::new(DIRS[self.dir_idx]).font(f_semi(12.5)).color(INK)));
                                        if ui.add_sized([22.0, 22.0], egui::Button::new(RichText::new("›").font(f_bold(15.0)).color(INK)).frame(false)).clicked() {
                                            self.dir_idx = (self.dir_idx + 1) % 8;
                                        }
                                    });
                                });
                        });
                    }

                    ui.add_space(12.0);
                    let title_sz = if mname.chars().count() > 16 { 20.0 } else { 25.0 };
                    ui.add(egui::Label::new(RichText::new(&mname).font(f_bold(title_sz)).color(INK)).wrap());
                    ui.add_space(10.0);

                    let on = self.settings.enabled;
                    let (short_m, _) = fit_text(ui, &mname, f_semi(14.5), 116.0);
                    let label = if on {
                        "Restore default arrow".into()
                    } else {
                        format!("Use {short_m} as cursor")
                    };
                    let btn = egui::Button::new(RichText::new(label).font(f_semi(14.2)).color(if on { INK } else { EYE }))
                        .fill(if on { CARD } else { INK })
                        .stroke(Stroke::new(1.5_f32, INK))
                        .corner_radius(CornerRadius::same(22))
                        .min_size(Vec2::new(236.0, 42.0));
                    if ui.add(btn).clicked() {
                        self.settings.enabled = !self.settings.enabled;
                        self.commit();
                    }

                    ui.add_space(10.0);
                    let hk = if self.hotkey_ok {
                        "Press Ctrl + Alt + M anywhere to toggle"
                    } else {
                        "Ctrl + Alt + M is used by another app — toggle here or from the system tray"
                    };
                    ui.label(RichText::new(hk).font(f_reg(12.0)).color(SOFT));
                });
            });

        // ---- Right column: pinned update bar + models, settings, actions ----
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(SHEET).inner_margin(egui::Margin::symmetric(28, 20)))
            .show(ctx, |ui| {
                // Version & Update status bar pinned at the top above the Models section
                let mut start_dl: Option<crate::updater::ReleaseInfo> = None;
                let mut want_check = false;
                let (bar_fill, bar_stroke) = match &self.upd_state {
                    UpdateState::Available(_) => (Color32::from_rgb(0xef, 0xf8, 0xe8), Stroke::new(1.3_f32, Color32::from_rgb(0x6d, 0xbc, 0x47))),
                    UpdateState::Downloading(_) => (Color32::from_rgb(0xef, 0xf6, 0xff), Stroke::new(1.3_f32, Color32::from_rgb(0x6c, 0xa6, 0xeb))),
                    UpdateState::InstallErr(_, _) => (Color32::from_rgb(0xff, 0xf4, 0xf2), Stroke::new(1.3_f32, YARN)),
                    _ => (CARD, Stroke::new(1.0_f32, CARD_LINE)),
                };
                egui::Frame::new()
                    .fill(bar_fill)
                    .stroke(bar_stroke)
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(egui::Margin::symmetric(14, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            match &self.upd_state {
                                UpdateState::Available(rel) => {
                                    let msg = format!("★ New version {} available! (current v{})", rel.tag, env!("CARGO_PKG_VERSION"));
                                    ui.label(RichText::new(msg).font(f_semi(12.8)).color(INK));
                                }
                                UpdateState::Downloading(rel) => {
                                    let msg = format!("Downloading {} & installing... Pawsor will restart.", rel.tag);
                                    ui.label(RichText::new(msg).font(f_semi(12.5)).color(INK));
                                }
                                UpdateState::InstallErr(_, err) => {
                                    ui.label(RichText::new(err).font(f_semi(12.0)).color(YARN));
                                }
                                _ => {
                                    ui.label(RichText::new(format!("Pawsor v{}", env!("CARGO_PKG_VERSION"))).font(f_semi(12.5)).color(INK));
                                    match &self.upd_state {
                                        UpdateState::Checking => { ui.label(RichText::new("· Checking for updates...").font(f_reg(12.0)).color(SOFT)); }
                                        UpdateState::UpToDate => { ui.label(RichText::new("· Up to date").font(f_semi(12.0)).color(LIVE)); }
                                        UpdateState::Err => { ui.label(RichText::new("· Check failed").font(f_reg(12.0)).color(SOFT)); }
                                        _ => {}
                                    }
                                }
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                match &self.upd_state {
                                    UpdateState::Available(rel) => {
                                        let rel = rel.clone();
                                        let dl = egui::Button::new(RichText::new("Update now").font(f_semi(12.0)).color(EYE))
                                            .fill(INK).stroke(Stroke::new(1.0_f32, INK)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 24.0));
                                        if ui.add(dl).clicked() { start_dl = Some(rel); }
                                    }
                                    UpdateState::Downloading(_) => {
                                        let busy = egui::Button::new(RichText::new("Updating...").font(f_semi(11.8)).color(SOFT))
                                            .fill(PILL_BG).stroke(Stroke::new(1.0_f32, CARD_LINE)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 24.0));
                                        ui.add_enabled(false, busy);
                                    }
                                    UpdateState::InstallErr(rel, _) => {
                                        let rel = rel.clone();
                                        let gh = egui::Button::new(RichText::new("GitHub").font(f_semi(11.8)).color(INK))
                                            .fill(CARD).stroke(Stroke::new(1.0_f32, CARD_LINE)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 24.0));
                                        if ui.add(gh).clicked() { open_url("https://github.com/John1z212/Pawsor/releases/latest"); }
                                        let retry = egui::Button::new(RichText::new("Retry").font(f_semi(11.8)).color(EYE))
                                            .fill(INK).stroke(Stroke::new(1.0_f32, INK)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 24.0));
                                        if ui.add(retry).clicked() { start_dl = Some(rel); }
                                    }
                                    _ => {
                                        let bug_btn = egui::Button::new(RichText::new("Report issue").font(f_semi(11.8)).color(SOFT))
                                            .fill(CARD).stroke(Stroke::new(1.0_f32, CARD_LINE)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 24.0));
                                        if ui.add(bug_btn).clicked() { open_url("https://github.com/John1z212/Pawsor/issues/new"); }
                                        let chk_btn = egui::Button::new(RichText::new("Check updates").font(f_semi(11.8)).color(INK))
                                            .fill(PILL_BG).stroke(Stroke::new(1.0_f32, CARD_LINE)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 24.0));
                                        if ui.add(chk_btn).clicked() && !matches!(self.upd_state, UpdateState::Checking) { want_check = true; }
                                    }
                                }
                            });
                        });
                    });
                if let Some(rel) = start_dl { self.start_update_download(rel); }
                if want_check {
                    self.upd_state = UpdateState::Checking;
                    self.upd_auto = false;
                    let (tx, rx) = std::sync::mpsc::channel();
                    self.upd_rx = Some(rx);
                    std::thread::spawn(move || { let _ = tx.send(crate::updater::fetch_latest_release()); });
                }
                ui.add_space(14.0);

                // Lock outer page scroll while pointer is inside the Models box so scrolling the
                // 5-column model grid never pulls or fights the outer Settings page!
                let ptr_pos = ctx.input(|i| i.pointer.hover_pos().or_else(|| i.pointer.interact_pos()));
                let ptr_in_models = ptr_pos.is_some_and(|p| self.models_zone_rect.expand2(Vec2::new(6.0, 2.0)).contains(p));
                egui::ScrollArea::vertical()
                    .id_salt("settings_page_scroll")
                    .enable_scrolling(!ptr_in_models)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {

                    if let Some(err) = &self.error {
                        egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(2.0_f32, YARN)).corner_radius(CornerRadius::same(8))
                            .inner_margin(egui::Margin::symmetric(14, 10))
                            .show(ui, |ui| { ui.label(RichText::new(err).size(14.0).strong().color(YARN)); });
                        ui.add_space(18.0);
                    }

                    // --- Models (5-column vertical-scrolling grid so browsing 28+ models is effortless) ---
                    let mut pick_model = None;
                    let mut del_model = None;
                    let mut want_add = false;
                    let ids: Vec<(String, String)> = self.models.iter().map(|p| (p.id.clone(), p.name.clone())).collect();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Models").font(f_bold(16.5)).color(INK));
                        egui::Frame::new()
                            .fill(PILL_BG)
                            .stroke(Stroke::new(1.0_f32, CARD_LINE))
                            .corner_radius(CornerRadius::same(9))
                            .inner_margin(egui::Margin::symmetric(7, 2))
                            .show(ui, |ui| {
                                ui.label(RichText::new(format!("{}", ids.len())).font(f_semi(11.5)).color(SOFT));
                            });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let add_btn = egui::Button::new(RichText::new("+ Add model").font(f_semi(12.0)).color(INK))
                                .fill(if hovering_file { EYE } else { CARD })
                                .stroke(Stroke::new(1.0_f32, CARD_LINE))
                                .corner_radius(CornerRadius::same(11))
                                .min_size(Vec2::new(0.0, 26.0));
                            if ui.add(add_btn).clicked() { want_add = true; }
                        });
                    });
                    ui.add_space(8.0);
                    let zone_stroke = if ptr_in_models {
                        Stroke::new(1.2_f32, Color32::from_rgb(0xbd, 0xc7, 0xd4))
                    } else {
                        Stroke::new(1.0_f32, CARD_LINE)
                    };
                    let outer_clip = ui.clip_rect();
                    let zone_resp = egui::Frame::new()
                        .fill(Color32::from_rgb(0xf4, 0xf6, 0xf9))
                        .stroke(zone_stroke)
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            let avail_w = ui.available_width();
                            let gap = 8.0_f32;
                            let cols = if avail_w >= 460.0 { 5 } else if avail_w >= 360.0 { 4 } else { 3 };
                            let scroll_pad = 16.0_f32;
                            let card_w = ((avail_w - scroll_pad - gap * (cols as f32 - 1.0)) / cols as f32).floor().clamp(82.0, 120.0);
                            let card_h = 104.0_f32;
                            egui::ScrollArea::vertical()
                                .id_salt("models_vgrid")
                                .max_height(328.0)
                                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                                    for row in ids.chunks(cols) {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = gap;
                                            for (id, name) in row {
                                                let active = self.settings.model == *id;
                                                let tex = self.icon_tex(ctx, id);
                                                ui.vertical(|ui| {
                                                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::click());
                                                    let tint = match id.as_str() {
                                                        "gau" => Color32::from_rgb(0xef, 0xf5, 0xf0),
                                                        "cam" => Color32::from_rgb(0xfd, 0xf4, 0xeb),
                                                        "tom" => Color32::from_rgb(0xee, 0xf3, 0xfa),
                                                        "draco" => Color32::from_rgb(0xeb, 0xf6, 0xed),
                                                        "capybara" => Color32::from_rgb(0xfd, 0xf3, 0xe7),
                                                        "corgi" => Color32::from_rgb(0xfd, 0xf5, 0xe6),
                                                        "bunny" => Color32::from_rgb(0xfc, 0xf1, 0xf3),
                                                        "redpanda" => Color32::from_rgb(0xfd, 0xf0, 0xe8),
                                                        "axolotl" => Color32::from_rgb(0xfd, 0xee, 0xf5),
                                                        "gojo" => Color32::from_rgb(0xef, 0xf2, 0xfb),
                                                        "cinna" => Color32::from_rgb(0xea, 0xf4, 0xfd),
                                                        "pompompurin" => Color32::from_rgb(0xfe, 0xf7, 0xe4),
                                                        "kuromi" => Color32::from_rgb(0xf4, 0xee, 0xfa),
                                                        "hamster" => Color32::from_rgb(0xfd, 0xf4, 0xe7),
                                                        "frog" => Color32::from_rgb(0xec, 0xf7, 0xec),
                                                        "octopus" => Color32::from_rgb(0xfd, 0xee, 0xf5),
                                                        "seal" => Color32::from_rgb(0xec, 0xf5, 0xfc),
                                                        "dragon" => Color32::from_rgb(0xee, 0xed, 0xf8),
                                                        "shiba" => Color32::from_rgb(0xfe, 0xf3, 0xe5),
                                                        "duck" => Color32::from_rgb(0xfe, 0xf9, 0xe4),
                                                        "oiia" => Color32::from_rgb(0xf0, 0xf0, 0xf8),
                                                        "bananacat" => Color32::from_rgb(0xff, 0xfa, 0xe2),
                                                        "bongocat" => Color32::from_rgb(0xf5, 0xf5, 0xf8),
                                                        "popcat" => Color32::from_rgb(0xfb, 0xf4, 0xeb),
                                                        "nyancat" => Color32::from_rgb(0xfd, 0xee, 0xf7),
                                                        "sus" => Color32::from_rgb(0xfd, 0xec, 0xee),
                                                        "goose" => Color32::from_rgb(0xf2, 0xf7, 0xfb),
                                                        "sharkpup" => Color32::from_rgb(0xeb, 0xf3, 0xfa),
                                                        "chiikawa" => Color32::from_rgb(0xff, 0xf3, 0xf6),
                                                        "jellyfish" => Color32::from_rgb(0xf6, 0xee, 0xfd),
                                                        _ => CARD,
                                                    };
                                                    let stroke = if active { Stroke::new(1.8_f32, INK) } else if resp.hovered() { Stroke::new(1.2_f32, SOFT) } else { Stroke::new(1.0_f32, CARD_LINE) };
                                                    ui.painter().rect(rect, CornerRadius::same(13), tint, stroke, StrokeKind::Inside);
                                                    if active {
                                                        ui.painter().circle_filled(Pos2::new(rect.right() - 10.0, rect.top() + 10.0), 3.6, LIVE);
                                                    }
                                                    if let Some(t) = tex {
                                                        let ir = Rect::from_center_size(Pos2::new(rect.center().x, rect.top() + 41.0), Vec2::splat(60.0));
                                                        ui.painter().image(t.id(), ir, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                                                    }
                                                    let (short_name, clipped) = fit_text(ui, name, f_semi(11.8), rect.width() - 10.0);
                                                    ui.painter().with_clip_rect(rect.shrink2(Vec2::new(4.0, 2.0))).text(
                                                        Pos2::new(rect.center().x, rect.bottom() - 15.0),
                                                        egui::Align2::CENTER_CENTER,
                                                        &short_name,
                                                        f_semi(11.8),
                                                        INK,
                                                    );
                                                    let resp = if clipped { resp.on_hover_text(name) } else { resp };
                                                    if resp.clicked() { pick_model = Some(id.clone()); }

                                                    if !pack::is_builtin(id) {
                                                        let sure = self.confirm_del.as_ref().is_some_and(|(d, _)| d == id);
                                                        let txt = if sure {
                                                            RichText::new("Confirm?").size(12.0).strong().color(YARN)
                                                        } else {
                                                            RichText::new("Delete").size(12.0).color(SOFT).underline()
                                                        };
                                                        ui.allocate_ui_with_layout(Vec2::new(card_w, 19.0), egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                                                            if ui.add(egui::Button::new(txt).frame(false)).clicked() {
                                                                if sure { del_model = Some(id.clone()); } else { self.confirm_del = Some((id.clone(), Instant::now())); }
                                                            }
                                                        });
                                                    }
                                                });
                                            }
                                        });
                                    }
                                });
                        });
                    // Swallow any leftover wheel/overscroll delta inside the Models box on the exact same frame
                    // (zero-frame lag) so reaching top/bottom of the model grid NEVER pulls the outer Settings UI!
                    let visible_zone = zone_resp.response.rect.intersect(outer_clip);
                    self.models_zone_rect = visible_zone;
                    if ctx.input(|i| i.pointer.hover_pos().or_else(|| i.pointer.interact_pos()))
                        .is_some_and(|p| visible_zone.expand2(Vec2::new(6.0, 2.0)).contains(p))
                    {
                        ctx.input_mut(|i| {
                            i.smooth_scroll_delta = Vec2::ZERO;
                            i.raw_scroll_delta = Vec2::ZERO;
                        });
                    }
                    if let Some(id) = pick_model {
                        self.settings.model = id;
                        self.frame_key.0.clear();
                        self.play("idle", false);
                        self.last_preview = None;
                        self.commit();
                        ctx.request_repaint();
                    }
                    if let Some(id) = del_model { self.confirm_del = None; self.remove_model(&id); }
                    if want_add { if let Some(p) = pick_file(self.self_hwnd) { self.import_path(&p); } }

                    ui.add_space(6.0);
                    ui.label(RichText::new("Supports .zip packs, or a single .png, .webp, .gif image. You can also drag and drop a file here.").font(f_reg(12.2)).color(SOFT));
                    ui.add_space(20.0);

                    // --- Settings (grouped into clean Fluent cards) ---
                    ui.label(RichText::new("Settings").font(f_bold(16.5)).color(INK));
                    ui.add_space(8.0);
                    let mut changed = false;

                    // Card 1: Size & Sound
                    section_card(ui, |ui| {
                        setting_row(ui, "Pet size", false, |ui| {
                            ui.spacing_mut().slider_width = 160.0;
                            let r = ui.add(egui::Slider::new(&mut self.settings.size, 80..=288).step_by(8.0).show_value(false));
                            ui.add_sized([48.0, 20.0], egui::Label::new(RichText::new(format!("{} px", self.settings.size)).font(f_semi(12.5)).color(SOFT)));
                            if r.drag_stopped() || (r.changed() && !r.dragged()) { changed = true; }
                        });
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            for preset in [80u32, 112, 144, 192] {
                                let sel = self.settings.size == preset;
                                let b = egui::Button::new(RichText::new(format!("{preset} px")).font(f_semi(11.5)).color(if sel { EYE } else { SOFT }))
                                    .fill(if sel { INK } else { PILL_BG })
                                    .stroke(Stroke::new(1.0_f32, if sel { INK } else { CARD_LINE }))
                                    .corner_radius(CornerRadius::same(11))
                                    .min_size(Vec2::new(50.0, 22.0));
                                if ui.add(b).clicked() && !sel { self.settings.size = preset; changed = true; }
                            }
                        });
                        ui.add_space(8.0);
                        card_divider(ui);
                        setting_row(ui, "Sound effects", true, |ui| { if pill_toggle(ui, &mut self.settings.sound) { changed = true; } });
                        setting_row(ui, "Sound volume", false, |ui| {
                            ui.spacing_mut().slider_width = 160.0;
                            let r = ui.add(egui::Slider::new(&mut self.settings.volume, 0..=100).step_by(5.0).show_value(false));
                            ui.add_sized([48.0, 20.0], egui::Label::new(RichText::new(format!("{}%", self.settings.volume)).font(f_semi(12.5)).color(SOFT)));
                            if r.drag_stopped() || (r.changed() && !r.dragged()) { changed = true; }
                        });
                    });

                    ui.add_space(10.0);

                    // Card 2: Click pointer
                    let mut pick_custom_ptr = false;
                    let mut remove_custom_ptr = false;
                    let mut new_hotspot: Option<(u32, u32, bool)> = None;
                    section_card(ui, |ui| {
                        ui.label(RichText::new("Click pointer style").font(f_semi(13.5)).color(INK));
                        ui.add_space(7.0);
                        let ptrs: [(&str, &str); 9] = [
                            ("cat", "Cat arrow"),
                            ("laser", "Laser dot"),
                            ("star", "Sparkle"),
                            ("paw", "Pink paw"),
                            ("cross", "Crosshair"),
                            ("ring", "Ring pin"),
                            ("dot", "Dot"),
                            ("custom", "Add more pointer"),
                            ("off", "Off"),
                        ];
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                            for (id, label) in ptrs {
                                let sel = self.settings.pointer == id;
                                let btn = egui::Button::new(RichText::new(label).font(f_semi(12.0)).color(if sel { EYE } else { INK }))
                                    .fill(if sel { INK } else { PILL_BG })
                                    .stroke(Stroke::new(1.0_f32, if sel { INK } else { CARD_LINE }))
                                    .corner_radius(CornerRadius::same(12))
                                    .min_size(Vec2::new(0.0, 25.0));
                                if ui.add(btn).clicked() {
                                    if id == "custom" && !self.ptr_cache.has() {
                                        pick_custom_ptr = true;
                                    } else if !sel {
                                        self.settings.pointer = id.into();
                                        self.settings.dot = id != "off";
                                        changed = true;
                                    }
                                }
                            }
                        });
                        if self.settings.pointer == "custom" {
                            if let Some(cp) = self.ptr_cache.get().cloned() {
                                if self.ptr_tex_ver != self.ptr_ver || self.ptr_tex.is_none() {
                                    let ci = ColorImage::from_rgba_unmultiplied([cp.w as usize, cp.h as usize], &cp.rgba);
                                    match &mut self.ptr_tex {
                                        Some(t) => t.set(ci, TextureOptions::NEAREST),
                                        None => self.ptr_tex = Some(ctx.load_texture("custom-ptr", ci, TextureOptions::NEAREST)),
                                    }
                                    self.ptr_tex_ver = self.ptr_ver;
                                }
                                ui.add_space(10.0);
                                card_divider(ui);
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 12.0;
                                    // Magnified preview box with interactive hotspot picker
                                    let box_sz = 96.0_f32;
                                    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(box_sz), Sense::click_and_drag());
                                    ui.painter().rect(rect, CornerRadius::same(10), PILL_BG, Stroke::new(1.0_f32, CARD_LINE), StrokeKind::Inside);
                                    let pad = 6.0_f32;
                                    let inner = rect.shrink(pad);
                                    let scale = (inner.width() / cp.w as f32).min(inner.height() / cp.h as f32);
                                    let dw = cp.w as f32 * scale;
                                    let dh = cp.h as f32 * scale;
                                    let img_rect = Rect::from_center_size(inner.center(), Vec2::new(dw, dh));
                                    if let Some(tex) = &self.ptr_tex {
                                        ui.painter().image(tex.id(), img_rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                                    }
                                    // Small crosshair showing the current hotspot
                                    let hx_px = img_rect.left() + (cp.hot_x as f32 + 0.5) * scale;
                                    let hy_px = img_rect.top() + (cp.hot_y as f32 + 0.5) * scale;
                                    let hc = Pos2::new(hx_px, hy_px);
                                    ui.painter().line_segment([Pos2::new(hc.x - 6.0, hc.y), Pos2::new(hc.x + 6.0, hc.y)], Stroke::new(2.6_f32, Color32::WHITE));
                                    ui.painter().line_segment([Pos2::new(hc.x, hc.y - 6.0), Pos2::new(hc.x, hc.y + 6.0)], Stroke::new(2.6_f32, Color32::WHITE));
                                    ui.painter().line_segment([Pos2::new(hc.x - 5.0, hc.y), Pos2::new(hc.x + 5.0, hc.y)], Stroke::new(1.4_f32, YARN));
                                    ui.painter().line_segment([Pos2::new(hc.x, hc.y - 5.0), Pos2::new(hc.x, hc.y + 5.0)], Stroke::new(1.4_f32, YARN));
                                    if (resp.clicked() || resp.dragged() || resp.drag_stopped()) && img_rect.width() > 0.0 && img_rect.height() > 0.0 {
                                        let persist = resp.clicked() || resp.drag_stopped();
                                        if let Some(pos) = resp.interact_pointer_pos() {
                                            let nx = (((pos.x - img_rect.left()) / scale).floor() as i32).clamp(0, cp.w as i32 - 1) as u32;
                                            let ny = (((pos.y - img_rect.top()) / scale).floor() as i32).clamp(0, cp.h as i32 - 1) as u32;
                                            new_hotspot = Some((nx, ny, persist));
                                        } else if persist {
                                            new_hotspot = Some((cp.hot_x, cp.hot_y, true));
                                        }
                                    }

                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 6.0;
                                        ui.label(RichText::new("Click image to move hotspot").font(f_semi(12.2)).color(INK));
                                        ui.label(RichText::new("Animated files (.ani, .gif, .webp) use the first frame only.").font(f_reg(11.3)).color(SOFT));
                                        ui.add_space(2.0);
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            let chg = egui::Button::new(RichText::new("Change image").font(f_semi(12.0)).color(INK))
                                                .fill(PILL_BG).stroke(Stroke::new(1.0_f32, CARD_LINE)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 26.0));
                                            if ui.add(chg).clicked() { pick_custom_ptr = true; }
                                            let del = egui::Button::new(RichText::new("Remove").font(f_semi(12.0)).color(YARN))
                                                .fill(CARD).stroke(Stroke::new(1.0_f32, CARD_LINE)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 26.0));
                                            if ui.add(del).clicked() { remove_custom_ptr = true; }
                                        });
                                    });
                                });
                            }
                        }
                        if self.settings.pointer != "off" {
                            ui.add_space(8.0);
                            card_divider(ui);
                            setting_row(ui, "Pointer size", false, |ui| {
                                ui.spacing_mut().slider_width = 160.0;
                                let r = ui.add(egui::Slider::new(&mut self.settings.pointer_size, 50..=150).step_by(5.0).show_value(false));
                                ui.add_sized([48.0, 20.0], egui::Label::new(RichText::new(format!("{}%", self.settings.pointer_size)).font(f_semi(12.5)).color(SOFT)));
                                if r.drag_stopped() || (r.changed() && !r.dragged()) { changed = true; }
                            });
                        }
                    });
                    if let Some((hx, hy, persist)) = new_hotspot { self.set_custom_hotspot(hx, hy, persist); }
                    if pick_custom_ptr {
                        if let Some(p) = pick_pointer_file(self.self_hwnd) { self.import_pointer_path(&p); }
                    }
                    if remove_custom_ptr { self.remove_custom_pointer(); }

                    ui.add_space(10.0);

                    // Card 3: Personalization (Pet name, left/right eye colors, sticker outline)
                    section_card(ui, |ui| {
                        setting_row(ui, "Pet name tag (shown when resting)", true, |ui| {
                            let resp = ui.add(egui::TextEdit::singleline(&mut self.settings.pet_name)
                                .desired_width(148.0)
                                .char_limit(14)
                                .hint_text("e.g. Mochi, Draco..."));
                            self.pet_name_focused = resp.has_focus();
                            if resp.changed() { self.pet_name_dirty = true; }
                            if resp.lost_focus() || (resp.changed() && self.settings.pet_name.is_empty()) {
                                changed = true;
                            }
                        });
                        if m.gpu_skin_id().is_some() {
                            let eye_opts: [(&str, Color32); 7] = [
                                ("default", Color32::from_rgb(0x9a, 0xa0, 0xaa)),
                                ("green", Color32::from_rgb(0xa6, 0xeb, 0x7a)),
                                ("amber", Color32::from_rgb(0xfa, 0xcc, 0x47)),
                                ("blue", Color32::from_rgb(0x61, 0xc7, 0xfa)),
                                ("violet", Color32::from_rgb(0xc2, 0x85, 0xfa)),
                                ("pink", Color32::from_rgb(0xfa, 0x8f, 0xbd)),
                                ("ruby", Color32::from_rgb(0xf2, 0x4d, 0x57)),
                            ];
                            for (is_left, label) in [(true, "Left eye color"), (false, "Right eye color")] {
                                setting_row(ui, label, true, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 5.0;
                                        let cur = if is_left { &mut self.settings.eye_left } else { &mut self.settings.eye_right };
                                        for (id, col) in eye_opts {
                                            let sel = cur.as_str() == id;
                                            let (r, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                                            ui.painter().circle_filled(r.center(), if sel { 8.5 } else { 7.5 }, col);
                                            if id == "default" {
                                                ui.painter().line_segment([r.center() + Vec2::new(-4.5, 4.5), r.center() + Vec2::new(4.5, -4.5)], Stroke::new(1.5_f32, Color32::WHITE));
                                            }
                                            if sel {
                                                ui.painter().circle_stroke(r.center(), 9.5, Stroke::new(1.8_f32, INK));
                                            }
                                            if resp.clicked() && !sel {
                                                *cur = id.into();
                                                changed = true;
                                            }
                                        }
                                    });
                                });
                            }
                            let rim_opts: [(&str, &str); 6] = [
                                ("white", "White"),
                                ("cream", "Cream"),
                                ("pink", "Pink"),
                                ("mint", "Mint"),
                                ("dark", "Dark"),
                                ("off", "None"),
                            ];
                            setting_row(ui, "Sticker outline", false, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 5.0;
                                    for (id, label) in rim_opts {
                                        let sel = self.settings.rim_color == id;
                                        let b = egui::Button::new(RichText::new(label).font(f_semi(11.5)).color(if sel { EYE } else { INK }))
                                            .fill(if sel { INK } else { PILL_BG })
                                            .stroke(Stroke::new(1.0_f32, if sel { INK } else { CARD_LINE }))
                                            .corner_radius(CornerRadius::same(10))
                                            .min_size(Vec2::new(0.0, 22.0));
                                        if ui.add(b).clicked() && !sel { self.settings.rim_color = id.into(); changed = true; }
                                    }
                                });
                            });
                        }
                    });

                    ui.add_space(10.0);

                    // Card 4: Behavior & System
                    section_card(ui, |ui| {
                        setting_row(ui, "Free chase mode (pet runs after cursor)", true, |ui| { if pill_toggle(ui, &mut self.settings.chase) { changed = true; } });
                        if self.settings.chase {
                            setting_row(ui, "Chase speed", true, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    for (val, label) in [(1u32, "Slow"), (2, "Normal"), (3, "Fast")] {
                                        let sel = self.settings.chase_speed == val;
                                        let b = egui::Button::new(RichText::new(label).font(f_semi(11.5)).color(if sel { EYE } else { INK }))
                                            .fill(if sel { INK } else { PILL_BG })
                                            .stroke(Stroke::new(1.0_f32, if sel { INK } else { CARD_LINE }))
                                            .corner_radius(CornerRadius::same(10))
                                            .min_size(Vec2::new(48.0, 22.0));
                                        if ui.add(b).clicked() && !sel { self.settings.chase_speed = val; changed = true; }
                                    }
                                });
                            });
                        }
                        setting_row(ui, "Show system cursor for text & resize", true, |ui| { if pill_toggle(ui, &mut self.settings.keep_shapes) { changed = true; } });
                        setting_row(ui, "Auto-hide pet in fullscreen apps", true, |ui| { if pill_toggle(ui, &mut self.settings.pause_fullscreen) { changed = true; } });
                        setting_row(ui, "Launch on Windows startup", false, |ui| { if pill_toggle(ui, &mut self.settings.autostart) { changed = true; } });
                    });
                    if changed { self.commit(); }

                    ui.add_space(20.0);

                    // --- Actions ---
                    ui.label(RichText::new("Actions").font(f_bold(16.5)).color(INK));
                    ui.label(RichText::new("Click any action to preview.").font(f_reg(12.2)).color(SOFT));
                    ui.add_space(8.0);
                    let avail: Vec<_> = MOVES.iter().filter(|(k, _, _)| m.clips.contains_key(*k)).collect();
                    let mut clicked_move = None;
                    let cols = ((ui.available_width() / 190.0) as usize).clamp(2, 3);
                    let col_w = (ui.available_width() - 8.0 * (cols - 1) as f32) / cols as f32;
                    egui::Grid::new("moves_grid").num_columns(cols).spacing([8.0, 8.0]).show(ui, |ui| {
                        for (i, &&(key, when, what)) in avail.iter().enumerate() {
                            let active = self.clip == key && key != "idle";
                            let (rect, resp) = ui.allocate_exact_size(Vec2::new(col_w, 48.0), Sense::click());
                            let bg = if active { EYE } else if resp.hovered() { PILL_BG } else { CARD };
                            let st = if active { Stroke::new(1.5_f32, INK) } else { Stroke::new(1.0_f32, CARD_LINE) };
                            ui.painter().rect(rect, CornerRadius::same(10), bg, st, StrokeKind::Inside);
                            let cp = ui.painter().with_clip_rect(rect.shrink2(Vec2::new(6.0, 2.0)));
                            cp.text(Pos2::new(rect.left() + 10.0, rect.top() + 16.0), egui::Align2::LEFT_CENTER, when, f_semi(12.8), INK);
                            cp.text(Pos2::new(rect.left() + 10.0, rect.top() + 34.0), egui::Align2::LEFT_CENTER, what, f_reg(11.5), SOFT);
                            if resp.clicked() { clicked_move = Some(key); }
                            if (i + 1) % cols == 0 { ui.end_row(); }
                        }
                    });
                    if let Some(k) = clicked_move { self.play(k, true); }
                    ui.add_space(20.0);
                });
            });

        if hovering_file {
            let sr = ctx.screen_rect();
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("drop_overlay")));
            p.rect_filled(sr, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0xbf, 0xe5, 0x9e, 180));
            p.text(sr.center(), egui::Align2::CENTER_CENTER, "Drop .zip / .png / .webp / .gif to add model", FontId::proportional(20.0), INK);
        }
    }
}

fn section_card(ui: &mut egui::Ui, body: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0_f32, CARD_LINE))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::symmetric(16, 10))
        .show(ui, body);
}

fn card_divider(ui: &mut egui::Ui) {
    let r = ui.available_rect_before_wrap();
    ui.painter().line_segment([Pos2::new(r.left(), r.top()), Pos2::new(r.right(), r.top())], Stroke::new(1.0_f32, LINE));
}

fn setting_row(ui: &mut egui::Ui, label: &str, divider: bool, control: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(34.0);
        ui.label(RichText::new(label).font(f_semi(13.5)).color(INK));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), control);
    });
    if divider { card_divider(ui); }
}

fn pill_toggle(ui: &mut egui::Ui, on: &mut bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(38.0, 21.0), Sense::click());
    if resp.clicked() { *on = !*on; }
    let t = ui.ctx().animate_bool_responsive(resp.id, *on);
    let track = if *on { INK } else { TRACK_OFF };
    let thumb = if *on { EYE } else { Color32::WHITE };
    ui.painter().rect_filled(rect, CornerRadius::same(11), track);
    let cx = egui::lerp(rect.left() + 10.5..=rect.right() - 10.5, t);
    ui.painter().circle_filled(Pos2::new(cx, rect.center().y), 7.8, thumb);
    resp.clicked()
}

fn settings_window_visible(ctx: &egui::Context, cached: &mut HWND) -> bool {
    if ctx.input(|i| i.viewport().minimized == Some(true)) { return false; }
    let focused = ctx.input(|i| i.viewport().focused.unwrap_or(false));
    unsafe {
        if cached.is_invalid() || !IsWindow(Some(*cached)).as_bool() {
            let mut found = HWND::default();
            extern "system" fn find_cb(h: HWND, l: LPARAM) -> BOOL {
                let mut pid = 0u32;
                unsafe { GetWindowThreadProcessId(h, Some(&mut pid)); }
                if pid == std::process::id() && unsafe { IsWindowVisible(h).as_bool() } {
                    let mut title = [0u16; 32];
                    let n = unsafe { GetWindowTextW(h, &mut title) } as usize;
                    if n == 6 && title[..6] == [b'P' as u16, b'a' as u16, b'w' as u16, b's' as u16, b'o' as u16, b'r' as u16] {
                        unsafe { *(l.0 as *mut HWND) = h; }
                        return BOOL(0);
                    }
                }
                BOOL(1)
            }
            let _ = EnumWindows(Some(find_cb), LPARAM(&raw mut found as isize));
            *cached = found;
        }
        let found = *cached;
        if found.is_invalid() { return true; }
        if IsIconic(found).as_bool() || !IsWindowVisible(found).as_bool() { return false; }
        if focused { return true; }
        let mut r = RECT::default();
        if GetWindowRect(found, &mut r).is_err() || r.right - r.left < 40 || r.bottom - r.top < 40 { return true; }
        let pts = [
            POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 },
            POINT { x: r.left + 24, y: r.top + 48 },
            POINT { x: r.right - 24, y: r.top + 48 },
            POINT { x: r.left + 24, y: r.bottom - 24 },
            POINT { x: r.right - 24, y: r.bottom - 24 },
        ];
        pts.into_iter().any(|pt| GetAncestor(WindowFromPoint(pt), GA_ROOT) == found)
    }
}

fn pick_file(owner: HWND) -> Option<PathBuf> {
    pick_with_filter(owner, "Model (*.zip;*.png;*.webp;*.gif)\0*.zip;*.png;*.webp;*.gif\0All (*.*)\0*.*\0\0")
}

fn pick_pointer_file(owner: HWND) -> Option<PathBuf> {
    pick_with_filter(owner, "Cursor / Image (*.cur;*.ani;*.png;*.webp;*.gif)\0*.cur;*.ani;*.png;*.webp;*.gif\0All (*.*)\0*.*\0\0")
}

fn pick_with_filter(owner: HWND, filter_str: &str) -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    let filter: Vec<u16> = filter_str.encode_utf16().collect();
    let mut ofn = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    unsafe { GetOpenFileNameW(&mut ofn).as_bool() }.then(|| {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        PathBuf::from(String::from_utf16_lossy(&buf[..len]))
    })
}

fn open_url(url: &str) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .creation_flags(0x0800_0000)
        .spawn();
}

fn fit_text(ui: &egui::Ui, text: &str, font: FontId, max_w: f32) -> (String, bool) {
    let fits = |s: &str| ui.fonts(|f| f.layout_no_wrap(s.to_string(), font.clone(), INK).size().x) <= max_w;
    if fits(text) { return (text.to_string(), false); }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 1usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let cand: String = chars[..mid].iter().collect::<String>() + "…";
        if fits(&cand) { lo = mid; } else { hi = mid - 1; }
    }
    let out: String = chars[..lo.min(chars.len())].iter().collect::<String>().trim_end().to_string() + "…";
    (out, true)
}
