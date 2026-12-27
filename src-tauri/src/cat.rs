//! Con mèo trên màn hình: một cửa sổ trong suốt nhỏ bám theo chuột, chạy trong luồng riêng.
use crate::{behavior::{Brain, Btn, Ev, Sense, Shape}, cursor, pack::{self, Frame, Pack}, rig::{self, PoseBlender}, rig_gl::GpuRig, settings::Settings, sound};
use std::{collections::HashMap, path::PathBuf, sync::{atomic::{AtomicBool, AtomicU64, Ordering::Relaxed}, mpsc::{channel, Receiver, Sender}, Arc}, time::Instant};
use windows::{core::*, Win32::{Foundation::*, Graphics::{Dwm::DwmFlush, Gdi::*}, System::{LibraryLoader::*, Threading::{CreateWaitableTimerExW, GetCurrentThreadId, SetWaitableTimer, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, INFINITE}}, UI::{HiDpi::*, Input::{KeyboardAndMouse::*, *}, WindowsAndMessaging::*}}};

pub enum Msg { Apply(Settings), Volume, Quit }

pub static HOTKEY_OK: AtomicBool = AtomicBool::new(true);
static RELOADED: AtomicBool = AtomicBool::new(false); // Windows vừa đổi theme/màn hình, có thể đã nạp lại con trỏ
const BLANK_HOT: (i32, i32) = (7, 23); // điểm bấm lạ để nhận ra con trỏ trống của mình

pub struct Cat { tx: Sender<Msg>, thread: u32, join: std::thread::JoinHandle<()> }

impl Cat {
    pub fn spawn(models: PathBuf, on_hotkey: impl Fn() + Send + 'static) -> Cat {
        let (tx, rx) = channel();
        let (id_tx, id_rx) = channel();
        let active = Arc::new(AtomicBool::new(false));
        let (vol, active_w) = (tx.clone(), active.clone());
        let join = std::thread::Builder::new().name("cat".into()).spawn(move || unsafe {
            let ov = Overlay::new(models, active).expect("không tạo được cửa sổ overlay");
            let _ = id_tx.send(GetCurrentThreadId());
            ov.run(rx, on_hotkey);
        }).unwrap();
        let thread = id_rx.recv().unwrap();
        sound::watch_volume(vol, active_w, thread, || Msg::Volume);
        Cat { tx, thread, join }
    }
    pub fn apply(&self, s: Settings) { self.send(Msg::Apply(s)); }
    fn send(&self, m: Msg) { let _ = self.tx.send(m); unsafe { let _ = PostThreadMessageW(self.thread, WM_NULL, WPARAM(0), LPARAM(0)); } }
    pub fn quit(self) { self.send(Msg::Quit); let _ = self.join.join(); }
}

#[derive(Clone, Copy, PartialEq)]
enum Look { Native, Blank, CatCursor }

struct Sheets { pack: Pack, px: u32, clips: HashMap<String, Vec<Frame>>, cursor: Option<HCURSOR> }

type Loaded = (u64, String, Vec<Frame>);
/// Bộ ảnh đang dùng là của model nào, cỡ nào, pack.json ghi lúc nào (import lại cùng id thì giờ ghi đổi).
type Key = (String, u32, u32, Option<std::time::SystemTime>);

struct Overlay {
    hwnd: HWND, models: PathBuf, start: Instant, s: Settings, key: Option<Key>, active: Arc<AtomicBool>, timer: Option<HANDLE>,
    sheets: Option<Sheets>, pending: Option<Sheets>, load_id: Arc<AtomicU64>, load_tx: Sender<Loaded>, load_rx: Receiver<Loaded>,
    gpu: Option<GpuRig>, blender: PoseBlender, rt_skin: Option<f32>, rt_px: u32, rt_cursor: Option<HCURSOR>,
    brain: Brain, canvas: Option<Canvas>, sounds: HashMap<String, &'static [u8]>,
    look: Look, blank: HCURSOR, hot: Option<(i32, i32)>,
    shown: Option<(*const Frame, Option<(i32, i32)>, (i32, i32))>, visible: bool, clip: &'static str,
    left: bool, raw: (i32, i32), pos: (i32, i32), moved: u64, over: HWND, checked: u64, fullscreen: bool, dpi: u32,
    yaw: f32, look_yaw: f32, trail: (f32, f32), dodge: f32, hidden_since: Option<u64>, last_step: u64, phase_clip: &'static str, phase_ms: f32,
    band: Option<unsafe extern "system" fn(HWND, *mut u32) -> BOOL>,
}

impl Overlay {
    unsafe fn new(models: PathBuf, active: Arc<AtomicBool>) -> Result<Self> {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let inst: HINSTANCE = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst, lpszClassName: w!("PawsorPet"), ..Default::default() });
        let hwnd = CreateWindowExW(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("PawsorPet"), w!("idle"), WS_POPUP, 0, 0, 1, 1, None, None, Some(inst), None)?;
        HOTKEY_OK.store(RegisterHotKey(None, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'M' as u32).is_ok(), Relaxed);
        let blank = CreateCursor(Some(inst), BLANK_HOT.0, BLANK_HOT.1, 32, 32, [0xffu8; 128].as_ptr().cast(), [0u8; 128].as_ptr().cast())?;
        // hàm không có trong tài liệu: cho biết cửa sổ nằm ở tầng nào (menu Start ở tầng cao hơn mọi app thường)
        let band = GetProcAddress(GetModuleHandleW(w!("user32.dll"))?, s!("GetWindowBand")).map(|f| std::mem::transmute(f));
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let (mut dpi, mut dy) = (96, 96);
        let _ = GetDpiForMonitor(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST), MDT_EFFECTIVE_DPI, &mut dpi, &mut dy);
        let timer = CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, 0x001F_0003).ok();
        let (load_tx, load_rx) = channel();
        Ok(Overlay { hwnd, models, start: Instant::now(), s: Settings::default(), key: None, active, timer, sheets: None, pending: None, load_id: Default::default(), load_tx, load_rx,
            gpu: None, blender: PoseBlender::new(), rt_skin: None, rt_px: 144, rt_cursor: None,
            brain: Brain::new(0, |c| rig::clip_spec(c).ms), canvas: None, sounds: HashMap::new(), look: Look::Native, blank, hot: None, shown: None, visible: false, clip: "",
            left: false, raw: (0, 0), pos: (pt.x, pt.y), moved: 0, over: HWND::default(), checked: 0, fullscreen: false, dpi,
            yaw: std::f32::consts::FRAC_PI_4, look_yaw: 0., trail: (0., 0.), dodge: 0., hidden_since: None, last_step: 0, phase_clip: "", phase_ms: 0., band })
    }

    fn now(&self) -> u64 { self.start.elapsed().as_millis() as u64 }

    unsafe fn run(mut self, rx: Receiver<Msg>, on_hotkey: impl Fn()) {
        loop {
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                match m.message { WM_INPUT => self.input(m.lParam), WM_HOTKEY => on_hotkey(), _ => {} }
                DispatchMessageW(&m);
            }
            while let Ok(m) = rx.try_recv() {
                match m {
                    Msg::Apply(s) => self.apply(s),
                    Msg::Volume => if self.s.enabled { self.event(Ev::Volume) },
                    Msg::Quit => { self.look(Look::Native); return; }
                }
            }
            while let Ok((id, clip, frames)) = self.load_rx.try_recv() { if id == self.load_id.load(Relaxed) { self.loaded(clip, frames); } }
            let wait = if self.s.enabled { self.step() } else { INFINITE };
            if wait == INFINITE { MsgWaitForMultipleObjects(None, false, INFINITE, QS_ALLINPUT); }
            else if wait > 0 {
                let due = -(wait as i64) * 10_000;
                if let Some(h) = self.timer.filter(|&h| SetWaitableTimer(h, &due, 0, None, None, false).is_ok()) {
                    MsgWaitForMultipleObjects(Some(&[h]), false, INFINITE, QS_ALLINPUT);
                } else { MsgWaitForMultipleObjects(None, false, wait, QS_ALLINPUT); }
            } else if DwmFlush().is_err() { std::thread::sleep(std::time::Duration::from_millis(7)); }
        }
    }

    unsafe fn apply(&mut self, s: Settings) {
        let old = std::mem::replace(&mut self.s, s);
        if old.enabled != self.s.enabled {
            self.active.store(self.s.enabled, Relaxed);
            let dev = |flags, hwnd| RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, dwFlags: flags, hwndTarget: hwnd };
            let _ = RegisterRawInputDevices(&[if self.s.enabled { dev(RIDEV_INPUTSINK, self.hwnd) } else { dev(RIDEV_REMOVE, HWND::default()) }], size_of::<RAWINPUTDEVICE>() as u32);
            if !self.s.enabled { self.hide(); self.look(Look::Native); }
        }
        if old.keep_shapes != self.s.keep_shapes && self.look != Look::Native { let l = self.look; self.look(Look::Native); self.look(l); }
        self.shown = None;
        if self.s.enabled { self.load(); }
        if self.s.enabled && old.volume != self.s.volume { self.load_sounds(); }
    }

    unsafe fn load(&mut self) {
        if pack::is_builtin(&self.s.model) {
            let key = Some((self.s.model.clone(), self.s.size, self.dpi, None));
            if key == self.key { return; }
            self.key = key;
            self.load_sounds();
            self.load_id.fetch_add(1, Relaxed);
            self.pending = None;
            if let Some(old) = self.sheets.take() { if let Some(c) = old.cursor { let _ = DestroyCursor(c); } }
            if self.gpu.is_none() { self.gpu = GpuRig::new_wgl(); }
            let skin = match self.s.model.as_str() { "cam" => 1.0, "tom" => 2.0, "draco" => 3.0, _ => 0.0 };
            let px = (self.s.size * self.dpi / 96).clamp(64, 448);
            self.rt_skin = Some(skin);
            self.rt_px = px;
            self.canvas = Canvas::new(px as usize, ptr_pad(self.dpi));
            self.shown = None;
            if self.look == Look::CatCursor { self.look(Look::Native); }
            if let Some(c) = self.rt_cursor.take() { let _ = DestroyCursor(c); }
            if let Some(gpu) = &mut self.gpu {
                // Con trỏ phần cứng Windows (khi đè lên Start Menu / cửa sổ Admin) luôn dựng ở cỡ <= 64px để mọi driver GPU hiển thị ổn định, không bao giờ rơi về con trỏ ẩn
                let cpx = px.min(64);
                let n = cpx as usize;
                let mut buf = vec![0u32; n * n];
                let hot = rt_hot_at(cpx, std::f32::consts::FRAC_PI_4);
                let idle_pose = if skin > 2.5 { rig::eval_ferret_clip("idle", 0.0) } else { rig::eval_clip("idle", 0.0) };
                gpu.render(&idle_pose, std::f32::consts::FRAC_PI_4, skin, "", 0.0, &mut buf, n, true);
                if self.s.pointer != "off" {
                    let pk = (cpx as f32 / px as f32) * (self.dpi as f32 / 96.) * (self.s.pointer_size as f32 / 100.);
                    crate::rig_gl::draw_pointer(&mut buf, n, hot.0 as f32, hot.1 as f32, pk.max(0.6), &self.s.pointer, true);
                }
                self.rt_cursor = cursor::make(&buf, cpx as i32, hot);
            }
            self.brain.set_durations(|c| rig::clip_spec(c).ms);
            return;
        }
        self.rt_skin = None;
        let dir = self.models.join(&self.s.model);
        let key = Some((self.s.model.clone(), self.s.size, self.dpi, std::fs::metadata(dir.join("pack.json")).and_then(|m| m.modified()).ok()));
        if key == self.key { return; }
        let Ok(pack) = Pack::open(&dir) else { return };
        self.key = key;
        self.load_sounds();
        let px = (self.s.size * self.dpi / 96).min(pack.frame.max(320));
        let id = self.load_id.fetch_add(1, Relaxed) + 1;
        let (tx, cur, p) = (self.load_tx.clone(), self.load_id.clone(), pack.clone());
        self.pending = Some(Sheets { pack, px, clips: HashMap::new(), cursor: None });
        let me = GetCurrentThreadId();
        std::thread::spawn(move || {
            const FIRST: [&str; 5] = ["idle", "walk", "run", "left", "right"];
            let rest = p.clips.keys().map(String::as_str).filter(|c| !FIRST.contains(c));
            for c in FIRST.into_iter().filter(|c| p.clips.contains_key(*c)).chain(rest) {
                if cur.load(Relaxed) != id { return; }
                if let Ok(f) = p.frames(&dir, c, px) { let _ = tx.send((id, c.to_string(), f)); unsafe { let _ = PostThreadMessageW(me, WM_NULL, WPARAM(0), LPARAM(0)); } }
            }
        });
    }

    unsafe fn loaded(&mut self, clip: String, frames: Vec<Frame>) {
        if let Some(p) = &mut self.pending { p.clips.insert(clip, frames); } else if let Some(s) = &mut self.sheets { s.clips.insert(clip, frames); }
        if !self.pending.as_ref().is_some_and(|p| p.clips.contains_key("idle")) { return; }
        // bộ mới đã có dáng đứng: thay bộ cũ
        let mut new = self.pending.take().unwrap();
        let n = new.px as usize;
        let hot = new.hot_at(std::f32::consts::FRAC_PI_4);
        let mut px = vec![0; n * n];
        let idle = &new.clips["idle"];
        let idx = if new.pack.directions == 8 { new.pack.clips["idle"].frames as usize } else { 0 };
        idle[idx.min(idle.len() - 1)].draw(&mut px, n);
        new.cursor = cursor::make(&px, n as i32, hot);
        self.canvas = Canvas::new(n, ptr_pad(self.dpi));
        self.shown = None;
        if self.look == Look::CatCursor { self.look(Look::Native); }
        let same_model = self.sheets.as_ref().is_some_and(|old| old.pack.id == new.pack.id);
        if let Some(old) = self.sheets.replace(new) { if let Some(c) = old.cursor { let _ = DestroyCursor(c); } }
        let ms: HashMap<String, u64> = self.sheets.as_ref().unwrap().pack.clips.iter().map(|(k, c)| (k.clone(), c.ms)).collect();
        if same_model { self.brain.set_durations(move |c| ms.get(c).copied().unwrap_or(480)); }
        else { self.brain = Brain::new(self.now(), move |c| ms.get(c).copied().unwrap_or(480)); self.yaw = std::f32::consts::FRAC_PI_4; }
    }

    fn load_sounds(&mut self) {
        unsafe { let _ = windows::Win32::Media::Audio::PlaySoundW(None, None, windows::Win32::Media::Audio::SND_FLAGS(0)); } // dừng tiếng đang phát rồi mới giải phóng
        for (_, old) in self.sounds.drain() { drop(unsafe { Box::from_raw(old as *const [u8] as *mut [u8]) }); }
        if pack::is_builtin(&self.s.model) {
            for k in ["meow", "rage", "purr"] {
                if let Some(w) = pack::builtin_sound(&self.s.model, k) {
                    self.sounds.insert(k.into(), Box::leak(sound::scaled(w.to_vec(), self.s.volume).into_boxed_slice()));
                }
            }
            return;
        }
        let dir = self.models.join(&self.s.model);
        let Ok(p) = Pack::open(&dir) else { return };
        for (k, f) in p.sounds { if let Ok(w) = std::fs::read(dir.join(f)) { self.sounds.insert(k, Box::leak(sound::scaled(w, self.s.volume).into_boxed_slice())); } }
    }

    fn event(&mut self, e: Ev) { let now = self.now(); if let Some(s) = self.brain.on(e, now) { self.play(s); } }
    fn play(&self, s: &str) { if self.s.sound { if let Some(w) = self.sounds.get(s) { sound::play(w); } } }

    unsafe fn input(&mut self, l: LPARAM) {
        let mut r = RAWINPUT::default();
        let mut size = size_of::<RAWINPUT>() as u32;
        if GetRawInputData(HRAWINPUT(l.0 as _), RID_INPUT, Some((&raw mut r).cast()), &mut size, size_of::<RAWINPUTHEADER>() as u32) == u32::MAX { return; }
        let m = r.data.mouse;
        if m.usFlags.0 & 1 == 0 { self.raw.0 += m.lLastX; self.raw.1 += m.lLastY; }
        let (flags, data) = (m.Anonymous.Anonymous.usButtonFlags, m.Anonymous.Anonymous.usButtonData);
        let (l, r) = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { (Btn::Right, Btn::Left) } else { (Btn::Left, Btn::Right) };
        for (i, b) in [l, r, Btn::Middle, Btn::Back, Btn::Forward].into_iter().enumerate() {
            if flags >> (i * 2) & 1 == 1 { if b == Btn::Left { self.left = true; } self.event(Ev::Down(b)); }
            if flags >> (i * 2) & 2 == 2 { if b == Btn::Left { self.left = false; } self.event(Ev::Up(b)); }
        }
        if flags & 0x0400 != 0 { self.event(Ev::Wheel(data as i16 as i32)); }
    }

    /// Một nhịp. Trả về số ms được nghỉ; 0 = chờ nhịp màn hình kế tiếp.
    unsafe fn step(&mut self) -> u32 {
        let now = self.now();
        let mut ci = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
        if GetCursorInfo(&mut ci).is_err() { self.hide(); self.look(Look::Native); return 200; } // màn hình khoá, UAC Secure Desktop
        let pos = (ci.ptScreenPos.x, ci.ptScreenPos.y);
        let step_dx = (pos.0 - self.pos.0) as f32;
        let step_dy = (pos.1 - self.pos.1) as f32;
        let step_dist = step_dx.hypot(step_dy);
        if pos != self.pos { self.moved = now; }

        // tay vẫn đẩy mà con trỏ đứng im ở mép màn hình
        let raw = std::mem::take(&mut self.raw);
        let wall = |x: i32, y: i32| MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONULL).is_invalid();
        let push = |r: i32, still: bool, x: i32, y: i32| if r != 0 && still && wall(pos.0 + x, pos.1 + y) { r } else { 0 };
        let (dx, dy) = (push(raw.0, pos.0 == self.pos.0, raw.0.signum(), 0), push(raw.1, pos.1 == self.pos.1, 0, raw.1.signum()));
        if (dx, dy) != (0, 0) { self.event(Ev::Push(dx, dy)); }
        self.pos = pos;

        // lỡ mất tín hiệu nhả chuột (cửa sổ quyền admin) thì tự nhả
        let key = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON } else { VK_LBUTTON };
        if self.left && GetAsyncKeyState(key.0 as i32) >= 0 { self.left = false; self.event(Ev::Up(Btn::Left)); }

        let is = |id| LoadCursorW(None, id).is_ok_and(|c| c == ci.hCursor);
        let shape = if is(IDC_WAIT) || is(IDC_APPSTARTING) { Shape::Busy } else if is(IDC_HAND) { Shape::Hand } else if is(IDC_NO) { Shape::No } else { Shape::Normal };
        let file_drag = self.left && FindWindowW(w!("SysDragImage"), None).is_ok_and(|w| IsWindowVisible(w).as_bool());
        let lpos = (pos.0 * 96 / self.dpi.max(96) as i32, pos.1 * 96 / self.dpi.max(96) as i32);
        let (pose, snd) = self.brain.tick(now, &Sense { pos: lpos, shape, file_drag });
        if let Some(s) = snd { self.play(s); }

        let over = GetAncestor(WindowFromPoint(ci.ptScreenPos), GA_ROOT);
        let slow = now - self.checked >= 1000 || RELOADED.swap(false, Relaxed);
        if slow || over != self.over {
            self.fullscreen = self.s.pause_fullscreen && fullscreen_at(ci.ptScreenPos);
            let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
            self.over = over;
        }
        if slow {
            self.checked = now;
            if self.look != Look::Native && cursor::arrow_hotspot() != self.hot { let l = self.look; self.look = Look::Native; self.look(l); }
            let (mut dx, mut dy) = (96, 96);
            let _ = GetDpiForMonitor(MonitorFromPoint(ci.ptScreenPos, MONITOR_DEFAULTTONEAREST), MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
            if dx != self.dpi { self.dpi = dx; self.load(); } // shortcut: qua màn hình khác tỉ lệ thì nạp lại ảnh (mất vài giây), nên nhớ đệm nếu có người dùng 2 màn hình lệch tỉ lệ
        }

        // xoay mượt góc điểm bấm quanh chấm chuột theo hướng mặt (360° liên tục cho GPU, 8 hướng cho sprite)
        let dt = now.saturating_sub(self.last_step).clamp(1, 100) as f32 / 1000.;
        self.last_step = now;
        let target = if self.rt_skin.is_some() { pose.want_yaw } else { pose.dir as f32 * std::f32::consts::FRAC_PI_4 };
        let diff = (target - self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let tau = if self.rt_skin.is_some() { 0.055 } else { 0.040 };
        let turning = if diff.abs() < 0.003 { self.yaw = target; false } else { self.yaw += diff * (1. - (-dt / tau).exp()); true };

        let covered = self.band.is_some_and(|f| { let mut b = 0; !over.is_invalid() && f(over, &mut b).as_bool() && b > 1 })
            || is_above_overlay(self.hwnd, over);
        let want = if self.fullscreen { Look::Native } else if covered { Look::CatCursor } else { Look::Blank };
        // chữ I và mũi tên kéo giãn vẫn hiện thật nên tắt chấm ngắm và lùi mèo mượt ra xa (~48px) cho dễ nhìn chữ
        let real = self.s.keep_shapes && [IDC_IBEAM, IDC_CROSS, IDC_SIZEALL, IDC_SIZENESW, IDC_SIZENS, IDC_SIZENWSE, IDC_SIZEWE].into_iter().any(is);
        // Windows tạm giấu con trỏ theo từng phím gõ (Hide pointer while typing, vd. thanh search Chrome):
        // chỉ ẩn mèo khi con trỏ thực sự bị ẩn liên tục >= 450ms (xem video/game) và không đang đứng ở ô chữ I.
        let cursor_hidden = ci.flags.0 & CURSOR_SHOWING.0 == 0 && !real;
        let hide_for_cursor = if cursor_hidden {
            let since = *self.hidden_since.get_or_insert(now);
            now.saturating_sub(since) >= 450
        } else {
            self.hidden_since = None;
            false
        };
        if want != Look::Blank || hide_for_cursor || ci.flags.0 & CURSOR_SUPPRESSED.0 != 0 {
            self.hide();
            self.look(want);
            return if now - self.moved < 250 { 0 } else { 50 };
        }

        let target_dodge = if real { 1.0 } else { 0.0 };
        let dodge_tau = if real { 0.055 } else { 0.030 };
        let dodging = if (target_dodge - self.dodge).abs() < 0.005 { self.dodge = target_dodge; false } else { self.dodge += (target_dodge - self.dodge) * (1. - (-dt / dodge_tau).exp()); true };

        // Đầu liếc trước về hướng sắp quay (look-ahead) + thân mèo kéo trễ vật lý nhẹ (~10px max, mũi tên vẫn khóa cứng 0ms!)
        let look_target = if now - self.moved < 220 { (diff * 0.85).clamp(-0.55, 0.55) } else { 0.0 };
        let looking = if (look_target - self.look_yaw).abs() < 0.004 { self.look_yaw = look_target; false } else { self.look_yaw += (look_target - self.look_yaw) * (1. - (-dt / 0.042).exp()); true };
        let max_trail = 10.0 * (self.dpi as f32 / 96.0);
        if !real && self.dodge < 0.01 {
            let decay = (-dt / 0.028).exp();
            self.trail.0 = (self.trail.0 - step_dx * 0.45).clamp(-max_trail, max_trail) * decay;
            self.trail.1 = (self.trail.1 - step_dy * 0.45).clamp(-max_trail, max_trail) * decay;
        } else {
            self.trail = (0.0, 0.0);
        }
        let trailing = self.trail.0.abs() > 0.35 || self.trail.1.abs() > 0.35;

        let ptr_style = if self.s.pointer != "off" && !real { Some(self.s.pointer.as_str()) } else { None };
        let ptr_k = (self.dpi as f32 / 96.) * (self.s.pointer_size as f32 / 100.);
        let (ox, oy) = if self.dodge > 0.001 {
            let s = self.dpi as f32 / 96. * self.dodge;
            let bx = -self.yaw.sin();
            let px = if bx.abs() < 0.25 { 34. } else { bx * 42. };
            ((px * s).round() as i32, (28. * s).round() as i32)
        } else {
            (self.trail.0.round() as i32, self.trail.1.round() as i32)
        };

        // ---- Nhánh GPU thời gian thực (Gấu, Mèo Cam, Chinese Tom): đúng tần số quét màn hình + 360° + bước theo quãng đường ----
        if let Some(skin) = self.rt_skin {
            let Some(gpu) = &mut self.gpu else { return 50 };
            let spec = rig::clip_spec(pose.clip);
            let phase = if spec.looped && matches!(pose.clip, "walk" | "run") {
                if self.phase_clip != pose.clip { self.phase_clip = pose.clip; self.phase_ms = 0.; }
                // Bước chân bám quãng đường thực tế + chặn trần tần suất (walk <= 3.0, run <= 4.2 vòng/s) để chạy nhanh bật bước dài rõ nét, không rung chân nhỏ
                let (stride_u, max_rate) = if pose.clip == "run" { (2.0, 4.2) } else { (1.05, 3.0) };
                let stride_px = (stride_u * rig::PX * (self.rt_px as f32 / rig::F)).max(36.0);
                let loops = (step_dist / stride_px).clamp(dt * 0.45, dt * max_rate);
                self.phase_ms = (self.phase_ms + loops * spec.ms as f32) % spec.ms as f32;
                self.phase_ms
            } else {
                self.phase_clip = pose.clip;
                let raw = (now - pose.since) as f32;
                self.phase_ms = if spec.looped { raw % spec.ms as f32 } else { raw.min(spec.ms as f32) };
                self.phase_ms
            };
            let mut t = (phase / spec.ms as f32).clamp(0., 1.);
            if pose.reverse { t = 1.0 - t; }
            let (mut pose3d, blending) = self.blender.step_for(skin, pose.clip, t, dt);
            pose3d.hy = (pose3d.hy + self.look_yaw).clamp(-0.85, 0.85);
            let hot = rt_hot_at(self.rt_px, self.yaw);
            if let Some(canvas) = &mut self.canvas {
                let pad = canvas.pad as i32;
                let at = POINT { x: pos.0 - (hot.0 + pad) + ox, y: pos.1 - (hot.1 + pad) + oy };
                let ptr_hot = (hot.0 - ox, hot.1 - oy);
                let cat_n = canvas.cat_n;
                gpu.render(&pose3d, self.yaw, skin, spec.fx, t, &mut canvas.rt_buf, cat_n, true);
                canvas.present_gpu(self.hwnd, at, ptr_style.map(|st| (ptr_hot, ptr_k, st)));
            }
            if pose.clip != self.clip { self.clip = pose.clip; let _ = SetWindowTextW(self.hwnd, &HSTRING::from(pose.clip)); }
            if !self.visible { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); self.visible = true; }
            self.look(Look::Blank);
            return if now - self.moved < 250 || turning || looking || trailing || dodging || blending || !matches!(pose.clip, "idle" | "sit" | "sleep") { 0 }
                else if pose.clip == "sleep" { 50 } else { 33 };
        }

        // ---- Nhánh sprite (model người dùng tự import .zip/.png/.webp/.gif) ----
        let Some(sheets) = &self.sheets else { return 50 };
        let turning = turning && sheets.pack.directions == 8 && sheets.pack.reach != [0., 0.];
        let name = sheets.pack.nearest(pose.clip);
        let (name, frames) = sheets.clips.get_key_value(name).unwrap_or_else(|| sheets.clips.get_key_value("idle").unwrap());
        let c = &sheets.pack.clips[name];
        let t = if c.looped && matches!(pose.clip, "walk" | "run") {
            if self.phase_clip != pose.clip { self.phase_clip = pose.clip; self.phase_ms = 0.; }
            self.phase_ms = (self.phase_ms + dt * 1000. * pose.speed) % c.ms as f32;
            self.phase_ms as u64
        } else {
            self.phase_clip = pose.clip;
            self.phase_ms = (now - pose.since) as f32;
            now - pose.since
        };
        let mut i = if c.looped { t % c.ms * c.frames as u64 / c.ms } else { (t * c.frames as u64 / c.ms).min(c.frames as u64 - 1) } as u32;
        if pose.reverse { i = c.frames - 1 - i; }
        let frame = &frames[(i + if sheets.pack.directions == 8 { pose.dir as u32 * c.frames } else { 0 }) as usize];
        let hot = sheets.hot_at(self.yaw);
        let pad = self.canvas.as_ref().map_or(0, |c| c.pad as i32);
        let at = POINT { x: pos.0 - (hot.0 + pad) + ox, y: pos.1 - (hot.1 + pad) + oy };
        let ptr_hot = (hot.0 - ox, hot.1 - oy);
        let step = c.ms as u32 / c.frames;
        let rest = (step - (t % step.max(1) as u64) as u32).clamp(4, if pose.clip == "sleep" { 100 } else { 50 });
        let dot_hot = ptr_style.map(|_| ptr_hot);
        let next = (frame as *const Frame, dot_hot, (at.x, at.y));
        if let Some(canvas) = &mut self.canvas {
            match self.shown {
                Some(s) if s == next => {}
                Some((f, d, _)) if (f, d) == (next.0, next.1) => { let _ = UpdateLayeredWindow(self.hwnd, None, Some(&at), None, None, None, COLORREF(0), None, ULW_ALPHA); }
                _ => canvas.present(self.hwnd, frame, at, ptr_style.map(|st| (ptr_hot, ptr_k, st))),
            }
        }
        self.shown = Some(next);
        if pose.clip != self.clip { self.clip = pose.clip; let _ = SetWindowTextW(self.hwnd, &HSTRING::from(pose.clip)); } // để tests/desktop.py đọc được
        if !self.visible { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); self.visible = true; }
        self.look(Look::Blank); // mèo hiện rồi mới giấu mũi tên
        if now - self.moved < 250 || turning || dodging || step <= 40 { 0 } else { rest }
    }

    unsafe fn hide(&mut self) { if self.visible { let _ = ShowWindow(self.hwnd, SW_HIDE); self.visible = false; self.shown = None; } }

    fn look(&mut self, want: Look) {
        if want == self.look { return; }
        match want {
            Look::Blank => cursor::replace(self.blank, self.s.keep_shapes),
            Look::CatCursor if self.rt_skin.is_some() => match self.rt_cursor {
                Some(c) => cursor::replace(c, self.s.keep_shapes),
                None => cursor::restore(),
            },
            Look::CatCursor => match self.sheets.as_ref().and_then(|s| s.cursor) {
                Some(c) => cursor::replace(c, self.s.keep_shapes),
                None => cursor::restore(),
            },
            Look::Native => cursor::restore(),
        }
        self.look = want;
        self.hot = cursor::arrow_hotspot();
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            let _ = UnregisterHotKey(None, 1);
            if !self.hwnd.is_invalid() { let _ = DestroyWindow(self.hwnd); }
            if let Some(h) = self.timer.take() { let _ = CloseHandle(h); }
            if let Some(c) = self.rt_cursor.take() { let _ = DestroyCursor(c); }
            if !self.blank.is_invalid() { let _ = DestroyCursor(self.blank); }
        }
    }
}

fn rt_hot_at(px: u32, yaw: f32) -> (i32, i32) {
    let s = px as f32 / rig::F;
    let x = ((rig::AX + rig::REACH_X * yaw.sin()) * s).round() as i32;
    let y = ((rig::AY + rig::REACH_Y * yaw.cos()) * s).round() as i32;
    (x.clamp(0, px as i32 - 1), y.clamp(0, px as i32 - 1))
}

impl Sheets {
    fn hot_at(&self, yaw: f32) -> (i32, i32) {
        let s = self.px as f32 / self.pack.frame as f32;
        let (rx, ry) = if self.pack.directions == 8 { (self.pack.reach[0] * yaw.sin(), self.pack.reach[1] * yaw.cos()) } else { (0., 0.) };
        let x = ((self.pack.anchor[0] as f32 + rx) * s).round() as i32;
        let y = ((self.pack.anchor[1] as f32 + ry) * s).round() as i32;
        (x.clamp(0, self.px as i32 - 1), y.clamp(0, self.px as i32 - 1))
    }
}

/// Kiểm tra xem cửa sổ `over` (chỉ xét cửa sổ thực sự có WS_EX_TOPMOST như UAC không làm tối màn hình
/// hoặc app Admin Always-on-top) có đang nằm trên `overlay` theo Z-order dù đã gọi HWND_TOPMOST hay không.
unsafe fn is_above_overlay(overlay: HWND, over: HWND) -> bool {
    if over.is_invalid() || over == overlay { return false; }
    if GetWindowLongW(over, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 == 0 { return false; }
    let mut cur = overlay;
    for _ in 0..48 {
        let Ok(prev) = GetWindow(cur, GW_HWNDPREV) else { break };
        if prev.is_invalid() { break; }
        if prev == over { return true; }
        cur = prev;
    }
    false
}

/// App toàn màn hình (game, video, trình chiếu) đang nằm dưới con trỏ. Cửa sổ phóng to bình thường vẫn có thanh tiêu đề.
unsafe fn fullscreen_at(p: POINT) -> bool {
    let w = GetForegroundWindow();
    let (mut r, mut mi) = (RECT::default(), MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() });
    if w.is_invalid() || GetWindowRect(w, &mut r).is_err() || !GetMonitorInfoW(MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST), &mut mi).as_bool() { return false; }
    let m = mi.rcMonitor;
    if r.left > m.left || r.top > m.top || r.right < m.right || r.bottom < m.bottom || GetWindowLongW(w, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0 { return false; }
    let mut name = [0u16; 64];
    let n = GetClassNameW(w, &mut name) as usize;
    // nền desktop, Alt+Tab, Task View cũng phủ kín màn hình nhưng không phải app
    !["Progman", "WorkerW", "Windows.UI.Core.CoreWindow", "XamlExplorerHostIslandWindow", "ForegroundStaging", "MultitaskingViewFrame"].contains(&String::from_utf16_lossy(&name[..n]).as_str())
}

extern "system" fn wndproc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if matches!(m, WM_SETTINGCHANGE | WM_DISPLAYCHANGE | WM_THEMECHANGED | WM_DPICHANGED) { RELOADED.store(true, Relaxed); }
    unsafe { DefWindowProcW(h, m, w, l) }
}

fn ptr_pad(dpi: u32) -> usize { (48.0 * dpi as f32 / 96.0).ceil() as usize }

struct Canvas { dc: HDC, bmp: HBITMAP, old: HGDIOBJ, bits: *mut u32, n: usize, cat_n: usize, pad: usize, rt_buf: Vec<u32> }

impl Canvas {
    unsafe fn new(cat_n: usize, pad: usize) -> Option<Canvas> {
        let n = cat_n + pad * 2;
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: n as i32, biHeight: -(n as i32), biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let bmp = CreateDIBSection(None, &bi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        let dc = CreateCompatibleDC(None);
        let old = SelectObject(dc, bmp.into());
        Some(Canvas { dc, bmp, old, bits: bits.cast(), n, cat_n, pad, rt_buf: vec![0u32; cat_n * cat_n] })
    }

    unsafe fn present(&mut self, hwnd: HWND, f: &Frame, at: POINT, ptr: Option<((i32, i32), f32, &str)>) {
        let _ = GdiFlush();
        let px = std::slice::from_raw_parts_mut(self.bits, self.n * self.n);
        px.fill(0);
        f.draw_at(px, self.n, self.pad, self.pad);
        self.present_raw(hwnd, at, ptr);
    }

    unsafe fn present_gpu(&mut self, hwnd: HWND, at: POINT, ptr: Option<((i32, i32), f32, &str)>) {
        let _ = GdiFlush();
        let px = std::slice::from_raw_parts_mut(self.bits, self.n * self.n);
        px.fill(0);
        for y in 0..self.cat_n {
            let dst = (y + self.pad) * self.n + self.pad;
            let src = y * self.cat_n;
            px[dst..dst + self.cat_n].copy_from_slice(&self.rt_buf[src..src + self.cat_n]);
        }
        self.present_raw(hwnd, at, ptr);
    }

    unsafe fn present_raw(&mut self, hwnd: HWND, at: POINT, ptr: Option<((i32, i32), f32, &str)>) {
        let px = std::slice::from_raw_parts_mut(self.bits, self.n * self.n);
        if let Some(((cx, cy), k, style)) = ptr {
            crate::rig_gl::draw_pointer(px, self.n, (cx + self.pad as i32) as f32, (cy + self.pad as i32) as f32, k, style, true);
        }
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        let size = SIZE { cx: self.n as i32, cy: self.n as i32 };
        let _ = UpdateLayeredWindow(hwnd, None, Some(&at), Some(&size), Some(self.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA);
    }
}

impl Drop for Canvas { fn drop(&mut self) { unsafe { SelectObject(self.dc, self.old); let _ = DeleteObject(self.bmp.into()); let _ = DeleteDC(self.dc); } } }
