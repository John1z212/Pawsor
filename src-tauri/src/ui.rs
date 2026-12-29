//! Cửa sổ cài đặt Pawsor viết bằng Rust thuần (eframe/egui) — không dùng WebView2.
use crate::{pack::{self, Pack}, pointer::{self, PointerCache}, rig::{self, PoseBlender}, rig_gl::GpuRig, settings::{self, Settings}, sound, WM_RELOAD};
use eframe::egui::{self, Color32, ColorImage, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Vec2};
use image::{ImageReader, RgbaImage};
use std::{collections::HashMap, fs, io::Cursor, path::{Path, PathBuf}, sync::Arc, time::{Duration, Instant, SystemTime}};
use windows::{core::*, Win32::{Foundation::*, System::Threading::CreateMutexW, UI::{Controls::Dialogs::*, WindowsAndMessaging::*}}};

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

const DIRS_EN: [&str; 8] = ["Front", "Front-right", "Right", "Back-right", "Back", "Back-left", "Left", "Front-left"];
const DIRS_VI: [&str; 8] = ["Nhìn thẳng", "Phải dưới", "Phải", "Phải trên", "Quay lưng", "Trái trên", "Trái", "Trái dưới"];

const MOVES_EN: [(&str, &str, &str); 27] = [
    ("idle", "Idle", "breathe & idle"), ("walk", "Move cursor", "walk / glide"), ("run", "Swipe fast", "sprint"), ("skid", "Stop suddenly", "brake skid"),
    ("left", "Left click", "left tap"), ("right", "Right click", "right tap"), ("both", "Middle click", "double slam"), ("double", "Double click", "pounce"),
    ("hold", "Hold still", "crouch & wiggle"), ("rage", "Rapid clicks", "angry / threat pose"), ("drag", "Drag", "tug toy"), ("file", "Drag file", "carry paper"),
    ("roll", "Scroll wheel", "unique scroll trick"), ("hop", "Back / Forward", "happy hop"), ("purr", "Gentle wiggle", "happy hearts"), ("dizzy", "Hard shake", "spin & tumble"),
    ("chase", "Move in circles", "spin chase"), ("bump", "Hit screen edge", "head bonk"), ("hand", "Hover link", "point paw"), ("no", "Disabled area", "shake head"),
    ("loading", "System busy", "waiting"), ("meow", "Change volume", "voice bubble"), ("sit", "Idle 6s", "sit / chill"), ("play", "Idle 13s", "play with toy"),
    ("lie", "Idle 25s", "lie down"), ("sleep", "Idle longer", "fall asleep"), ("wake", "Move while asleep", "stretch & wake"),
];

const MOVES_VI: [(&str, &str, &str); 27] = [
    ("idle", "Đứng yên", "thở, vẫy đuôi"), ("walk", "Di chuột chậm", "đi bộ / lướt"), ("run", "Lia chuột nhanh", "chạy nhanh"), ("skid", "Đang chạy dừng gấp", "phanh trượt"),
    ("left", "Click trái", "đập chân trái"), ("right", "Click phải", "đập chân phải"), ("both", "Click giữa", "đập hai chân"), ("double", "Click đúp", "nhảy vồ"),
    ("hold", "Giữ chuột trái im", "rình, lắc mông"), ("rage", "Click liên tục", "xù lông / dọa"), ("drag", "Kéo chuột", "kéo đồ chơi"), ("file", "Kéo file", "tha tờ giấy"),
    ("roll", "Lăn con lăn", "tuyệt chiêu cuộn riêng"), ("hop", "Nút lùi / tới", "nhảy vui vẻ"), ("purr", "Lắc chuột nhẹ", "khoái, thả tim"), ("dizzy", "Lắc chuột mạnh", "chóng mặt té"),
    ("chase", "Xoay vòng tròn", "xoay vòng"), ("bump", "Đẩy vào mép màn hình", "cụng đầu"), ("hand", "Rê lên link", "đưa tay chỉ"), ("no", "Chỗ không bấm được", "lắc đầu"),
    ("loading", "Máy đang tải", "ngồi chờ"), ("meow", "Chỉnh âm lượng", "kêu / biểu cảm"), ("sit", "Để yên 6 giây", "ngồi thư giãn"), ("play", "Để yên 13 giây", "tự chơi đồ chơi"),
    ("lie", "Để yên 25 giây", "nằm xuống"), ("sleep", "Để yên lâu hơn", "ngủ khò"), ("wake", "Đụng lại lúc ngủ", "vươn vai dậy"),
];

fn model_label<'a>(id: &str, name: &'a str, vi: bool) -> &'a str {
    if !vi {
        return match id { "cam" => "Orange Cat", "bunny" => "Lop Bunny", _ => name };
    }
    name
}

static ICON_PNG: &[u8] = include_bytes!("../icons/icon.png");

pub fn run(dir: PathBuf, hotkey_ok: bool, check_now: bool) {
    // tránh mở 2 cửa sổ cài đặt song song (dùng mutex riêng, không nhầm tab trình duyệt cùng tên)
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
        .with_inner_size([880.0, 620.0])
        .with_min_inner_size([680.0, 460.0])
        .with_drag_and_drop(true);
    if let Some(ic) = icon { vp = vp.with_icon(Arc::new(ic)); }
    let opts = eframe::NativeOptions { viewport: vp, ..Default::default() };
    if let Err(e) = eframe::run_native("Pawsor", opts, Box::new(move |cc| {
        setup_style(&cc.egui_ctx);
        let gpu = cc.gl.clone().and_then(GpuRig::from_glow);
        Ok(Box::new(AppUi::new(dir, hotkey_ok, check_now, gpu)))
    })) {
        let _ = fs::write(std::env::temp_dir().join("pawsor-loi.txt"), format!("egui error: {e}"));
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
    frame_key: (String, String, usize, u32, String, u32, u64),
    preview_tex: Option<TextureHandle>,
    ptr_cache: PointerCache,
    ptr_ver: u64,
    ptr_tex: Option<TextureHandle>,
    ptr_tex_ver: u64,
    icons: HashMap<String, Option<TextureHandle>>,
    icon_rx: Option<std::sync::mpsc::Receiver<Vec<(String, ColorImage)>>>,
    self_hwnd: HWND,
    confirm_del: Option<(String, Instant)>,
    error: Option<String>,
    last_mtime: Option<SystemTime>,
    last_poll: Instant,
    last_preview: Instant,
    sfx_buf: Option<&'static [u8]>,
    upd_state: UpdateState,
    upd_rx: Option<std::sync::mpsc::Receiver<Option<crate::updater::ReleaseInfo>>>,
    dl_rx: Option<std::sync::mpsc::Receiver<std::result::Result<crate::updater::PreparedUpdate, String>>>,
    upd_auto: bool,
    upd_dismissed: bool,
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
        let last_mtime = fs::metadata(dir.join("settings.json")).and_then(|m| m.modified()).ok();
        let mut ptr_cache = PointerCache::default();
        let loaded_ptr = pointer::load(&dir);
        if settings.pointer == "custom" && loaded_ptr.is_none() {
            settings.pointer = "cat".into();
        }
        ptr_cache.set(loaded_ptr);
        // Giải mã trước toàn bộ ảnh icon model trên luồng nền để khung hình đầu tiên của Cài đặt vẽ tức thì (0 ms giải mã PNG)!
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
                    let rgba = im.into_rgba8();
                    let (w, h) = rgba.dimensions();
                    decoded.push((id, ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba)));
                }
            }
            let _ = itx.send(decoded);
        });
        // Nếu mở từ thông báo cập nhật -> kiểm tra ngay lập tức; mở thường -> hoãn 2.5 giây để không tranh CPU lúc mở Cài đặt
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            if !check_now { std::thread::sleep(Duration::from_millis(2500)); }
            let _ = tx.send(crate::updater::fetch_latest_release());
        });
        AppUi {
            dir, settings, models, hotkey_ok, dir_idx: 7, preview_yaw: 7.0 * std::f32::consts::FRAC_PI_4,
            clip: "idle".into(), clip_from: Instant::now(), gpu, blender: PoseBlender::new(),
            rt_buf: vec![0u32; 256 * 256], last_frame: Instant::now(),
            sheet_key: (String::new(), String::new()), sheet_img: None, frame_key: (String::new(), String::new(), 0, u32::MAX, String::new(), 0, 0),
            preview_tex: None, ptr_cache, ptr_ver: 1, ptr_tex: None, ptr_tex_ver: 0, icons: HashMap::new(), icon_rx: Some(irx), self_hwnd: HWND::default(), confirm_del: None, error: None,
            last_mtime, last_poll: Instant::now(), last_preview: Instant::now() - Duration::from_secs(1), sfx_buf: None,
            upd_state: UpdateState::Idle, upd_rx: Some(rx), dl_rx: None, upd_auto: true, upd_dismissed: false,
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
                            self.upd_dismissed = false;
                            UpdateState::Available(rel)
                        } else if was_auto {
                            UpdateState::Idle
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
                let vi = self.settings.lang == "vi";
                let rel = match &self.upd_state {
                    UpdateState::Downloading(r) | UpdateState::Available(r) | UpdateState::InstallErr(r, _) => Some(r.clone()),
                    _ => None,
                };
                match res {
                    Ok(prep) => {
                        if let Err(err) = crate::updater::launch_apply_and_exit(&prep, vi) {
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
        let vi = self.settings.lang == "vi";
        self.upd_dismissed = false;
        self.upd_state = UpdateState::Downloading(rel);
        let (tx, rx) = std::sync::mpsc::channel();
        self.dl_rx = Some(rx);
        std::thread::spawn(move || { let _ = tx.send(crate::updater::download_and_prepare(&url, vi)); });
    }

    fn models_dir(&self) -> PathBuf { self.dir.join("models") }

    fn current_model(&self) -> &Pack {
        self.models.iter().find(|m| m.id == self.settings.model).unwrap_or(&self.models[0])
    }

    fn commit(&mut self) {
        self.settings = self.settings.clone().clean();
        if !self.models.iter().any(|m| m.id == self.settings.model) {
            self.settings.model = pack::BUILTIN.into();
        }
        self.error = None;
        if let Err(e) = settings::save(&self.dir, &self.settings) {
            self.error = Some(format!("Không lưu được cài đặt: {e}"));
        }
        self.last_mtime = fs::metadata(self.dir.join("settings.json")).and_then(|m| m.modified()).ok();
        unsafe {
            if let Ok(hwnd) = FindWindowW(w!("PawsorDaemon"), None) {
                if !hwnd.is_invalid() { let _ = PostMessageW(Some(hwnd), WM_RELOAD, WPARAM(0), LPARAM(0)); }
            }
        }
    }

    fn poll_external(&mut self) {
        if self.last_poll.elapsed() < Duration::from_millis(200) { return; }
        self.last_poll = Instant::now();
        let mtime = fs::metadata(self.dir.join("settings.json")).and_then(|m| m.modified()).ok();
        if mtime != self.last_mtime {
            self.last_mtime = mtime;
            self.settings = settings::load(&self.dir);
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
                unsafe { let _ = windows::Win32::Media::Audio::PlaySoundW(None, None, windows::Win32::Media::Audio::SND_FLAGS(0)); }
                if let Some(old) = self.sfx_buf.take() { drop(unsafe { Box::from_raw(old as *const [u8] as *mut [u8]) }); }
                let leaked: &'static [u8] = Box::leak(sound::scaled(wav, self.settings.volume).into_boxed_slice());
                self.sfx_buf = Some(leaked);
                sound::play(leaked);
            }
        }
    }

    fn import_path(&mut self, path: &std::path::Path) {
        self.error = None;
        let name = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "model".into());
        match fs::read(path).map_err(|e| format!("Không đọc được file: {e}")).and_then(|b| pack::import(&name, &b, &self.models_dir())) {
            Ok(id) => {
                self.icons.remove(&id);
                self.sheet_key = (String::new(), String::new());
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
        if self.settings.model == id { self.settings.model = pack::BUILTIN.into(); self.play("idle", false); }
        self.icons.remove(id);
        self.commit();
        if let Err(e) = fs::remove_dir_all(self.models_dir().join(id)) {
            self.error = Some(format!("Không xoá được: {e}"));
        }
        self.models = pack::list(&self.models_dir());
    }

    fn poll_icons(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.icon_rx {
            if let Ok(list) = rx.try_recv() {
                self.icon_rx = None;
                for (id, ci) in list {
                    let tex = ctx.load_texture(format!("icon-{id}"), ci, TextureOptions::LINEAR);
                    self.icons.insert(id, Some(tex));
                }
            }
        }
    }

    fn icon_tex(&mut self, ctx: &egui::Context, id: &str) -> Option<TextureHandle> {
        if let Some(t) = self.icons.get(id) { return t.clone(); }
        // Nếu luồng nền đang giải mã icon lần đầu, chờ nó xong (chỉ vài ms) thay vì giải mã đồng bộ trên khung hình đầu
        if self.icon_rx.is_some() { return None; }
        let bytes = pack::builtin_icon(id).map(|b| b.to_vec()).or_else(|| fs::read(self.models_dir().join(id).join("icon.png")).ok());
        let tex = bytes
            .and_then(|b| ImageReader::new(Cursor::new(b)).with_guessed_format().ok())
            .and_then(|r| r.decode().ok())
            .map(|im| {
                let rgba = im.into_rgba8();
                let (w, h) = rgba.dimensions();
                ctx.load_texture(format!("icon-{id}"), ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba), TextureOptions::LINEAR)
            });
        self.icons.insert(id.into(), tex.clone());
        tex
    }

    fn update_preview(&mut self, ctx: &egui::Context) -> Duration {
        let dt = self.last_frame.elapsed().as_secs_f32().clamp(0.001, 0.05);
        self.last_frame = Instant::now();
        let m = self.current_model().clone();
        if !m.clips.contains_key(&self.clip) { self.clip = "idle".into(); self.clip_from = Instant::now(); }
        let c = &m.clips[&self.clip];
        let age = self.clip_from.elapsed().as_millis() as u64;
        if self.clip != "idle" && age > if c.looped { c.ms.max(3000) } else { c.ms + 200 } {
            self.clip = "idle".into();
            self.clip_from = Instant::now();
        }
        // nhánh dựng GPU thời gian thực cho model 3D (tích hợp + gói nhập ngoài có `gpu_skin`)
        if let Some(skin) = m.gpu_skin_id() {
            if let Some(gpu) = &mut self.gpu {
                let target_iv = Duration::from_millis(33);
                if self.preview_tex.is_some() && self.last_preview.elapsed() < target_iv {
                    return target_iv.saturating_sub(self.last_preview.elapsed()).max(Duration::from_millis(8));
                }
                self.last_preview = Instant::now();
                let target = self.dir_idx as f32 * std::f32::consts::FRAC_PI_4;
                let diff = (target - self.preview_yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                if diff.abs() < 0.003 { self.preview_yaw = target; } else { self.preview_yaw += diff * (1.0 - (-dt / 0.075).exp()); }
                let clip_name = rig::ALL_CLIPS.into_iter().find(|&c| c == self.clip).unwrap_or("idle");
                let sp = rig::clip_spec(clip_name);
                let age = self.clip_from.elapsed().as_millis() as f32;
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
                    let k = n as f32 / m.frame as f32;
                    let cx = (m.anchor[0] as f32 + m.reach[0] * self.preview_yaw.sin()) * k;
                    let cy = (m.anchor[1] as f32 + m.reach[1] * self.preview_yaw.cos()) * k;
                    let pk = (1.15 * self.settings.pointer_size as f32 / 100.0).min(1.50);
                    let custom_sp = if eff_ptr == "custom" { self.ptr_cache.scaled(pk, false) } else { None };
                    crate::rig_gl::draw_pointer(&mut self.rt_buf, n, cx, cy, pk, eff_ptr, custom_sp, false);
                }
                let bytes = unsafe { std::slice::from_raw_parts(self.rt_buf.as_ptr().cast::<u8>(), n * n * 4) };
                let ci = ColorImage::from_rgba_premultiplied([n, n], bytes);
                match &mut self.preview_tex {
                    Some(tex) => tex.set(ci, TextureOptions::LINEAR),
                    None => self.preview_tex = Some(ctx.load_texture("preview", ci, TextureOptions::LINEAR)),
                }
                return target_iv;
            }
        }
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
        let fkey = (m.id.clone(), self.clip.clone(), row, idx, eff_ptr.to_string(), self.settings.pointer_size, self.ptr_ver);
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
                    if eff_ptr != "off" {
                        let yaw = if m.directions == 8 { row as f32 * std::f32::consts::FRAC_PI_4 } else { 0.0 };
                        let rx = if m.directions == 8 { m.reach[0] * yaw.sin() } else { 0.0 };
                        let ry = if m.directions == 8 { m.reach[1] * yaw.cos() } else { 0.0 };
                        let cx = m.anchor[0] as f32 + rx;
                        let cy = m.anchor[1] as f32 + ry;
                        let pk = (n as f32 / 256.0 * 1.15 * self.settings.pointer_size as f32 / 100.0).clamp(0.45, 2.0);
                        let custom_sp = if eff_ptr == "custom" { self.ptr_cache.scaled(pk, false) } else { None };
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
        unsafe { let _ = windows::Win32::Media::Audio::PlaySoundW(None, None, windows::Win32::Media::Audio::SND_FLAGS(0)); }
        if let Some(old) = self.sfx_buf.take() { drop(unsafe { Box::from_raw(old as *const [u8] as *mut [u8]) }); }
    }
}

impl eframe::App for AppUi {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_external();
        self.poll_icons(ctx);
        // Ngừng dựng preview GPU khi cửa sổ đang thu nhỏ hoặc bị cửa sổ khác che kín hoàn toàn (~0% CPU/GPU)
        if !settings_window_visible(ctx, &mut self.self_hwnd) {
            ctx.request_repaint_after(Duration::from_millis(500));
            return;
        }
        let wait = self.update_preview(ctx);
        ctx.request_repaint_after(wait);

        // kéo thả file vào cửa sổ: .cur / .ani nhập thành con trỏ, các định dạng khác vẫn nhập thành model
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if let Some(p) = dropped.first() {
            if pointer::is_cursor_ext(p) { self.import_pointer_path(p); } else { self.import_path(p); }
        }
        let hovering_file = ctx.input(|i| !i.raw.hovered_files.is_empty());

        if self.confirm_del.as_ref().is_some_and(|(_, t)| t.elapsed() > Duration::from_secs(3)) {
            self.confirm_del = None;
        }
        self.poll_update();

        let m = self.current_model().clone();
        let vi = self.settings.lang == "vi";
        let mname = model_label(&m.id, &m.name, vi).to_string();
        let dirs = if vi { &DIRS_VI } else { &DIRS_EN };
        let moves = if vi { &MOVES_VI } else { &MOVES_EN };

        // ---- Cột trái: sân khấu xem thử ----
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
                    ui.label(RichText::new(match (vi, on) {
                        (true, true) => "· Bật",
                        (true, false) => "· Tắt",
                        (false, true) => "· On",
                        (false, false) => "· Off",
                    }).font(f_reg(12.0)).color(SOFT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::Frame::new().fill(CARD).stroke(Stroke::new(1.0_f32, CARD_LINE)).corner_radius(CornerRadius::same(11))
                            .inner_margin(egui::Margin::symmetric(3, 2))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 2.0;
                                    for (code, lbl) in [("en", "EN"), ("vi", "VI")] {
                                        let sel = self.settings.lang == code;
                                        let b = egui::Button::new(RichText::new(lbl).font(f_semi(11.5)).color(if sel { EYE } else { SOFT }))
                                            .fill(if sel { INK } else { Color32::TRANSPARENT })
                                            .frame(false)
                                            .corner_radius(CornerRadius::same(8))
                                            .min_size(Vec2::new(28.0, 20.0));
                                        if ui.add(b).clicked() && !sel {
                                            self.settings.lang = code.into();
                                            self.commit();
                                        }
                                    }
                                });
                            });
                    });
                });
                ui.add_space(16.0);
                ui.vertical_centered(|ui| {
                    // Bục xem trước bo tròn màu trắng sạch kiểu studio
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
                                        ui.add_sized([86.0, 22.0], egui::Label::new(RichText::new(dirs[self.dir_idx]).font(f_semi(12.5)).color(INK)));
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
                    let label = match (vi, on) {
                        (true, true) => "Trả lại mũi tên gốc".into(),
                        (true, false) => format!("Bật con trỏ {short_m}"),
                        (false, true) => "Restore default arrow".into(),
                        (false, false) => format!("Use {short_m} as cursor"),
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
                    let hk = match (vi, self.hotkey_ok) {
                        (true, true) => "Bấm Ctrl + Alt + M ở bất cứ đâu để bật/tắt nhanh",
                        (true, false) => "Phím Ctrl + Alt + M đang bị app khác dùng — bật/tắt bằng nút này hoặc biểu tượng ở khay hệ thống",
                        (false, true) => "Press Ctrl + Alt + M anywhere to toggle",
                        (false, false) => "Ctrl + Alt + M is used by another app — toggle here or from the system tray",
                    };
                    ui.label(RichText::new(hk).font(f_reg(12.0)).color(SOFT));
                });
            });

        // ---- Cột phải: model, cài đặt, động tác ----
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(SHEET).inner_margin(egui::Margin::symmetric(28, 24)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    // Banner thông báo khi có bản cập nhật mới trên GitHub (cho phép tự tải & cài đè 1 chạm)
                    let mut start_dl: Option<crate::updater::ReleaseInfo> = None;
                    if !self.upd_dismissed {
                        match &self.upd_state {
                            UpdateState::Available(rel) => {
                                let rel = rel.clone();
                                egui::Frame::new()
                                    .fill(Color32::from_rgb(0xef, 0xf8, 0xe8))
                                    .stroke(Stroke::new(1.2_f32, Color32::from_rgb(0x7c, 0xc4, 0x56)))
                                    .corner_radius(CornerRadius::same(12))
                                    .inner_margin(egui::Margin::symmetric(14, 9))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            let msg = if vi {
                                                format!("Có bản mới {}! (Đang dùng v{})", rel.tag, env!("CARGO_PKG_VERSION"))
                                            } else {
                                                format!("New version {} available! (Current: v{})", rel.tag, env!("CARGO_PKG_VERSION"))
                                            };
                                            ui.label(RichText::new(msg).font(f_semi(13.0)).color(INK));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                ui.spacing_mut().item_spacing.x = 6.0;
                                                let cls = egui::Button::new(RichText::new("×").font(f_bold(14.0)).color(SOFT))
                                                    .frame(false).min_size(Vec2::new(20.0, 22.0));
                                                if ui.add(cls).clicked() { self.upd_dismissed = true; }
                                                let dl = egui::Button::new(RichText::new(if vi { "Cập nhật ngay" } else { "Update now" }).font(f_semi(12.0)).color(EYE))
                                                    .fill(INK).stroke(Stroke::new(1.0_f32, INK)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 24.0));
                                                if ui.add(dl).clicked() { start_dl = Some(rel); }
                                            });
                                        });
                                    });
                                ui.add_space(14.0);
                            }
                            UpdateState::Downloading(rel) => {
                                let tag = rel.tag.clone();
                                egui::Frame::new()
                                    .fill(Color32::from_rgb(0xef, 0xf6, 0xff))
                                    .stroke(Stroke::new(1.2_f32, Color32::from_rgb(0x6c, 0xa6, 0xeb)))
                                    .corner_radius(CornerRadius::same(12))
                                    .inner_margin(egui::Margin::symmetric(14, 9))
                                    .show(ui, |ui| {
                                        let msg = if vi {
                                            format!("Đang tải {tag} và tự động cài đè... Pawsor sẽ tự khởi động lại.")
                                        } else {
                                            format!("Downloading {tag} & installing automatically... Pawsor will restart.")
                                        };
                                        ui.label(RichText::new(msg).font(f_semi(12.6)).color(INK));
                                    });
                                ui.add_space(14.0);
                            }
                            UpdateState::InstallErr(rel, err) => {
                                let rel = rel.clone();
                                let err = err.clone();
                                egui::Frame::new()
                                    .fill(Color32::from_rgb(0xff, 0xf4, 0xf2))
                                    .stroke(Stroke::new(1.2_f32, YARN))
                                    .corner_radius(CornerRadius::same(12))
                                    .inner_margin(egui::Margin::symmetric(14, 9))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(err).font(f_semi(12.2)).color(YARN));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                ui.spacing_mut().item_spacing.x = 6.0;
                                                let gh = egui::Button::new(RichText::new(if vi { "Mở GitHub" } else { "GitHub" }).font(f_semi(11.8)).color(INK))
                                                    .fill(CARD).stroke(Stroke::new(1.0_f32, CARD_LINE)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 24.0));
                                                if ui.add(gh).clicked() { open_url("https://github.com/John1z212/Pawsor/releases/latest"); }
                                                let retry = egui::Button::new(RichText::new(if vi { "Thử lại" } else { "Retry" }).font(f_semi(11.8)).color(EYE))
                                                    .fill(INK).stroke(Stroke::new(1.0_f32, INK)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 24.0));
                                                if ui.add(retry).clicked() { start_dl = Some(rel); }
                                            });
                                        });
                                    });
                                ui.add_space(14.0);
                            }
                            _ => {}
                        }
                    }
                    if let Some(rel) = start_dl { self.start_update_download(rel); }

                    if let Some(err) = &self.error {
                        egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(2.0_f32, YARN)).corner_radius(CornerRadius::same(8))
                            .inner_margin(egui::Margin::symmetric(14, 10))
                            .show(ui, |ui| { ui.label(RichText::new(err).size(14.0).strong().color(YARN)); });
                        ui.add_space(18.0);
                    }

                    // --- Model (cuộn ngang mượt khi có nhiều model, không làm tràn/đẩy phần Cài đặt) ---
                    let mut pick_model = None;
                    let mut del_model = None;
                    let mut want_add = false;
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(if vi { "Model" } else { "Models" }).font(f_bold(16.5)).color(INK));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let add_btn = egui::Button::new(RichText::new(if vi { "+ Thêm model" } else { "+ Add model" }).font(f_semi(12.0)).color(INK))
                                .fill(if hovering_file { EYE } else { CARD })
                                .stroke(Stroke::new(1.0_f32, CARD_LINE))
                                .corner_radius(CornerRadius::same(11))
                                .min_size(Vec2::new(0.0, 26.0));
                            if ui.add(add_btn).clicked() { want_add = true; }
                        });
                    });
                    ui.add_space(8.0);
                    let ids: Vec<(String, String)> = self.models.iter().map(|p| (p.id.clone(), model_label(&p.id, &p.name, vi).to_string())).collect();
                    egui::ScrollArea::horizontal()
                        .id_salt("models_hscroll")
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                for (id, name) in &ids {
                                    let active = self.settings.model == *id;
                                    let tex = self.icon_tex(ctx, id);
                                    ui.vertical(|ui| {
                                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(106.0, 110.0), Sense::click());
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
                                            _ => CARD,
                                        };
                                        let stroke = if active { Stroke::new(1.8_f32, INK) } else if resp.hovered() { Stroke::new(1.2_f32, SOFT) } else { Stroke::new(1.0_f32, CARD_LINE) };
                                        ui.painter().rect(rect, CornerRadius::same(14), tint, stroke, StrokeKind::Inside);
                                        if active {
                                            ui.painter().circle_filled(Pos2::new(rect.right() - 11.0, rect.top() + 11.0), 3.8, LIVE);
                                        }
                                        if let Some(t) = tex {
                                            let ir = Rect::from_center_size(Pos2::new(rect.center().x, rect.top() + 44.0), Vec2::splat(64.0));
                                            ui.painter().image(t.id(), ir, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                                        }
                                        let (short_name, clipped) = fit_text(ui, name, f_semi(12.2), rect.width() - 12.0);
                                        ui.painter().with_clip_rect(rect.shrink2(Vec2::new(4.0, 2.0))).text(
                                            Pos2::new(rect.center().x, rect.bottom() - 16.0),
                                            egui::Align2::CENTER_CENTER,
                                            &short_name,
                                            f_semi(12.2),
                                            INK,
                                        );
                                        let resp = if clipped { resp.on_hover_text(name) } else { resp };
                                        if resp.clicked() { pick_model = Some(id.clone()); }

                                        if !pack::is_builtin(id) {
                                            let sure = self.confirm_del.as_ref().is_some_and(|(d, _)| d == id);
                                            let txt = if sure {
                                                RichText::new(if vi { "Xoá hẳn?" } else { "Confirm?" }).size(12.5).strong().color(YARN)
                                            } else {
                                                RichText::new(if vi { "Xoá" } else { "Delete" }).size(12.5).color(SOFT).underline()
                                            };
                                            ui.allocate_ui_with_layout(Vec2::new(106.0, 20.0), egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                                                if ui.add(egui::Button::new(txt).frame(false)).clicked() {
                                                    if sure { del_model = Some(id.clone()); } else { self.confirm_del = Some((id.clone(), Instant::now())); }
                                                }
                                            });
                                        }
                                    });
                                }
                            });
                        });
                    if let Some(id) = pick_model { self.settings.model = id; self.play("idle", false); self.commit(); }
                    if let Some(id) = del_model { self.confirm_del = None; self.remove_model(&id); }
                    if want_add { if let Some(p) = pick_file() { self.import_path(&p); } }

                    ui.add_space(6.0);
                    ui.label(RichText::new(if vi {
                        "Hỗ trợ gói .zip hoặc một ảnh .png, .webp, .gif. Bạn cũng có thể kéo thả file thẳng vào đây."
                    } else {
                        "Supports .zip packs, or a single .png, .webp, .gif image. You can also drag and drop a file here."
                    }).font(f_reg(12.2)).color(SOFT));
                    ui.add_space(20.0);

                    // --- Cài đặt (nhóm theo 3 thẻ Fluent gọn mắt) ---
                    ui.label(RichText::new(if vi { "Cài đặt" } else { "Settings" }).font(f_bold(16.5)).color(INK));
                    ui.add_space(8.0);
                    let mut changed = false;

                    // Card 1: Kích thước & Âm thanh
                    section_card(ui, |ui| {
                        setting_row(ui, if vi { "Kích thước pet" } else { "Pet size" }, false, |ui| {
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
                        setting_row(ui, if vi { "Âm thanh phản ứng" } else { "Sound effects" }, true, |ui| { if pill_toggle(ui, &mut self.settings.sound) { changed = true; } });
                        setting_row(ui, if vi { "Âm lượng" } else { "Sound volume" }, false, |ui| {
                            ui.spacing_mut().slider_width = 160.0;
                            let r = ui.add(egui::Slider::new(&mut self.settings.volume, 0..=100).step_by(5.0).show_value(false));
                            ui.add_sized([48.0, 20.0], egui::Label::new(RichText::new(format!("{}%", self.settings.volume)).font(f_semi(12.5)).color(SOFT)));
                            if r.drag_stopped() || (r.changed() && !r.dragged()) { changed = true; }
                        });
                    });

                    ui.add_space(10.0);

                    // Card 2: Điểm ngắm click
                    let mut pick_custom_ptr = false;
                    let mut remove_custom_ptr = false;
                    let mut new_hotspot: Option<(u32, u32, bool)> = None;
                    section_card(ui, |ui| {
                        ui.label(RichText::new(if vi { "Kiểu điểm ngắm click" } else { "Click pointer style" }).font(f_semi(13.5)).color(INK));
                        ui.add_space(7.0);
                        let ptrs: [(&str, &str, &str); 9] = [
                            ("cat", "Cat arrow", "Tai mèo"),
                            ("laser", "Laser dot", "Chấm Laser"),
                            ("star", "Sparkle", "Sao"),
                            ("paw", "Pink paw", "Chân hồng"),
                            ("cross", "Crosshair", "Chữ thập"),
                            ("ring", "Ring pin", "Vòng tâm"),
                            ("dot", "Dot", "Chấm tròn"),
                            ("custom", "Add more pointer", "Thêm con trỏ"),
                            ("off", "Off", "Tắt"),
                        ];
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                            for (id, en, vn) in ptrs {
                                let sel = self.settings.pointer == id;
                                let btn = egui::Button::new(RichText::new(if vi { vn } else { en }).font(f_semi(12.0)).color(if sel { EYE } else { INK }))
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
                                    // Ô xem trước phóng to + chỉnh điểm bấm trực tiếp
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
                                    // Dấu chữ thập nhỏ tại điểm bấm hiện tại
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
                                        ui.label(RichText::new(if vi { "Bấm lên ảnh để dời điểm bấm" } else { "Click image to move hotspot" }).font(f_semi(12.2)).color(INK));
                                        ui.label(RichText::new(if vi {
                                            "File động (.ani, .gif, .webp) chỉ lấy hình đầu tiên."
                                        } else {
                                            "Animated files (.ani, .gif, .webp) use the first frame only."
                                        }).font(f_reg(11.3)).color(SOFT));
                                        ui.add_space(2.0);
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            let chg = egui::Button::new(RichText::new(if vi { "Đổi ảnh" } else { "Change image" }).font(f_semi(12.0)).color(INK))
                                                .fill(PILL_BG).stroke(Stroke::new(1.0_f32, CARD_LINE)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 26.0));
                                            if ui.add(chg).clicked() { pick_custom_ptr = true; }
                                            let del = egui::Button::new(RichText::new(if vi { "Xoá" } else { "Remove" }).font(f_semi(12.0)).color(YARN))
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
                            setting_row(ui, if vi { "Cỡ điểm ngắm" } else { "Pointer size" }, false, |ui| {
                                ui.spacing_mut().slider_width = 160.0;
                                let r = ui.add(egui::Slider::new(&mut self.settings.pointer_size, 50..=150).step_by(5.0).show_value(false));
                                ui.add_sized([48.0, 20.0], egui::Label::new(RichText::new(format!("{}%", self.settings.pointer_size)).font(f_semi(12.5)).color(SOFT)));
                                if r.drag_stopped() || (r.changed() && !r.dragged()) { changed = true; }
                            });
                        }
                    });
                    if let Some((hx, hy, persist)) = new_hotspot { self.set_custom_hotspot(hx, hy, persist); }
                    if pick_custom_ptr {
                        if let Some(p) = pick_pointer_file() { self.import_pointer_path(&p); }
                    }
                    if remove_custom_ptr { self.remove_custom_pointer(); }

                    ui.add_space(10.0);

                    // Card 3: Cá nhân hóa (Tên pet, màu mắt 2 bên, màu viền sticker)
                    section_card(ui, |ui| {
                        setting_row(ui, if vi { "Tên pet (hiện khi đứng yên)" } else { "Pet name tag (shown when resting)" }, true, |ui| {
                            let resp = ui.add(egui::TextEdit::singleline(&mut self.settings.pet_name)
                                .desired_width(148.0)
                                .char_limit(14)
                                .hint_text(if vi { "Vd: Mochi, Draco..." } else { "e.g. Mochi, Draco..." }));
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
                            for (is_left, label) in [(true, if vi { "Màu mắt trái" } else { "Left eye color" }), (false, if vi { "Màu mắt phải" } else { "Right eye color" })] {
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
                            let rim_opts: [(&str, &str, &str); 6] = [
                                ("white", "White", "Trắng"),
                                ("cream", "Cream", "Kem"),
                                ("pink", "Pink", "Hồng"),
                                ("mint", "Mint", "Xanh"),
                                ("dark", "Dark", "Đen"),
                                ("off", "None", "Tắt"),
                            ];
                            setting_row(ui, if vi { "Màu viền sticker" } else { "Sticker outline" }, false, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 5.0;
                                    for (id, en, vn) in rim_opts {
                                        let sel = self.settings.rim_color == id;
                                        let b = egui::Button::new(RichText::new(if vi { vn } else { en }).font(f_semi(11.5)).color(if sel { EYE } else { INK }))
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

                    // Card 4: Hành vi & Hệ thống
                    section_card(ui, |ui| {
                        setting_row(ui, if vi { "Chế độ chạy đuổi theo chuột (không che chỗ bấm)" } else { "Free chase mode (pet runs after cursor)" }, true, |ui| { if pill_toggle(ui, &mut self.settings.chase) { changed = true; } });
                        if self.settings.chase {
                            setting_row(ui, if vi { "Tốc độ chạy đuổi" } else { "Chase speed" }, true, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    for (val, en, vn) in [(1u32, "Slow", "Chậm"), (2, "Normal", "Vừa"), (3, "Fast", "Nhanh")] {
                                        let sel = self.settings.chase_speed == val;
                                        let b = egui::Button::new(RichText::new(if vi { vn } else { en }).font(f_semi(11.5)).color(if sel { EYE } else { INK }))
                                            .fill(if sel { INK } else { PILL_BG })
                                            .stroke(Stroke::new(1.0_f32, if sel { INK } else { CARD_LINE }))
                                            .corner_radius(CornerRadius::same(10))
                                            .min_size(Vec2::new(48.0, 22.0));
                                        if ui.add(b).clicked() && !sel { self.settings.chase_speed = val; changed = true; }
                                    }
                                });
                            });
                        }
                        setting_row(ui, if vi { "Hiện con trỏ gốc khi gõ chữ & kéo viền" } else { "Show system cursor for text & resize" }, true, |ui| { if pill_toggle(ui, &mut self.settings.keep_shapes) { changed = true; } });
                        setting_row(ui, if vi { "Tự ẩn pet khi mở game / video toàn màn hình" } else { "Auto-hide pet in fullscreen apps" }, true, |ui| { if pill_toggle(ui, &mut self.settings.pause_fullscreen) { changed = true; } });
                        setting_row(ui, if vi { "Tự khởi động cùng Windows" } else { "Launch on Windows startup" }, false, |ui| { if pill_toggle(ui, &mut self.settings.autostart) { changed = true; } });
                    });
                    if changed { self.commit(); }

                    ui.add_space(10.0);

                    // Card 5: Phiên bản & Cập nhật
                    let mut card_dl: Option<crate::updater::ReleaseInfo> = None;
                    section_card(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("Pawsor v{}", env!("CARGO_PKG_VERSION"))).font(f_semi(12.5)).color(INK));
                            match &self.upd_state {
                                UpdateState::Checking => { ui.label(RichText::new(if vi { "Đang kiểm tra..." } else { "Checking..." }).font(f_reg(11.8)).color(SOFT)); }
                                UpdateState::UpToDate => { ui.label(RichText::new(if vi { "Đã là bản mới nhất" } else { "Up to date" }).font(f_semi(11.8)).color(LIVE)); }
                                UpdateState::Available(rel) => { ui.label(RichText::new(if vi { format!("Có bản mới {}!", rel.tag) } else { format!("Update {} available!", rel.tag) }).font(f_semi(11.8)).color(YARN)); }
                                UpdateState::Downloading(rel) => { ui.label(RichText::new(if vi { format!("Đang tải {}...", rel.tag) } else { format!("Downloading {}...", rel.tag) }).font(f_semi(11.8)).color(INK)); }
                                UpdateState::InstallErr(_, _) => { ui.label(RichText::new(if vi { "Cập nhật thất bại" } else { "Update failed" }).font(f_semi(11.8)).color(YARN)); }
                                UpdateState::Err => { ui.label(RichText::new(if vi { "Không kiểm tra được" } else { "Check failed" }).font(f_reg(11.8)).color(SOFT)); }
                                UpdateState::Idle => {}
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let bug_btn = egui::Button::new(RichText::new(if vi { "Báo lỗi" } else { "Report issue" }).font(f_semi(11.8)).color(SOFT))
                                    .fill(CARD).stroke(Stroke::new(1.0_f32, CARD_LINE)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 24.0));
                                if ui.add(bug_btn).clicked() { open_url("https://github.com/John1z212/Pawsor/issues/new"); }
                                match &self.upd_state {
                                    UpdateState::Available(rel) | UpdateState::InstallErr(rel, _) => {
                                        let rel = rel.clone();
                                        let dl_btn = egui::Button::new(RichText::new(if vi { "Cập nhật ngay" } else { "Update now" }).font(f_semi(11.8)).color(EYE))
                                            .fill(INK).stroke(Stroke::new(1.0_f32, INK)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 24.0));
                                        if ui.add(dl_btn).clicked() { card_dl = Some(rel); }
                                    }
                                    UpdateState::Downloading(_) => {
                                        let busy = egui::Button::new(RichText::new(if vi { "Đang cập nhật..." } else { "Updating..." }).font(f_semi(11.8)).color(SOFT))
                                            .fill(PILL_BG).stroke(Stroke::new(1.0_f32, CARD_LINE)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 24.0));
                                        ui.add_enabled(false, busy);
                                    }
                                    _ => {
                                        let chk_btn = egui::Button::new(RichText::new(if vi { "Kiểm tra cập nhật" } else { "Check updates" }).font(f_semi(11.8)).color(INK))
                                            .fill(PILL_BG).stroke(Stroke::new(1.0_f32, CARD_LINE)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 24.0));
                                        if ui.add(chk_btn).clicked() && !matches!(self.upd_state, UpdateState::Checking) {
                                            self.upd_state = UpdateState::Checking;
                                            self.upd_auto = false;
                                            let (tx, rx) = std::sync::mpsc::channel();
                                            self.upd_rx = Some(rx);
                                            std::thread::spawn(move || { let _ = tx.send(crate::updater::fetch_latest_release()); });
                                        }
                                    }
                                }
                            });
                        });
                    });
                    if let Some(rel) = card_dl { self.start_update_download(rel); }

                    ui.add_space(20.0);

                    // --- Động tác ---
                    ui.label(RichText::new(if vi { "Động tác" } else { "Actions" }).font(f_bold(16.5)).color(INK));
                    ui.label(RichText::new(if vi { "Bấm vào từng mục để xem thử." } else { "Click any action to preview." }).font(f_reg(12.2)).color(SOFT));
                    ui.add_space(8.0);
                    let avail: Vec<_> = moves.iter().filter(|(k, _, _)| m.clips.contains_key(*k)).collect();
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
                            ui.painter().text(Pos2::new(rect.left() + 10.0, rect.top() + 16.0), egui::Align2::LEFT_CENTER, when, f_semi(12.8), INK);
                            ui.painter().text(Pos2::new(rect.left() + 10.0, rect.top() + 34.0), egui::Align2::LEFT_CENTER, what, f_reg(11.5), SOFT);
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
            p.text(sr.center(), egui::Align2::CENTER_CENTER, if vi { "Thả file .zip / .png / .webp / .gif để thêm model" } else { "Drop .zip / .png / .webp / .gif to add model" }, FontId::proportional(20.0), INK);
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
                    unsafe { *(l.0 as *mut HWND) = h; }
                    return BOOL(0);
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

fn pick_file() -> Option<PathBuf> {
    pick_with_filter("Model (*.zip;*.png;*.webp;*.gif)\0*.zip;*.png;*.webp;*.gif\0Tất cả (*.*)\0*.*\0\0")
}

fn pick_pointer_file() -> Option<PathBuf> {
    pick_with_filter("Cursor / Image (*.cur;*.ani;*.png;*.webp;*.gif)\0*.cur;*.ani;*.png;*.webp;*.gif\0All (*.*)\0*.*\0\0")
}

fn pick_with_filter(filter_str: &str) -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    let filter: Vec<u16> = filter_str.encode_utf16().collect();
    let mut ofn = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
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
