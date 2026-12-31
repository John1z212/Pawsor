//! On-screen pet overlay: a small transparent window that follows the cursor on its own thread.
use crate::{behavior::{Brain, Btn, Ev, Sense, Shape}, cursor, pack::{self, Frame, Pack}, pointer::{self, PointerCache, ScaledPointer}, rig::{self, PoseBlender}, rig_gl::GpuRig, settings::Settings, sound};
use std::{collections::HashMap, path::PathBuf, sync::{atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering::Relaxed}, mpsc::{channel, Receiver, Sender}, Arc}, time::{Instant, SystemTime}};
use windows::{core::*, Win32::{Foundation::*, Graphics::{Dwm::{DwmFlush, DwmSetWindowAttribute, DWMWA_EXCLUDED_FROM_PEEK}, Gdi::*}, System::{LibraryLoader::*, Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS}, Threading::{CreateWaitableTimerExW, GetCurrentProcess, GetCurrentThread, GetCurrentThreadId, SetProcessWorkingSetSize, SetThreadPriority, SetWaitableTimer, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, INFINITE, THREAD_PRIORITY_ABOVE_NORMAL}}, UI::{HiDpi::*, Input::{KeyboardAndMouse::*, *}, WindowsAndMessaging::*}}};

pub enum Msg { Apply(Settings), Volume, ShellReady, Quit }

pub static HOTKEY_OK: AtomicBool = AtomicBool::new(true);
static RELOADED: AtomicBool = AtomicBool::new(false); // Windows changed theme/display and may have reloaded the cursor
static TASKBAR_MSG: AtomicU32 = AtomicU32::new(0);
static WHEEL_DELTA: AtomicI32 = AtomicI32::new(0); // vertical wheel delta collected from all sources
static HWHEEL_DELTA: AtomicI32 = AtomicI32::new(0); // horizontal wheel delta (tilt-wheel / two-finger horizontal swipe)
static WHEEL_TID: AtomicU32 = AtomicU32::new(0);
const BLANK_HOT: (i32, i32) = (7, 23); // unusual hotspot ratio used to recognize our own blank cursor

pub struct Cat { tx: Sender<Msg>, stop: Arc<AtomicBool>, thread: u32, join: std::thread::JoinHandle<()> }

impl Cat {
    pub fn spawn(models: PathBuf, on_hotkey: impl Fn() + Send + 'static) -> Cat {
        let (tx, rx) = channel();
        let (id_tx, id_rx) = channel();
        let active = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let (vol, active_w, stop_w) = (tx.clone(), active.clone(), stop.clone());
        let join = std::thread::Builder::new().name("cat".into()).spawn(move || unsafe {
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
            let ov = Overlay::new(models, active).expect("failed to create overlay window");
            let _ = id_tx.send(GetCurrentThreadId());
            ov.run(rx, on_hotkey);
        }).unwrap();
        let thread = id_rx.recv().unwrap();
        sound::watch_volume(vol, active_w, stop_w, thread, || Msg::Volume);
        Cat { tx, stop, thread, join }
    }
    pub fn apply(&self, s: Settings) { self.send(Msg::Apply(s)); }
    pub fn refresh_shell(&self) { self.send(Msg::ShellReady); }
    fn send(&self, m: Msg) { let _ = self.tx.send(m); unsafe { let _ = PostThreadMessageW(self.thread, WM_NULL, WPARAM(0), LPARAM(0)); } }
    pub fn quit(self) {
        self.stop.store(true, Relaxed);
        self.send(Msg::Quit);
        let _ = self.join.join();
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BlankKind { Visible, PawsorBlank, AppBlank }

#[derive(Clone, Copy, PartialEq)]
enum Look { Native, Blank, CatCursor, PtrCursor }

struct Sheets { pack: Pack, px: u32, clips: HashMap<String, Vec<Frame>>, cursor: Option<HCURSOR> }

type Loaded = (u64, String, Vec<Frame>);
type Shown = (*const Frame, Option<(i32, i32)>, (i32, i32));
type PtrKey = (String, u32, u32, Option<SystemTime>, Option<SystemTime>);
type PtrDraw<'a> = ((i32, i32), f32, &'a str, Option<&'a ScaledPointer>);
/// Cache key identifying the active model ID, size, DPI, and pack.json mtime (re-importing the same ID bumps mtime).
type Key = (String, u32, u32, Option<SystemTime>);

struct Overlay {
    hwnd: HWND, data_dir: PathBuf, models: PathBuf, start: Instant, s: Settings, key: Option<Key>, ptr_key: Option<PtrKey>, ptr_cache: PointerCache, active: Arc<AtomicBool>, timer: Option<HANDLE>,
    sheets: Option<Sheets>, pending: Option<Sheets>, load_id: Arc<AtomicU64>, load_tx: Sender<Loaded>, load_rx: Receiver<Loaded>,
    gpu: Option<GpuRig>, blender: PoseBlender, rt_skin: Option<f32>, rt_px: u32, rt_cursor: Option<HCURSOR>, ptr_cursor: Option<HCURSOR>,
    brain: Brain, canvas: Option<Canvas>, sounds: HashMap<String, Vec<u8>>,
    look: Look, blank: HCURSOR, hot: Option<(i32, i32)>, last_hcur: HCURSOR, last_hcur_kind: BlankKind, last_hcur_shape: Shape, last_hcur_replaced: bool, last_hcur_precise: bool, last_real: bool,
    shown: Option<Shown>, visible: bool, clip: &'static str,
    left: bool, right: bool, swap_btn: bool, raw: (i32, i32), pos: (i32, i32), pos_valid: bool, moved: u64, over: HWND, over_pos: (i32, i32), over_checked: u64, over_band_above: bool, over_topmost: bool, mon_rect: RECT, file_drag: bool, drag_checked: u64, checked: u64, has_checked: bool, in_fullscreen: bool, fullscreen: bool, dpi: u32,
    pet_pos: (f32, f32), pet_vel: (f32, f32), chase_active: bool,
    yaw: f32, look_yaw: f32, look_yaw_vel: f32, look_roll: f32, look_roll_vel: f32, turn_rate_smooth: f32,
    trail: (f32, f32), dodge: f32, hidden_since: Option<u64>, last_step_at: Instant, phase_clip: &'static str, phase_ms: f32,
    hid_buf: Vec<u8>, hid_ppd: HashMap<isize, Vec<u8>>, tp_last: Option<(u64, i32, i32)>,
    last_raw_wheel: u64, last_tp_wheel: u64,
    wheel_hook: Option<(u32, std::thread::JoinHandle<()>)>,
    raise_over: HWND, raise_tries: u8, gl_warned: bool, gpu_retry_at: u64, gpu_fail_since: Option<u64>,
    on_battery: bool, power_checked: u64, sleep_trimmed: bool,
    hid_get_val: Option<unsafe extern "system" fn(i32, u16, u16, u16, *mut u32, *const u8, *const u8, u32) -> i32>,
    band: Option<unsafe extern "system" fn(HWND, *mut u32) -> BOOL>,
}

impl Overlay {
    unsafe fn new(models: PathBuf, active: Arc<AtomicBool>) -> Result<Self> {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let inst: HINSTANCE = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst, lpszClassName: w!("PawsorPet"), ..Default::default() });
        TASKBAR_MSG.store(RegisterWindowMessageW(w!("TaskbarCreated")), Relaxed);
        let hwnd = CreateWindowExW(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("PawsorPet"), w!("idle"), WS_POPUP, 0, 0, 1, 1, None, None, Some(inst), None)?;
        // Exclude overlay window from Windows Aero Peek so hovering taskbar previews never hides the pet
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_EXCLUDED_FROM_PEEK, &TRUE as *const BOOL as *const _, size_of::<BOOL>() as u32);
        HOTKEY_OK.store(RegisterHotKey(None, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'M' as u32).is_ok(), Relaxed);
        let blank = CreateCursor(Some(inst), BLANK_HOT.0, BLANK_HOT.1, 32, 32, [0xffu8; 128].as_ptr().cast(), [0u8; 128].as_ptr().cast())?;
        // undocumented API: reports the window's Z-order band (e.g. Start Menu sits above normal apps)
        let band = GetProcAddress(GetModuleHandleW(w!("user32.dll"))?, s!("GetWindowBand")).map(|f| std::mem::transmute(f));
        let hid_get_val = LoadLibraryW(w!("hid.dll")).ok()
            .and_then(|m| GetProcAddress(m, s!("HidP_GetUsageValue")))
            .map(|f| std::mem::transmute(f));
        let mut pt = POINT::default();
        let pos_valid = GetCursorPos(&mut pt).is_ok();
        let (mut dpi, mut dy) = (96u32, 96u32);
        let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        if GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dpi, &mut dy).is_err() || dpi < 48 { dpi = 96; }
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let mon_rect = if GetMonitorInfoW(mon, &mut mi).as_bool() { mi.rcMonitor } else { RECT::default() };
        let timer = CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, 0x001F_0003).ok();
        let (load_tx, load_rx) = channel();
        let data_dir = models.parent().map(PathBuf::from).unwrap_or_else(|| models.clone());
        let now_inst = Instant::now();
        Ok(Overlay { hwnd, data_dir, models, start: now_inst, s: Settings::default(), key: None, ptr_key: None, ptr_cache: PointerCache::default(), active, timer, sheets: None, pending: None, load_id: Default::default(), load_tx, load_rx,
            gpu: None, blender: PoseBlender::new(), rt_skin: None, rt_px: 144, rt_cursor: None, ptr_cursor: None,
            brain: Brain::new(0, |c| rig::clip_spec(c).ms), canvas: None, sounds: HashMap::new(), look: Look::Native, blank, hot: None, last_hcur: HCURSOR::default(), last_hcur_kind: BlankKind::Visible, last_hcur_shape: Shape::Normal, last_hcur_replaced: false, last_hcur_precise: false, last_real: false, shown: None, visible: false, clip: "",
            left: false, right: false, swap_btn: GetSystemMetrics(SM_SWAPBUTTON) != 0, raw: (0, 0), pos: (pt.x, pt.y), pos_valid, moved: 0, over: HWND::default(), over_pos: (i32::MIN, i32::MIN), over_checked: 0, over_band_above: false, over_topmost: false, mon_rect, file_drag: false, drag_checked: 0, checked: 0, has_checked: false, in_fullscreen: false, fullscreen: false, dpi,
            pet_pos: (pt.x as f32, pt.y as f32), pet_vel: (0.0, 0.0), chase_active: false,
            yaw: std::f32::consts::FRAC_PI_4, look_yaw: 0., look_yaw_vel: 0., look_roll: 0., look_roll_vel: 0., turn_rate_smooth: 0.,
            trail: (0., 0.), dodge: 0., hidden_since: None, last_step_at: now_inst, phase_clip: "", phase_ms: 0.,
            hid_buf: Vec::new(), hid_ppd: HashMap::new(), tp_last: None, last_raw_wheel: 0, last_tp_wheel: 0,
            wheel_hook: None, raise_over: HWND::default(), raise_tries: 0, gl_warned: false, gpu_retry_at: 0, gpu_fail_since: None, on_battery: false, power_checked: 0, sleep_trimmed: false, hid_get_val, band })
    }

    fn now(&self) -> u64 { self.start.elapsed().as_millis() as u64 }

    unsafe fn run(mut self, rx: Receiver<Msg>, on_hotkey: impl Fn()) {
        WHEEL_TID.store(GetCurrentThreadId(), Relaxed);
        loop {
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                match m.message { WM_INPUT => self.input(m.lParam), WM_HOTKEY => on_hotkey(), _ => {} }
                DispatchMessageW(&m);
            }
            let wd = WHEEL_DELTA.swap(0, Relaxed);
            if wd != 0 && self.s.enabled {
                // Avoid double-counting the same scroll if mouse RAWINPUT or Touchpad HID already fired within 35 ms
                let now = self.now();
                if should_accept_hook_wheel(now, self.last_raw_wheel, self.last_tp_wheel) {
                    self.event(Ev::Wheel(wd));
                }
            }
            let hwd = HWHEEL_DELTA.swap(0, Relaxed);
            if hwd != 0 && self.s.enabled {
                let now = self.now();
                if should_accept_hook_wheel(now, self.last_raw_wheel, self.last_tp_wheel) {
                    self.event(Ev::HWheel(hwd));
                }
            }
            while let Ok(m) = rx.try_recv() {
                match m {
                    Msg::Apply(s) => self.apply(s),
                    Msg::Volume => if self.s.enabled { self.event(Ev::Volume) },
                    Msg::ShellReady => {
                        RELOADED.store(true, Relaxed);
                        self.shown = None;
                        self.last_hcur = HCURSOR::default();
                        self.has_checked = false;
                    }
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
            let dev = |page, usage, flags, hwnd| RAWINPUTDEVICE { usUsagePage: page, usUsage: usage, dwFlags: flags, hwndTarget: hwnd };
            let devs = if self.s.enabled {
                // Register both Mouse (0x01/0x02) and Precision Touchpad (0x0D/0x05) to catch two-finger scrolls in Chrome/Direct Manipulation apps
                [dev(0x01, 0x02, RIDEV_INPUTSINK, self.hwnd), dev(0x0D, 0x05, RIDEV_INPUTSINK, self.hwnd)]
            } else {
                [dev(0x01, 0x02, RIDEV_REMOVE, HWND::default()), dev(0x0D, 0x05, RIDEV_REMOVE, HWND::default())]
            };
            let _ = RegisterRawInputDevices(&devs, size_of::<RAWINPUTDEVICE>() as u32);
            if self.s.enabled {
                self.start_wheel_hook();
            } else {
                self.stop_wheel_hook();
                self.tp_last = None;
                self.pos_valid = false;
                self.raw = (0, 0);
                self.left = false;
                self.right = false;
                self.hidden_since = None;
                self.hide(); self.look(Look::Native);
                // Release canvas DIBSection & WAV buffers while disabled to minimize idle RAM
                self.canvas = None;
                self.key = None;
                self.clear_sounds();
                let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
            }
        }
        if old.keep_shapes != self.s.keep_shapes && self.look != Look::Native { let l = self.look; self.look(Look::Native); self.look(l); }
        self.shown = None;
        if self.s.enabled {
            self.sync_pointer();
            self.sync_canvas_pad();
            self.load();
        }
        if self.s.enabled && (old.sound != self.s.sound || (self.s.sound && old.volume != self.s.volume)) { self.load_sounds(); }
    }

    fn desired_pad(&self) -> usize {
        if self.s.chase || self.effective_pointer() == "off" {
            0
        } else {
            ptr_pad(self.dpi, self.s.pointer_size)
        }
    }

    unsafe fn sync_canvas_pad(&mut self) {
        let pad = self.desired_pad();
        if let Some(c) = &self.canvas {
            if c.pad != pad {
                let cat_n = c.cat_n;
                self.canvas = Canvas::new(cat_n, pad);
                self.shown = None;
            }
        }
    }

    fn effective_pointer(&self) -> &str {
        if self.s.pointer == "custom" && !self.ptr_cache.has() { "cat" } else { self.s.pointer.as_str() }
    }

    /// Syncs the custom pointer image and rebuilds hardware cursors when style, size, image, or hotspot changes without reloading the model.
    unsafe fn sync_pointer(&mut self) {
        let mt = if self.s.pointer == "custom" { pointer::mtimes(&self.data_dir) } else { (None, None) };
        let prev_mt = self.ptr_key.as_ref().map(|k| (k.3, k.4));
        if self.s.pointer == "custom" && (prev_mt != Some(mt) || !self.ptr_cache.has()) {
            self.ptr_cache.set(pointer::load(&self.data_dir));
        }
        let eff = self.effective_pointer().to_string();
        let new_key = Some((eff, self.s.pointer_size, self.dpi, mt.0, mt.1));
        if new_key != self.ptr_key {
            self.ptr_key = new_key;
            self.shown = None;
            self.rebuild_hw_cursor();
        }
    }

    /// Rebuilds the Windows hardware cursor (<= 64 px, used over Start Menu / elevated windows or in Free Chase mode) for both built-in and custom models.
    unsafe fn rebuild_hw_cursor(&mut self) {
        let eff = self.effective_pointer().to_string();
        let prev_look = self.look;
        if matches!(prev_look, Look::CatCursor | Look::PtrCursor) { self.look(Look::Native); }
        if let Some(c) = self.ptr_cursor.take() { let _ = DestroyCursor(c); }
        if eff != "off" {
            let n = 64usize;
            let mut pbuf = vec![0u32; n * n];
            let pk = ((self.dpi as f32 / 96.0) * (self.s.pointer_size as f32 / 100.0)).clamp(0.5, 1.35);
            let sp = if eff == "custom" { self.ptr_cache.scaled(pk, true) } else { None };
            crate::rig_gl::draw_pointer(&mut pbuf, n, 32.0, 32.0, pk, &eff, sp, true);
            self.ptr_cursor = cursor::make(&pbuf, n as i32, (32, 32));
        }
        if let Some(skin) = self.rt_skin {
            if let Some(c) = self.rt_cursor.take() { let _ = DestroyCursor(c); }
            if let Some(gpu) = &mut self.gpu {
                let px = self.rt_px;
                let cpx = px.min(64);
                let hot = rt_hot_at(cpx, std::f32::consts::FRAC_PI_4);
                // Render directly at the current FBO size (self.rt_px) and downscale on CPU to 64px (~0.04ms)
                // to avoid resizing the OpenGL FBO back and forth (206 -> 64 -> 206) when switching models.
                let mut buf = if let Some(canvas) = &mut self.canvas {
                    let full_n = canvas.cat_n;
                    let idle_pose = rig::eval_skin_clip(skin, "idle", 0.0);
                    let (rim_c, rim_on) = crate::settings::rim_rgb(&self.s.rim_color);
                    gpu.set_appearance(crate::settings::eye_rgb(&self.s.eye_left), crate::settings::eye_rgb(&self.s.eye_right), rim_c, rim_on);
                    gpu.snap_yaw(std::f32::consts::FRAC_PI_4);
                    gpu.render(&idle_pose, std::f32::consts::FRAC_PI_4, skin, "", 0.0, &mut canvas.rt_buf, full_n, true);
                    let cn = cpx as usize;
                    let mut dst = vec![0u32; cn * cn];
                    for y in 0..cn {
                        let sy = (y * full_n / cn).min(full_n - 1);
                        for x in 0..cn {
                            let sx = (x * full_n / cn).min(full_n - 1);
                            dst[y * cn + x] = canvas.rt_buf[sy * full_n + sx];
                        }
                    }
                    dst
                } else {
                    let n = cpx as usize;
                    let mut dst = vec![0u32; n * n];
                    let idle_pose = rig::eval_skin_clip(skin, "idle", 0.0);
                    let (rim_c, rim_on) = crate::settings::rim_rgb(&self.s.rim_color);
                    gpu.set_appearance(crate::settings::eye_rgb(&self.s.eye_left), crate::settings::eye_rgb(&self.s.eye_right), rim_c, rim_on);
                    gpu.snap_yaw(std::f32::consts::FRAC_PI_4);
                    gpu.render(&idle_pose, std::f32::consts::FRAC_PI_4, skin, "", 0.0, &mut dst, n, true);
                    dst
                };
                if eff != "off" {
                    let pk = (cpx as f32 / px.max(1) as f32) * (self.dpi as f32 / 96.) * (self.s.pointer_size as f32 / 100.);
                    let sp = if eff == "custom" { self.ptr_cache.scaled(pk.max(0.5), true) } else { None };
                    crate::rig_gl::draw_pointer(&mut buf, cpx as usize, hot.0 as f32, hot.1 as f32, pk.max(0.6), &eff, sp, true);
                }
                self.rt_cursor = cursor::make(&buf, cpx as i32, hot);
            }
            if matches!(prev_look, Look::CatCursor | Look::PtrCursor) { self.look(prev_look); }
            return;
        }
        if self.sheets.as_ref().is_some_and(|s| s.clips.contains_key("idle")) {
            let sheets = self.sheets.as_mut().unwrap();
            if let Some(c) = sheets.cursor.take() { let _ = DestroyCursor(c); }
            let n = sheets.px as usize;
            let cpx = sheets.px.min(64) as usize;
            let chot = sheets.hot_at(std::f32::consts::FRAC_PI_4);
            let chot = ((chot.0 as usize * cpx / n.max(1)) as i32, (chot.1 as usize * cpx / n.max(1)) as i32);
            let mut full_px = vec![0u32; n * n];
            let idle = &sheets.clips["idle"];
            let idx = if sheets.pack.directions == 8 { sheets.pack.clips["idle"].frames as usize } else { 0 };
            idle[idx.min(idle.len() - 1)].draw(&mut full_px, n);
            let mut cbuf = if cpx == n {
                full_px
            } else {
                let mut dst = vec![0u32; cpx * cpx];
                for y in 0..cpx {
                    let sy = (y * n / cpx).min(n - 1);
                    for x in 0..cpx {
                        let sx = (x * n / cpx).min(n - 1);
                        dst[y * cpx + x] = full_px[sy * n + sx];
                    }
                }
                dst
            };
            if eff != "off" {
                let pk = (cpx as f32 / n.max(1) as f32) * (self.dpi as f32 / 96.) * (self.s.pointer_size as f32 / 100.);
                let sp = if eff == "custom" { self.ptr_cache.scaled(pk.max(0.5), true) } else { None };
                crate::rig_gl::draw_pointer(&mut cbuf, cpx, chot.0 as f32, chot.1 as f32, pk.max(0.6), &eff, sp, true);
            }
            if let Some(sheets) = &mut self.sheets {
                sheets.cursor = cursor::make(&cbuf, cpx as i32, chot);
            }
        }
        if matches!(prev_look, Look::CatCursor | Look::PtrCursor) { self.look(prev_look); }
    }

    unsafe fn load(&mut self) {
        let dir = self.models.join(&self.s.model);
        let custom_pack = if pack::is_builtin(&self.s.model) { None } else { Pack::open(&dir).ok() };
        let gpu_skin = if pack::is_builtin(&self.s.model) {
            pack::builtin_pack(&self.s.model).and_then(|p| p.gpu_skin_id())
        } else {
            custom_pack.as_ref().and_then(Pack::gpu_skin_id)
        };
        if let Some(skin) = gpu_skin {
            let mtime = if pack::is_builtin(&self.s.model) { None } else { std::fs::metadata(dir.join("pack.json")).and_then(|m| m.modified()).ok() };
            let key = Some((self.s.model.clone(), self.s.size, self.dpi, mtime));
            if key == self.key { return; }
            self.key = key;
            self.load_sounds();
            self.load_id.fetch_add(1, Relaxed);
            self.pending = None;
            if let Some(old) = self.sheets.take() { if let Some(c) = old.cursor { let _ = DestroyCursor(c); } }
            if self.gpu.is_none() { self.gpu = GpuRig::new_wgl(); }
            if self.gpu.is_none() {
                self.hide();
                self.look(Look::Native);
                let now = self.now();
                self.gpu_fail_since.get_or_insert(now);
            } else {
                self.gpu_fail_since = None;
            }
            let px = (self.s.size * self.dpi / 96).clamp(64, 448);
            self.rt_skin = Some(skin);
            self.rt_px = px;
            // Reuse the GDI Canvas when size and DPI are unchanged (avoids recreating the DIBSection on model switch)
            let pad = self.desired_pad();
            if self.canvas.as_ref().is_none_or(|c| c.cat_n != px as usize || c.pad != pad) {
                self.canvas = Canvas::new(px as usize, pad);
            }
            self.shown = None;
            self.rebuild_hw_cursor();
            self.brain.set_durations(|c| rig::clip_spec(c).ms);
            return;
        }
        self.rt_skin = None;
        let key = Some((self.s.model.clone(), self.s.size, self.dpi, std::fs::metadata(dir.join("pack.json")).and_then(|m| m.modified()).ok()));
        if key == self.key { return; }
        let Some(pack) = custom_pack else { return };
        self.key = key;
        self.load_sounds();
        let px = (self.s.size * self.dpi.max(96) / 96).min(pack.frame.max(320)).max(16);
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
        // new pack has its idle clip ready: swap out the old one
        let new = self.pending.take().unwrap();
        let n = new.px as usize;
        self.canvas = Canvas::new(n, self.desired_pad());
        self.shown = None;
        if self.look == Look::CatCursor { self.look(Look::Native); }
        let same_model = self.sheets.as_ref().is_some_and(|old| old.pack.id == new.pack.id);
        if let Some(old) = self.sheets.replace(new) { if let Some(c) = old.cursor { let _ = DestroyCursor(c); } }
        self.rebuild_hw_cursor();
        let ms: HashMap<String, u64> = self.sheets.as_ref().unwrap().pack.clips.iter().map(|(k, c)| (k.clone(), c.ms)).collect();
        if same_model { self.brain.set_durations(move |c| ms.get(c).copied().unwrap_or(480)); }
        else { self.brain = Brain::new(self.now(), move |c| ms.get(c).copied().unwrap_or(480)); self.yaw = std::f32::consts::FRAC_PI_4; }
    }

    fn clear_sounds(&mut self) {
        if !self.sounds.is_empty() {
            sound::stop();
            self.sounds.clear();
        }
    }

    fn load_sounds(&mut self) {
        self.clear_sounds();
        if !self.s.sound { return; }
        if pack::is_builtin(&self.s.model) {
            for k in ["meow", "rage", "purr"] {
                if let Some(w) = pack::builtin_sound(&self.s.model, k) {
                    let s = sound::scaled(w.to_vec(), self.s.volume);
                    if sound::is_valid_wav(&s) { self.sounds.insert(k.into(), s); }
                }
            }
            return;
        }
        let dir = self.models.join(&self.s.model);
        let Ok(p) = Pack::open(&dir) else { return };
        for (k, f) in p.sounds {
            if let Ok(w) = std::fs::read(dir.join(f)) {
                if sound::is_valid_wav(&w) {
                    self.sounds.insert(k, sound::scaled(w, self.s.volume));
                }
            }
        }
        // If a custom imported pack (e.g. single PNG/GIF) has no sounds of its own, fall back to the default sound set
        if self.sounds.is_empty() {
            for k in ["meow", "rage", "purr"] {
                if let Some(w) = pack::builtin_sound(pack::BUILTIN, k) {
                    let s = sound::scaled(w.to_vec(), self.s.volume);
                    if sound::is_valid_wav(&s) { self.sounds.insert(k.into(), s); }
                }
            }
        }
    }

    fn event(&mut self, e: Ev) { let now = self.now(); if let Some(s) = self.brain.on(e, now) { self.play(s); } }
    fn play(&self, s: &str) { if self.s.sound { if let Some(w) = self.sounds.get(s) { sound::play_owned(w.clone()); } } }

    unsafe fn input(&mut self, l: LPARAM) {
        let mut size = 0u32;
        if GetRawInputData(HRAWINPUT(l.0 as _), RID_INPUT, None, &mut size, size_of::<RAWINPUTHEADER>() as u32) != 0 || size == 0 { return; }
        let need = size as usize;
        if self.hid_buf.len() < need { self.hid_buf.resize(need, 0); }
        if GetRawInputData(HRAWINPUT(l.0 as _), RID_INPUT, Some(self.hid_buf.as_mut_ptr().cast()), &mut size, size_of::<RAWINPUTHEADER>() as u32) == u32::MAX { return; }
        let hdr = &*(self.hid_buf.as_ptr() as *const RAWINPUTHEADER);
        if hdr.dwType == RIM_TYPEMOUSE.0 {
            let r = &*(self.hid_buf.as_ptr() as *const RAWINPUT);
            let m = r.data.mouse;
            if m.usFlags.0 & 1 == 0 { self.raw.0 += m.lLastX; self.raw.1 += m.lLastY; }
            let (flags, data) = (m.Anonymous.Anonymous.usButtonFlags, m.Anonymous.Anonymous.usButtonData);
            let (l, r) = if self.swap_btn { (Btn::Right, Btn::Left) } else { (Btn::Left, Btn::Right) };
            for (i, b) in [l, r, Btn::Middle, Btn::Back, Btn::Forward].into_iter().enumerate() {
                if flags >> (i * 2) & 1 == 1 {
                    if b == Btn::Left { self.left = true; }
                    if b == Btn::Right { self.right = true; }
                    self.event(Ev::Down(b));
                }
                if flags >> (i * 2) & 2 == 2 {
                    if b == Btn::Left { self.left = false; }
                    if b == Btn::Right { self.right = false; }
                    self.event(Ev::Up(b));
                }
            }
            if flags & 0x0400 != 0 {
                let d = data as i16 as i32;
                if d != 0 {
                    self.last_raw_wheel = self.now();
                    self.event(Ev::Wheel(d));
                }
            } else if flags & 0x0800 != 0 {
                let d = data as i16 as i32;
                if d != 0 {
                    self.last_raw_wheel = self.now();
                    self.event(Ev::HWheel(d));
                }
            }
        } else if hdr.dwType == RIM_TYPEHID.0 {
            let hdev = hdr.hDevice;
            let raw_off = size_of::<RAWINPUTHEADER>() + 8; // dwSizeHid (4) + dwCount (4)
            if need >= raw_off {
                let sz_hid = u32::from_ne_bytes(self.hid_buf[size_of::<RAWINPUTHEADER>()..size_of::<RAWINPUTHEADER>() + 4].try_into().unwrap()) as usize;
                let cnt = u32::from_ne_bytes(self.hid_buf[size_of::<RAWINPUTHEADER>() + 4..raw_off].try_into().unwrap()) as usize;
                self.touchpad_hid(hdev, raw_off, sz_hid, cnt);
            }
        }
    }

    /// Reads raw HID reports directly from Windows Precision Touchpads (UsagePage 0x0D / Usage 0x05)
    /// to accurately detect two-finger scrolling even in Chrome and other Direct Manipulation apps.
    unsafe fn touchpad_hid(&mut self, hdev: HANDLE, off: usize, sz: usize, cnt: usize) {
        let Some(get_val) = self.hid_get_val else { return };
        if sz == 0 || cnt == 0 || sz.checked_mul(cnt).and_then(|n| off.checked_add(n)).is_none_or(|end| end > self.hid_buf.len()) { return; }
        let key = hdev.0 as isize;
        let ppd = self.hid_ppd.entry(key).or_insert_with(|| {
            let mut n = 0u32;
            let _ = GetRawInputDeviceInfoW(Some(hdev), RIDI_PREPARSEDDATA, None, &mut n);
            let mut v = vec![0u8; n as usize];
            if n > 0 && GetRawInputDeviceInfoW(Some(hdev), RIDI_PREPARSEDDATA, Some(v.as_mut_ptr().cast()), &mut n) != u32::MAX { v } else { Vec::new() }
        });
        if ppd.is_empty() { return; }
        let ppd_ptr = ppd.as_ptr();
        let now = self.now();
        let mut emit_v = 0i32;
        let mut emit_h = 0i32;
        for i in 0..cnt {
            let rep = self.hid_buf.as_ptr().add(off + i * sz);
            let mut fingers = 0u32;
            // HidP_Input = 0, Digitizer = 0x0D, ContactCount = 0x54
            // Per Microsoft Precision Touchpad spec (Hybrid mode): fingers == 0 is a continuation packet for contact #2 in the same frame -> do NOT clear tp_last
            let ok_cnt = get_val(0, 0x0D, 0, 0x54, &mut fingers, ppd_ptr, rep, sz as u32) >= 0;
            if !ok_cnt || fingers == 0 { continue; }
            if fingers < 2 {
                self.tp_last = None;
                continue;
            }
            let (mut x, mut y) = (0u32, 0u32);
            // Read contact #1 coordinates (LinkCollection = 1, fallback 0): GenericDesktop 0x01, X=0x30, Y=0x31
            let ok_y = get_val(0, 0x01, 1, 0x31, &mut y, ppd_ptr, rep, sz as u32) >= 0
                || get_val(0, 0x01, 0, 0x31, &mut y, ppd_ptr, rep, sz as u32) >= 0;
            let ok_x = get_val(0, 0x01, 1, 0x30, &mut x, ppd_ptr, rep, sz as u32) >= 0
                || get_val(0, 0x01, 0, 0x30, &mut x, ppd_ptr, rep, sz as u32) >= 0;
            if !ok_y && !ok_x { continue; }
            let (xi, yi) = (x as i32, y as i32);
            if let Some((lt, lx, ly)) = self.tp_last {
                if now.saturating_sub(lt) <= 180 {
                    let (dx, dy) = (xi - lx, yi - ly);
                    if dy.abs() >= dx.abs() && dy.abs() >= 3 { emit_v = dy; }
                    else if dx.abs() > dy.abs() && dx.abs() >= 3 { emit_h = dx; }
                }
            }
            self.tp_last = Some((now, xi, yi));
        }
        if emit_v != 0 {
            self.last_tp_wheel = now;
            self.event(Ev::Wheel(emit_v));
        } else if emit_h != 0 {
            self.last_tp_wheel = now;
            self.event(Ev::HWheel(emit_h));
        }
    }

    /// One simulation/render step. Returns ms to sleep, or 0 to wait for the next display vblank.
    unsafe fn step(&mut self) -> u32 {
        let now = self.now();
        let mut ci = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
        if GetCursorInfo(&mut ci).is_err() {
            self.pos_valid = false;
            self.hide();
            self.look(Look::Native);
            return 200;
        } // lock screen, pre-desktop logon transition, or UAC Secure Desktop
        let pos = (ci.ptScreenPos.x, ci.ptScreenPos.y);
        if !self.pos_valid {
            // Snap cleanly to the real cursor position when the interactive desktop becomes ready
            self.pos = pos;
            self.pet_pos = (pos.0 as f32, pos.1 as f32);
            self.pet_vel = (0.0, 0.0);
            self.trail = (0.0, 0.0);
            self.last_step_at = Instant::now();
            self.pos_valid = true;
            self.has_checked = false;
            self.shown = None;
        }
        let step_dx = (pos.0 - self.pos.0) as f32;
        let step_dy = (pos.1 - self.pos.1) as f32;
        let step_dist = step_dx.hypot(step_dy);
        if pos != self.pos { self.moved = now; }

        let reloaded = RELOADED.swap(false, Relaxed);
        let slow = !self.has_checked || now.saturating_sub(self.checked) >= 1000 || reloaded;
        // Refresh cached monitor rect & DPI immediately when cursor leaves the cached monitor or on display change
        let mut dpi_changed = false;
        if slow || pos.0 < self.mon_rect.left || pos.0 >= self.mon_rect.right || pos.1 < self.mon_rect.top || pos.1 >= self.mon_rect.bottom {
            let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let mon = MonitorFromPoint(ci.ptScreenPos, MONITOR_DEFAULTTONEAREST);
            if GetMonitorInfoW(mon, &mut mi).as_bool() {
                self.mon_rect = mi.rcMonitor;
            }
            let (mut dx, mut dy) = (96u32, 96u32);
            if GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy).is_ok() && dx >= 48 && dx != self.dpi {
                self.dpi = dx;
                dpi_changed = true;
                self.sync_pointer();
                self.sync_canvas_pad();
                self.load();
            }
        }
        let mr = self.mon_rect;
        // Fast O(1) screen-edge check using cached monitor rect; only calls MonitorFromPoint near monitor edges
        let wall = |x: i32, y: i32| {
            if x >= mr.left && x < mr.right && y >= mr.top && y < mr.bottom {
                false
            } else {
                MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONULL).is_invalid()
            }
        };
        // user keeps pushing while the cursor is pinned against a monitor edge
        let raw = std::mem::take(&mut self.raw);
        let push = |r: i32, still: bool, x: i32, y: i32| if r != 0 && still && wall(pos.0 + x, pos.1 + y) { r } else { 0 };
        let (dx, dy) = (push(raw.0, pos.0 == self.pos.0, raw.0.signum(), 0), push(raw.1, pos.1 == self.pos.1, 0, raw.1.signum()));
        if (dx, dy) != (0, 0) { self.event(Ev::Push(dx, dy)); }
        self.pos = pos;

        // release button state if an up event was missed (e.g. over an elevated window)
        let key_l = if self.swap_btn { VK_RBUTTON } else { VK_LBUTTON };
        let key_r = if self.swap_btn { VK_LBUTTON } else { VK_RBUTTON };
        if self.left && GetAsyncKeyState(key_l.0 as i32) >= 0 { self.left = false; self.event(Ev::Up(Btn::Left)); }
        if self.right && GetAsyncKeyState(key_r.0 as i32) >= 0 { self.right = false; self.event(Ev::Up(Btn::Right)); }

        // Microsecond-accurate frame delta eliminates integer-ms jitter on 120/144/165/240Hz displays
        let step_inst = Instant::now();
        let dt = step_inst.duration_since(self.last_step_at).as_secs_f32().clamp(0.0005, 0.05);
        self.last_step_at = step_inst;
        let dpi_s = self.dpi.max(96) as f32 / 96.0;

        // Free Chase mode: the pet tracks its own position and velocity to accelerate, curve, and stop beside the cursor
        let (draw_pos, pet_step_dist, chasing) = if self.s.chase {
            if !self.chase_active {
                self.pet_pos = (pos.0 as f32, pos.1 as f32);
                self.pet_vel = (0.0, 0.0);
                self.chase_active = true;
            }
            let (mut tx, mut ty) = (pos.0 as f32 - self.pet_pos.0, pos.1 as f32 - self.pet_pos.1);
            let mut dist = tx.hypot(ty);
            if dist > 1600.0 * dpi_s {
                let pull = (dist - 420.0 * dpi_s) / dist;
                self.pet_pos.0 += tx * pull;
                self.pet_pos.1 += ty * pull;
                tx = pos.0 as f32 - self.pet_pos.0;
                ty = pos.1 as f32 - self.pet_pos.1;
                dist = tx.hypot(ty);
            }
            let stop_dist = 46.0 * dpi_s;
            let spd_mul = match self.s.chase_speed { 1 => 0.62, 3 => 1.45, _ => 1.0 };
            if dist > stop_dist {
                let gap = dist - stop_dist;
                let want_spd = (gap * 6.8 * spd_mul).min(1250.0 * dpi_s * spd_mul);
                let want_vx = (tx / dist) * want_spd;
                let want_vy = (ty / dist) * want_spd;
                let tau_v = (0.085 / spd_mul.sqrt()).clamp(0.055, 0.12);
                let k = 1.0 - (-dt / tau_v).exp();
                self.pet_vel.0 += (want_vx - self.pet_vel.0) * k;
                self.pet_vel.1 += (want_vy - self.pet_vel.1) * k;
            } else {
                let k = (-dt / 0.055).exp();
                self.pet_vel.0 *= k;
                self.pet_vel.1 *= k;
                if self.pet_vel.0.hypot(self.pet_vel.1) < 8.0 * dpi_s { self.pet_vel = (0.0, 0.0); }
            }
            self.pet_pos.0 += self.pet_vel.0 * dt;
            self.pet_pos.1 += self.pet_vel.1 * dt;
            let spd = self.pet_vel.0.hypot(self.pet_vel.1);
            let moving = spd > 10.0 * dpi_s || dist > stop_dist + 4.0 * dpi_s;
            ((self.pet_pos.0.round() as i32, self.pet_pos.1.round() as i32), spd * dt, moving)
        } else {
            self.chase_active = false;
            self.pet_pos = (pos.0 as f32, pos.1 as f32);
            self.pet_vel = (0.0, 0.0);
            (pos, step_dist, false)
        };

        // Only query WindowFromPoint/GetAncestor/GetWindowBand when the cursor moved or every 120ms
        let refresh_over = slow || pos != self.over_pos || now.saturating_sub(self.over_checked) >= 120;
        let over = if refresh_over {
            self.over_pos = pos;
            self.over_checked = now;
            let w = GetAncestor(WindowFromPoint(ci.ptScreenPos), GA_ROOT);
            self.over_band_above = self.band.is_some_and(|f| { let mut b = 0; !w.is_invalid() && f(w, &mut b).as_bool() && b > 1 });
            self.over_topmost = !w.is_invalid() && w != self.hwnd && (GetWindowLongW(w, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0);
            w
        } else {
            self.over
        };
        if reloaded {
            self.last_hcur = HCURSOR::default();
            self.shown = None;
        }
        if slow || over != self.over {
            if self.s.pause_fullscreen || (ci.flags.0 & CURSOR_SHOWING.0 == 0) {
                self.in_fullscreen = fullscreen_at(ci.ptScreenPos);
                self.fullscreen = self.s.pause_fullscreen && self.in_fullscreen;
            } else {
                self.in_fullscreen = false;
                self.fullscreen = false;
            }
            if reloaded || self.over_topmost || over != self.over {
                let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
            }
            self.over = over;
        }
        if slow {
            self.has_checked = true;
            self.checked = now;
            self.swap_btn = GetSystemMetrics(SM_SWAPBUTTON) != 0;
            if self.power_checked == 0 || now.saturating_sub(self.power_checked) >= 10_000 {
                self.power_checked = now.max(1);
                let mut ps = SYSTEM_POWER_STATUS::default();
                if GetSystemPowerStatus(&mut ps).is_ok() {
                    self.on_battery = ps.ACLineStatus == 0;
                }
            }
            if self.look != Look::Native && cursor::arrow_hotspot() != self.hot { let l = self.look; self.look = Look::Native; self.look(l); }
        }

        // Only reclassify HCURSOR (LoadCursorW / GetIconInfo) when the system cursor handle actually changes (~18 syscalls saved per frame)
        if ci.hCursor != self.last_hcur {
            self.last_hcur = ci.hCursor;
            let is = |id| LoadCursorW(None, id).is_ok_and(|c| c == ci.hCursor);
            self.last_hcur_kind = classify_blank_cursor(ci.hCursor);
            self.last_hcur_shape = if is(IDC_WAIT) || is(IDC_APPSTARTING) { Shape::Busy } else if is(IDC_HAND) { Shape::Hand } else if is(IDC_NO) { Shape::No } else { Shape::Normal };
            self.last_hcur_replaced = self.last_hcur_kind == BlankKind::PawsorBlank
                || [IDC_ARROW, IDC_WAIT, IDC_UPARROW, IDC_NO, IDC_HAND, IDC_APPSTARTING, PCWSTR(32651 as _)].into_iter().any(is);
            self.last_hcur_precise = [IDC_IBEAM, IDC_CROSS, IDC_SIZEALL, IDC_SIZENESW, IDC_SIZENS, IDC_SIZENWSE, IDC_SIZEWE].into_iter().any(is);
        }
        let shape = self.last_hcur_shape;
        if !self.left {
            self.file_drag = false;
            self.drag_checked = 0;
        } else if self.drag_checked == 0 || now.saturating_sub(self.drag_checked) >= 50 {
            self.drag_checked = now.max(1);
            self.file_drag = FindWindowW(w!("SysDragImage"), None).is_ok_and(|w| IsWindowVisible(w).as_bool());
        }
        let file_drag = self.file_drag;
        let left_w = wall(pos.0 - 14, pos.1);
        let right_w = wall(pos.0 + 14, pos.1);
        let top_w = wall(pos.0, pos.1 - 14);
        let bot_w = wall(pos.0, pos.1 + 14);
        let corner = (left_w || right_w) && (top_w || bot_w);
        let lpos = (draw_pos.0 * 96 / self.dpi.max(96) as i32, draw_pos.1 * 96 / self.dpi.max(96) as i32);
        if dpi_changed { self.brain.reanchor_pos(lpos); }
        let (pose, snd) = self.brain.tick(now, &Sense { pos: lpos, shape, file_drag, allow_idle_play: !self.last_real, corner });
        if let Some(s) = snd { self.play(s); }

        // Smoothly rotate hotspot offset around the pointer according to facing direction (continuous 360 deg for GPU, 8-way for sprites)
        let target = if self.rt_skin.is_some() { pose.want_yaw } else { pose.dir as f32 * std::f32::consts::FRAC_PI_4 };
        let diff = (target - self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let tau = if self.rt_skin.is_some() { 0.055 } else { 0.040 };
        let turning = if diff.abs() < 0.003 { self.yaw = target; false } else { self.yaw += diff * (1. - (-dt / tau).exp()); true };

        let band_above = self.over_band_above;
        let mut above = !band_above && self.over_topmost && is_above_overlay(self.hwnd, over);
        // If covered by a normal topmost window (dock/top bar), proactively re-raise up to 3 times per window before falling back to the hardware cursor
        if above {
            if over != self.raise_over { self.raise_over = over; self.raise_tries = 0; }
            if self.raise_tries < 3 {
                self.raise_tries += 1;
                let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
                above = is_above_overlay(self.hwnd, over);
            }
        } else if over != self.raise_over {
            self.raise_over = HWND::default();
            self.raise_tries = 0;
        }
        let use_native_ptr = self.effective_pointer() == "off";
        let covered = band_above || above;
        let app_blank = self.last_hcur_kind == BlankKind::AppBlank;
        let raw_real = !app_blank && is_real_cursor(!ci.hCursor.is_invalid(), self.last_hcur_replaced, self.last_hcur_precise, self.s.keep_shapes);
        let showing = ci.flags.0 & CURSOR_SHOWING.0 != 0;
        let mouse_still = now.saturating_sub(self.moved) >= 180;
        let real = resolve_real_cursor(raw_real, self.last_real, showing, !ci.hCursor.is_invalid(), app_blank, mouse_still);
        self.last_real = real;
        // Hide the pet after 450 ms when an app intentionally sets a transparent cursor (video/game `cursor: none`)
        // or when Windows hides the cursor inside a fullscreen app (avoiding hiding during normal "Hide pointer while typing").
        let hide_signal = app_blank || (!showing && self.in_fullscreen);
        let cursor_hidden = hide_signal && !real;
        let hide_for_cursor = if cursor_hidden {
            let since = *self.hidden_since.get_or_insert(now);
            now.saturating_sub(since) >= 450
        } else {
            self.hidden_since = None;
            false
        };
        if self.fullscreen || covered || hide_for_cursor || ci.flags.0 & CURSOR_SUPPRESSED.0 != 0 {
            self.hide();
            let want = if self.fullscreen || use_native_ptr { Look::Native } else if covered { if self.s.chase { Look::PtrCursor } else { Look::CatCursor } } else { Look::Blank };
            self.look(want);
            let still_ms = now.saturating_sub(self.moved);
            return if still_ms < 250 { 0 } else if still_ms < 1000 { 50 } else { 200 };
        }

        let target_dodge = if real && !self.s.chase { 1.0 } else { 0.0 };
        let dodge_tau = if real { 0.055 } else { 0.030 };
        let dodging = if (target_dodge - self.dodge).abs() < 0.005 { self.dodge = target_dodge; false } else { self.dodge += (target_dodge - self.dodge) * (1. - (-dt / dodge_tau).exp()); true };

        // Spring-damped curious head look-ahead & tilt; in chase mode while resting beside the pointer, gaze toward the cursor
        let active_look = now.saturating_sub(self.moved) < 240 || chasing;
        let (look_target, roll_target) = if self.s.chase && !chasing {
            let (gx, gy) = (pos.0 as f32 - self.pet_pos.0, pos.1 as f32 - self.pet_pos.1);
            if gx.hypot(gy) > 6.0 {
                let gaze = gx.atan2(gy);
                let gdiff = (gaze - self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                ((gdiff * 0.72).clamp(-0.68, 0.68), (-gdiff * 0.24).clamp(-0.20, 0.20))
            } else { (0.0, 0.0) }
        } else if active_look {
            ((diff * 1.15).clamp(-0.72, 0.72), (-diff * 0.44).clamp(-0.29, 0.29))
        } else {
            (0.0, 0.0)
        };
        let acc_y = (look_target - self.look_yaw) * 175.0 - self.look_yaw_vel * 13.8;
        self.look_yaw_vel += acc_y * dt;
        self.look_yaw = (self.look_yaw + self.look_yaw_vel * dt).clamp(-0.78, 0.78);
        let acc_r = (roll_target - self.look_roll) * 150.0 - self.look_roll_vel * 12.6;
        self.look_roll_vel += acc_r * dt;
        self.look_roll = (self.look_roll + self.look_roll_vel * dt).clamp(-0.34, 0.34);
        let looking = (look_target - self.look_yaw).abs() > 0.004 || self.look_yaw_vel.abs() > 0.02
            || (roll_target - self.look_roll).abs() > 0.004 || self.look_roll_vel.abs() > 0.02;
        if !looking {
            self.look_yaw = look_target; self.look_yaw_vel = 0.0;
            self.look_roll = roll_target; self.look_roll_vel = 0.0;
        }
        let raw_turn_rate = if turning { (diff / tau).clamp(-10.0, 10.0) } else { 0.0 };
        self.turn_rate_smooth += (raw_turn_rate - self.turn_rate_smooth) * (1.0 - (-dt / 0.045).exp());
        if self.turn_rate_smooth.abs() < 0.01 && !turning { self.turn_rate_smooth = 0.0; }
        let speed_norm = ((pet_step_dist / dpi_s) / dt / 1150.0).clamp(0.0, 1.5);
        let max_trail = 13.0 * dpi_s;
        if !self.s.chase && !real && self.dodge < 0.01 {
            let decay = (-dt / 0.028).exp();
            self.trail.0 = (self.trail.0 - step_dx * 0.45).clamp(-max_trail, max_trail) * decay;
            self.trail.1 = (self.trail.1 - step_dy * 0.45).clamp(-max_trail, max_trail) * decay;
        } else {
            self.trail = (0.0, 0.0);
        }
        let trailing = self.trail.0.abs() > 0.35 || self.trail.1.abs() > 0.35;

        let show_ptr = !self.s.chase && !use_native_ptr && !real;
        let ptr_k = dpi_s * (self.s.pointer_size as f32 / 100.);
        let (ox, oy) = if self.s.chase {
            (0, 0)
        } else if pose.clip == "corner" {
            // When tucked into any screen corner (especially top corners), nudge the pet inward
            // so the head & "?" bubble remain fully visible while the click hotspot stays pinned to the corner.
            let cx = if left_w { (52.0 * dpi_s).round() as i32 } else if right_w { (-48.0 * dpi_s).round() as i32 } else { 0 };
            let cy = if top_w { (96.0 * dpi_s).round() as i32 } else if bot_w { (-12.0 * dpi_s).round() as i32 } else { 0 };
            (cx, cy)
        } else if self.dodge > 0.001 {
            let s = dpi_s * self.dodge;
            let bx = -self.yaw.sin();
            let px = if bx.abs() < 0.25 { 34. } else { bx * 42. };
            ((px * s).round() as i32, (28. * s).round() as i32)
        } else {
            (self.trail.0.round() as i32, self.trail.1.round() as i32)
        };
        let want_look = if use_native_ptr { Look::Native } else if self.s.chase { Look::PtrCursor } else { Look::Blank };

        // ---- Real-time GPU path (built-in 3D models & gpu_skin packs): native refresh rate + 360 deg + distance-driven stride ----
        if let Some(skin) = self.rt_skin {
            // Automatically recover the OpenGL context after early-logon startup, sleep, or a GPU driver reset
            if self.gpu.is_none() && now >= self.gpu_retry_at {
                self.gpu_retry_at = now + 500;
                self.gpu = GpuRig::new_wgl();
                if self.gpu.is_some() {
                    self.gpu_fail_since = None;
                    self.rebuild_hw_cursor();
                } else {
                    let since = *self.gpu_fail_since.get_or_insert(now);
                    if !self.gl_warned && now.saturating_sub(since) >= 5000 {
                        self.gl_warned = true;
                        std::thread::spawn(move || unsafe {
                            let title = w!("Pawsor - OpenGL 3.3 unavailable");
                            let body = w!("This display adapter or Remote Desktop session does not support OpenGL 3.3 required for built-in 3D models.\n\nYour native Windows cursor has been kept intact. Update your GPU driver or import a sprite model (.zip / .png / .gif) in Settings.");
                            let _ = MessageBoxW(None, body, title, MB_OK | MB_ICONWARNING | MB_SETFOREGROUND);
                        });
                    }
                }
            } else if self.gpu.as_ref().is_some_and(|g| !g.ensure_current()) {
                // Drop old WGL context & GL objects BEFORE constructing replacement so old_gpu::drop
                // never deletes the new context's freshly allocated GL IDs or unbinds the new context.
                self.gpu = None;
                self.gpu = GpuRig::new_wgl();
                if self.gpu.is_some() { self.rebuild_hw_cursor(); } else { self.gpu_retry_at = now + 500; }
            }
            let Some(gpu) = &mut self.gpu else {
                self.hide();
                self.look(Look::Native);
                return 200;
            };
            let ptr_style = if show_ptr { Some(if self.s.pointer == "custom" && !self.ptr_cache.has() { "cat" } else { self.s.pointer.as_str() }) } else { None };
            let spec = rig::clip_spec(pose.clip);
            let phase = if spec.looped && matches!(pose.clip, "walk" | "run") {
                if self.phase_clip != pose.clip { self.phase_clip = pose.clip; self.phase_ms = 0.; }
                // Drive footsteps by actual distance traveled and cap frequency (walk <= 3.0, run <= 4.2 cycles/s) for crisp strides without jitter
                let (stride_u, max_rate) = if pose.clip == "run" { (2.0, 4.2) } else { (1.05, 3.0) };
                let stride_px = (stride_u * rig::PX * (self.rt_px as f32 / rig::F)).max(36.0);
                let loops = (pet_step_dist / stride_px).clamp(dt * 0.45, dt * max_rate);
                self.phase_ms = (self.phase_ms + loops * spec.ms as f32) % spec.ms as f32;
                self.phase_ms
            } else if spec.looped && matches!(pose.clip, "roll" | "hroll") {
                // Continuously integrate scroll roll phase over dt and direction so reversing never jumps 180 deg
                let ms = spec.ms.max(1) as f32;
                if self.phase_clip != pose.clip { self.phase_clip = pose.clip; self.phase_ms = 0.; }
                let dir = if pose.reverse { -1.0 } else { 1.0 };
                self.phase_ms = (self.phase_ms + dir * dt * 1000.0).rem_euclid(ms);
                self.phase_ms
            } else {
                self.phase_clip = pose.clip;
                let raw = (now - pose.since) as f32;
                self.phase_ms = if spec.looped { raw % spec.ms as f32 } else { raw.min(spec.ms as f32) };
                self.phase_ms
            };
            let mut t = (phase / spec.ms as f32).clamp(0., 1.);
            if pose.reverse && !matches!(pose.clip, "roll" | "hroll") { t = 1.0 - t; }
            let (mut pose3d, blending) = self.blender.step_for(skin, pose.clip, t, dt);
            pose3d.hy = (pose3d.hy + self.look_yaw).clamp(-0.95, 0.95);
            pose3d.hr = (pose3d.hr + self.look_roll).clamp(-0.52, 0.52);
            let hot = rt_hot_at(self.rt_px, self.yaw);
            if let Some(canvas) = &mut self.canvas {
                let pad = canvas.pad as i32;
                let cat_n = canvas.cat_n;
                let (rim_c, rim_on) = crate::settings::rim_rgb(&self.s.rim_color);
                gpu.set_appearance(crate::settings::eye_rgb(&self.s.eye_left), crate::settings::eye_rgb(&self.s.eye_right), rim_c, rim_on);
                gpu.set_motion(speed_norm, self.turn_rate_smooth);
                let drawn_hot = gpu.render_pipelined(&pose3d, self.yaw, skin, spec.fx, t, &mut canvas.rt_buf, cat_n, dt, hot);
                let at = POINT { x: draw_pos.0 - (drawn_hot.0 + pad) + ox, y: draw_pos.1 - (drawn_hot.1 + pad) + oy };
                let ptr_hot = (drawn_hot.0 - ox, drawn_hot.1 - oy);
                if !self.s.pet_name.is_empty() && matches!(pose.clip, "idle" | "sit") {
                    crate::rig_gl::draw_name_tag(&mut canvas.rt_buf, cat_n, &self.s.pet_name, true);
                }
                // Borrow scaled custom pointer directly from ptr_cache (0 clones, 0 heap allocations per frame)
                let custom_sp = if ptr_style == Some("custom") { self.ptr_cache.scaled(ptr_k, true) } else { None };
                canvas.present_gpu(self.hwnd, at, ptr_style.map(|st| (ptr_hot, ptr_k, st, custom_sp)));
            }
            let settling = gpu.is_settling();
            let active_frame = now.saturating_sub(self.moved) < 420 || chasing || turning || looking || trailing || dodging || blending || settling || !matches!(pose.clip, "idle" | "sit" | "sleep");
            if pose.clip == "sleep" && !active_frame {
                if !self.sleep_trimmed {
                    self.sleep_trimmed = true;
                    let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
                }
            } else {
                self.sleep_trimmed = false;
            }
            if pose.clip != self.clip { self.clip = pose.clip; let _ = SetWindowTextW(self.hwnd, &HSTRING::from(pose.clip)); }
            if !self.visible { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); self.visible = true; }
            self.look(want_look);
            // Adaptive hardware-saving cadence:
            // - Active motion/clicks/scrolls: full native refresh rate (0 = DwmFlush 60..240Hz)
            // - Calm idle/sit breathing: ~26 FPS plugged in / ~18 FPS battery (instant 0ms wakeup on any WM_INPUT!)
            // - Deep sleep: ~13 FPS plugged in / ~9 FPS battery
            return if active_frame { 0 }
                else if pose.clip == "sleep" { if self.on_battery { 110 } else { 75 } }
                else if self.on_battery { 55 } else { 38 };
        }

        // ---- Sprite path (user-imported .zip/.png/.webp/.gif models): full comic FX, distance-driven stride, and procedural bounce ----
        let ptr_style = if show_ptr { Some(if self.s.pointer == "custom" && !self.ptr_cache.has() { "cat" } else { self.s.pointer.as_str() }) } else { None };
        let Some(sheets) = &self.sheets else { return 50 };
        let turning = turning && sheets.pack.directions == 8 && sheets.pack.reach != [0., 0.];
        let name = sheets.pack.nearest(pose.clip);
        let fallback_motion = name != pose.clip;
        let (name, frames) = sheets.clips.get_key_value(name).unwrap_or_else(|| sheets.clips.get_key_value("idle").unwrap());
        let c = &sheets.pack.clips[name];
        let spec = rig::clip_spec(pose.clip);
        let t = if c.looped && matches!(pose.clip, "walk" | "run") {
            if self.phase_clip != pose.clip { self.phase_clip = pose.clip; self.phase_ms = 0.; }
            let (stride_u, max_rate) = if pose.clip == "run" { (2.0, 4.2) } else { (1.05, 3.0) };
            let stride_px = (stride_u * rig::PX * (sheets.px as f32 / rig::F)).max(36.0);
            let loops = (pet_step_dist / stride_px).clamp(dt * 0.45, dt * max_rate);
            self.phase_ms = (self.phase_ms + loops * c.ms as f32) % c.ms as f32;
            self.phase_ms as u64
        } else {
            self.phase_clip = pose.clip;
            let raw = (now - pose.since) as f32;
            self.phase_ms = if spec.looped { raw % spec.ms.max(1) as f32 } else { raw.min(spec.ms as f32) };
            now - pose.since
        };
        let mut i = if c.looped { t % c.ms.max(1) * c.frames as u64 / c.ms.max(1) } else { (t * c.frames as u64 / c.ms.max(1)).min(c.frames as u64 - 1) } as u32;
        if pose.reverse { i = c.frames - 1 - i; }
        let frame = &frames[(i + if sheets.pack.directions == 8 { pose.dir as u32 * c.frames } else { 0 }) as usize];
        let mut fx_t = (self.phase_ms / spec.ms.max(1) as f32).clamp(0.0, 1.0);
        if pose.reverse { fx_t = 1.0 - fx_t; }
        // Only draw supplemental 2D FX for single-image/GIF packs missing the clip (avoid double-drawing over full sprite packs)
        let has_fx = fallback_motion && !spec.fx.is_empty() && !matches!(spec.fx, "idle" | "walk" | "sit");
        let show_tag = !self.s.pet_name.is_empty() && matches!(pose.clip, "idle" | "sit");
        // Add natural procedural bounce for single-image packs (PNG/GIF) during hops, runs, clicks, rolls, and dizzy spins
        let (bx, by) = if fallback_motion {
            let k = sheets.px as f32 / 144.0;
            let a = fx_t * std::f32::consts::TAU;
            match pose.clip {
                "hop" | "double" | "both" => (0, (-18.0 * a.sin().abs() * k).round() as i32),
                "run" => (0, (-10.0 * a.sin().abs() * k).round() as i32),
                "walk" => (0, (-5.0 * a.sin().abs() * k).round() as i32),
                "left" | "right" => (0, (5.0 * a.sin().max(0.0) * k).round() as i32),
                "roll" | "dizzy" | "rage" => ((5.0 * (a * 2.0).sin() * k).round() as i32, (-6.0 * a.sin().abs() * k).round() as i32),
                _ => (0, 0),
            }
        } else { (0, 0) };
        let hot = sheets.hot_at(self.yaw);
        let pad = self.canvas.as_ref().map_or(0, |c| c.pad as i32);
        let at = POINT { x: draw_pos.0 - (hot.0 + pad) + ox + bx, y: draw_pos.1 - (hot.1 + pad) + oy + by };
        let ptr_hot = (hot.0 - ox - bx, hot.1 - oy - by);
        let step = c.ms as u32 / c.frames.max(1);
        let rest = (step - (t % step.max(1) as u64) as u32).clamp(4, if pose.clip == "sleep" { 100 } else { 50 });
        let dot_hot = ptr_style.map(|_| ptr_hot);
        let next = (frame as *const Frame, dot_hot, (at.x, at.y));
        if let Some(canvas) = &mut self.canvas {
            let custom_sp = if ptr_style == Some("custom") { self.ptr_cache.scaled(ptr_k, true) } else { None };
            if has_fx || show_tag {
                let cat_n = canvas.cat_n;
                canvas.rt_buf.fill(0);
                frame.draw(&mut canvas.rt_buf, cat_n);
                if has_fx {
                    crate::rig_gl::draw_fx_custom(&mut canvas.rt_buf, cat_n, spec.fx, fx_t, self.yaw, true);
                }
                if show_tag {
                    crate::rig_gl::draw_name_tag(&mut canvas.rt_buf, cat_n, &self.s.pet_name, true);
                }
                canvas.present_gpu(self.hwnd, at, ptr_style.map(|st| (ptr_hot, ptr_k, st, custom_sp)));
                self.shown = None;
            } else {
                match self.shown {
                    Some(s) if s == next => {}
                    Some((f, d, _)) if (f, d) == (next.0, next.1) => { let _ = UpdateLayeredWindow(self.hwnd, None, Some(&at), None, None, None, COLORREF(0), None, ULW_ALPHA); }
                    _ => canvas.present(self.hwnd, frame, at, ptr_style.map(|st| (ptr_hot, ptr_k, st, custom_sp))),
                }
                self.shown = Some(next);
            }
        }
        if pose.clip != self.clip { self.clip = pose.clip; let _ = SetWindowTextW(self.hwnd, &HSTRING::from(pose.clip)); } // exposed for tests/desktop.py
        if !self.visible { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); self.visible = true; }
        self.look(want_look); // keep native arrow when pointer is off, or hardware pointer cursor in Free Chase mode
        if now.saturating_sub(self.moved) < 250 || chasing || turning || trailing || dodging || has_fx || fallback_motion && matches!(pose.clip, "walk" | "run" | "hop" | "double" | "both") || step <= 40 { 0 } else { rest }
    }

    unsafe fn hide(&mut self) {
        if self.visible {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
            self.visible = false;
            self.shown = None;
            if let Some(gpu) = &mut self.gpu { gpu.invalidate_pbo(); }
        }
    }

    fn look(&mut self, want: Look) {
        if want == self.look { return; }
        match want {
            Look::Blank => cursor::replace(self.blank, self.s.keep_shapes),
            Look::PtrCursor => match self.ptr_cursor {
                Some(c) => cursor::replace(c, self.s.keep_shapes),
                None => cursor::restore(),
            },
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
        self.last_hcur = HCURSOR::default();
    }
    /// Lightweight dedicated thread that only pumps GetMessageW for WH_MOUSE_LL; keeps its JoinHandle and joins cleanly on stop.
    fn start_wheel_hook(&mut self) {
        if self.wheel_hook.is_some() { return; }
        let (tx, rx) = channel();
        let Ok(handle) = std::thread::Builder::new().name("wheel-hook".into()).spawn(move || unsafe {
            let tid = GetCurrentThreadId();
            let hmod = GetModuleHandleW(None).ok().map(Into::into);
            let Ok(hk) = SetWindowsHookExW(WH_MOUSE_LL, Some(wheel_hook_proc), hmod, 0) else {
                let _ = tx.send(0u32);
                return;
            };
            // Force Win32 message queue creation BEFORE publishing tid so stop_wheel_hook's PostThreadMessageW never races.
            let mut msg = MSG::default();
            let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
            let _ = tx.send(tid);
            while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                DispatchMessageW(&msg);
            }
            let _ = UnhookWindowsHookEx(hk);
        }) else { return };
        match rx.recv() {
            Ok(tid) if tid != 0 => self.wheel_hook = Some((tid, handle)),
            _ => { let _ = handle.join(); }
        }
    }

    fn stop_wheel_hook(&mut self) {
        if let Some((tid, handle)) = self.wheel_hook.take() {
            for _ in 0..10 {
                if unsafe { PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0)) }.is_ok() { break; }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            let _ = handle.join();
        }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.clear_sounds();
        unsafe {
            self.stop_wheel_hook();
            let _ = UnregisterHotKey(None, 1);
            if !self.hwnd.is_invalid() { let _ = DestroyWindow(self.hwnd); }
            if let Some(h) = self.timer.take() { let _ = CloseHandle(h); }
            if let Some(c) = self.rt_cursor.take() { let _ = DestroyCursor(c); }
            if let Some(c) = self.ptr_cursor.take() { let _ = DestroyCursor(c); }
            if let Some(s) = self.sheets.take() { if let Some(c) = s.cursor { let _ = DestroyCursor(c); } }
            if let Some(p) = self.pending.take() { if let Some(c) = p.cursor { let _ = DestroyCursor(c); } }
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

/// Checks whether `over` (only considering true WS_EX_TOPMOST windows such as non-dimmed UAC dialogs
/// or elevated always-on-top apps) still sits above `overlay` in Z-order even after setting HWND_TOPMOST.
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

/// Detects a fullscreen app (game, video, presentation) under the cursor. Maximized windows still have a caption bar.
unsafe fn fullscreen_at(p: POINT) -> bool {
    let w = GetForegroundWindow();
    let (mut r, mut mi) = (RECT::default(), MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() });
    if w.is_invalid() || GetWindowRect(w, &mut r).is_err() || !GetMonitorInfoW(MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST), &mut mi).as_bool() { return false; }
    let m = mi.rcMonitor;
    if r.left > m.left || r.top > m.top || r.right < m.right || r.bottom < m.bottom || GetWindowLongW(w, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0 { return false; }
    let mut name = [0u16; 64];
    let n = GetClassNameW(w, &mut name) as usize;
    // Desktop wallpaper, Alt+Tab, and Task View also cover the monitor but are not fullscreen apps (direct UTF-16 comparison, 0 allocations)
    !is_desktop_shell_class(&name[..n])
}

fn is_desktop_shell_class(cls: &[u16]) -> bool {
    const SHELL: [&str; 6] = [
        "Progman", "WorkerW", "Windows.UI.Core.CoreWindow",
        "XamlExplorerHostIslandWindow", "ForegroundStaging", "MultitaskingViewFrame",
    ];
    SHELL.iter().any(|s| cls.len() == s.len() && cls.iter().zip(s.bytes()).all(|(&u, b)| u == b as u16))
}

extern "system" fn wndproc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let tb = TASKBAR_MSG.load(Relaxed);
    if (tb != 0 && m == tb) || matches!(m, WM_SETTINGCHANGE | WM_DISPLAYCHANGE | WM_THEMECHANGED | WM_DPICHANGED) {
        RELOADED.store(true, Relaxed);
    }
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// Ultra-light low-level mouse hook (~50ns, lock-free, allocation-free): captures vertical & horizontal scroll events
/// from every source (mice, two-finger touchpads, smooth-scroll drivers, browsers) that RAWINPUT might miss.
extern "system" fn wheel_hook_proc(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 && matches!(w.0 as u32, WM_MOUSEWHEEL | WM_MOUSEHWHEEL) {
        let info = unsafe { &*(l.0 as *const MSLLHOOKSTRUCT) };
        let delta = ((info.mouseData >> 16) as i16) as i32;
        if delta != 0 {
            if w.0 as u32 == WM_MOUSEHWHEEL { HWHEEL_DELTA.fetch_add(delta, Relaxed); }
            else { WHEEL_DELTA.fetch_add(delta, Relaxed); }
            let tid = WHEEL_TID.load(Relaxed);
            if tid != 0 { unsafe { let _ = PostThreadMessageW(tid, WM_NULL, WPARAM(0), LPARAM(0)); } }
        }
    }
    unsafe { CallNextHookEx(None, code, w, l) }
}

fn ptr_pad(dpi: u32, pointer_size: u32) -> usize {
    let k = (dpi as f32 / 96.0) * (pointer_size as f32 / 100.0).max(0.80);
    (38.0 * k).ceil() as usize
}

struct Canvas { dc: HDC, bmp: HBITMAP, old: HGDIOBJ, bits: *mut u32, n: usize, cat_n: usize, pad: usize, rt_buf: Vec<u32>, dirty_ptr: Option<(usize, usize, usize, usize)> }

impl Canvas {
    unsafe fn new(cat_n: usize, pad: usize) -> Option<Canvas> {
        let n = cat_n + pad * 2;
        if n == 0 { return None; }
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: n as i32, biHeight: -(n as i32), biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let bmp = CreateDIBSection(None, &bi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        let dc = CreateCompatibleDC(None);
        if bits.is_null() || dc.is_invalid() {
            if !dc.is_invalid() { let _ = DeleteDC(dc); }
            let _ = DeleteObject(bmp.into());
            return None;
        }
        let old = SelectObject(dc, bmp.into());
        let px = std::slice::from_raw_parts_mut(bits as *mut u32, n * n);
        px.fill(0);
        Some(Canvas { dc, bmp, old, bits: bits.cast(), n, cat_n, pad, rt_buf: vec![0u32; cat_n * cat_n], dirty_ptr: None })
    }

    unsafe fn present(&mut self, hwnd: HWND, f: &Frame, at: POINT, ptr: Option<PtrDraw<'_>>) {
        let px = std::slice::from_raw_parts_mut(self.bits, self.n * self.n);
        px.fill(0);
        f.draw_at(px, self.n, self.pad, self.pad);
        self.dirty_ptr = Some((0, 0, self.n, self.n));
        self.present_raw(hwnd, at, ptr);
    }

    unsafe fn present_gpu(&mut self, hwnd: HWND, at: POINT, ptr: Option<PtrDraw<'_>>) {
        let px = std::slice::from_raw_parts_mut(self.bits, self.n * self.n);
        // Only clear pixels from the previous pointer's dirty box that fell in the outer pad margin
        // (the inner [pad..pad+cat_n] square is immediately overwritten below -> up to 300x fewer bytes zeroed!)
        if let Some((x0, y0, x1, y1)) = self.dirty_ptr.take() {
            let inner_min = self.pad;
            let inner_max = self.pad + self.cat_n;
            if x0 < inner_min || x1 > inner_max || y0 < inner_min || y1 > inner_max {
                for y in y0..y1 {
                    let row = y * self.n;
                    if y < inner_min || y >= inner_max {
                        px[row + x0..row + x1].fill(0);
                    } else {
                        if x0 < inner_min { px[row + x0..row + inner_min.min(x1)].fill(0); }
                        if x1 > inner_max { px[row + inner_max.max(x0)..row + x1].fill(0); }
                    }
                }
            }
        }
        for y in 0..self.cat_n {
            let dst = (y + self.pad) * self.n + self.pad;
            let src = y * self.cat_n;
            px[dst..dst + self.cat_n].copy_from_slice(&self.rt_buf[src..src + self.cat_n]);
        }
        self.present_raw(hwnd, at, ptr);
    }

    unsafe fn present_raw(&mut self, hwnd: HWND, at: POINT, ptr: Option<PtrDraw<'_>>) {
        let px = std::slice::from_raw_parts_mut(self.bits, self.n * self.n);
        if let Some(((cx, cy), k, style, custom)) = ptr {
            let px_cx = cx + self.pad as i32;
            let px_cy = cy + self.pad as i32;
            let rad = custom.map_or_else(
                || (46.0 * k).ceil() as i32,
                |sp| (sp.w.max(sp.h) as i32) + 4,
            );
            let x0 = (px_cx - rad).clamp(0, self.n as i32) as usize;
            let y0 = (px_cy - rad).clamp(0, self.n as i32) as usize;
            let x1 = (px_cx + rad + 1).clamp(0, self.n as i32) as usize;
            let y1 = (px_cy + rad + 1).clamp(0, self.n as i32) as usize;
            if x0 < x1 && y0 < y1 {
                self.dirty_ptr = Some((x0, y0, x1, y1));
            }
            crate::rig_gl::draw_pointer(px, self.n, px_cx as f32, px_cy as f32, k, style, custom, true);
        }
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        let size = SIZE { cx: self.n as i32, cy: self.n as i32 };
        let _ = UpdateLayeredWindow(hwnd, None, Some(&at), Some(&size), Some(self.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA);
    }
}

impl Drop for Canvas { fn drop(&mut self) { unsafe { SelectObject(self.dc, self.old); let _ = DeleteObject(self.bmp.into()); let _ = DeleteDC(self.dc); } } }

fn is_pawsor_blank_hot(x: i32, y: i32) -> bool {
    x >= 1 && y >= 2 * x && (x * BLANK_HOT.1 - y * BLANK_HOT.0).abs() <= 30
}

/// Classifies `hcur` as `Visible`, `PawsorBlank` (transparent + 7:23 hotspot ratio),
/// or `AppBlank` (transparent cursor set by another app to hide the pointer).
unsafe fn classify_blank_cursor(hcur: HCURSOR) -> BlankKind {
    if hcur.is_invalid() { return BlankKind::Visible; }
    let mut info = ICONINFO::default();
    if GetIconInfo(HICON(hcur.0), &mut info).is_err() { return BlankKind::Visible; }
    let hot = (info.xHotspot as i32, info.yHotspot as i32);
    let mut blank = false;
    if info.hbmColor.is_invalid() && !info.hbmMask.is_invalid() {
        let mut bm = BITMAP::default();
        if GetObjectW(info.hbmMask.into(), size_of::<BITMAP>() as i32, Some((&raw mut bm).cast())) != 0
            && bm.bmWidth > 0 && bm.bmHeight >= 2 && bm.bmHeight % 2 == 0 && bm.bmWidthBytes > 0
        {
            let half_h = (bm.bmHeight / 2) as usize;
            let stride = bm.bmWidthBytes as usize;
            let total = stride * (bm.bmHeight as usize);
            if total <= 16_384 {
                let mut bits = vec![0u8; total];
                if GetBitmapBits(info.hbmMask, total as i32, bits.as_mut_ptr().cast()) as usize == total {
                    let row_bytes = (bm.bmWidth as usize) / 8;
                    let rem_bits = (bm.bmWidth as usize) % 8;
                    let rem_mask = if rem_bits == 0 { 0u8 } else { !((1u8 << (8 - rem_bits)) - 1) };
                    blank = (0..half_h).all(|y| {
                        let and_row = &bits[y * stride..y * stride + stride];
                        let xor_row = &bits[(y + half_h) * stride..(y + half_h) * stride + stride];
                        and_row[..row_bytes].iter().all(|&b| b == 0xFF)
                            && (rem_bits == 0 || (and_row[row_bytes] & rem_mask) == rem_mask)
                            && xor_row[..row_bytes].iter().all(|&b| b == 0x00)
                            && (rem_bits == 0 || (xor_row[row_bytes] & rem_mask) == 0x00)
                    });
                }
            }
        }
    } else if !info.hbmColor.is_invalid() {
        // Handle Windows Accessibility Pointer Size > 1 or apps converting blank cursors to 32-bit ARGB.
        // Legacy 32bpp non-alpha masked cursors have all alpha == 0 with non-zero RGB or cleared AND mask bits,
        // so require all RGBA bytes == 0 AND all AND mask bits == 1 before treating as transparent.
        let mut bm = BITMAP::default();
        if GetObjectW(info.hbmColor.into(), size_of::<BITMAP>() as i32, Some((&raw mut bm).cast())) != 0
            && bm.bmBitsPixel == 32 && bm.bmWidth > 0 && bm.bmHeight > 0 && bm.bmWidthBytes > 0
        {
            let total = (bm.bmWidthBytes as usize) * (bm.bmHeight as usize);
            if total <= 262_144 {
                let mut bits = vec![0u8; total];
                if GetBitmapBits(info.hbmColor, total as i32, bits.as_mut_ptr().cast()) as usize == total
                    && bits.iter().all(|&b| b == 0)
                {
                    if info.hbmMask.is_invalid() {
                        blank = true;
                    } else {
                        let mut mbm = BITMAP::default();
                        if GetObjectW(info.hbmMask.into(), size_of::<BITMAP>() as i32, Some((&raw mut mbm).cast())) != 0
                            && mbm.bmWidth == bm.bmWidth && mbm.bmHeight >= bm.bmHeight && mbm.bmWidthBytes > 0
                        {
                            let mstride = mbm.bmWidthBytes as usize;
                            let mtotal = mstride * (bm.bmHeight as usize);
                            if mtotal <= 32_768 {
                                let mut mbits = vec![0u8; mtotal];
                                if GetBitmapBits(info.hbmMask, mtotal as i32, mbits.as_mut_ptr().cast()) as usize == mtotal {
                                    let row_bytes = (bm.bmWidth as usize) / 8;
                                    let rem_bits = (bm.bmWidth as usize) % 8;
                                    let rem_mask = if rem_bits == 0 { 0u8 } else { !((1u8 << (8 - rem_bits)) - 1) };
                                    blank = (0..bm.bmHeight as usize).all(|y| {
                                        let row = &mbits[y * mstride..y * mstride + mstride];
                                        row[..row_bytes].iter().all(|&b| b == 0xFF)
                                            && (rem_bits == 0 || (row[row_bytes] & rem_mask) == rem_mask)
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if !info.hbmMask.is_invalid() { let _ = DeleteObject(info.hbmMask.into()); }
    if !info.hbmColor.is_invalid() { let _ = DeleteObject(info.hbmColor.into()); }
    if !blank { BlankKind::Visible }
    else if is_pawsor_blank_hot(hot.0, hot.1) { BlankKind::PawsorBlank }
    else { BlankKind::AppBlank }
}

/// Real cursors that should stay visible (without drawing the pet pointer on top):
/// precision system cursors (I-beam / resize when keep_shapes is on) AND custom third-party app cursors (e.g. Figma/Maps/brushes).
fn is_real_cursor(valid: bool, replaced_sys: bool, precise_sys: bool, keep_shapes: bool) -> bool {
    let foreign = valid && !replaced_sys && !precise_sys;
    foreign || (keep_shapes && precise_sys)
}

/// Stabilizes real-cursor dodging while typing (cursor still): prevents the pet from bouncing
/// when Windows clears CURSOR_SHOWING, reports hCursor=NULL, or an app flickers between I-beam and arrow on keystrokes.
fn resolve_real_cursor(raw_real: bool, prev_real: bool, showing: bool, valid_hcur: bool, app_blank: bool, mouse_still: bool) -> bool {
    if raw_real { return true; }
    if app_blank { return false; }
    if prev_real && (!showing || !valid_hcur || mouse_still) { return true; }
    false
}

/// Accepts a WH_MOUSE_LL wheel event only if neither mouse RAWINPUT nor Touchpad HID fired within the last 35 ms.
fn should_accept_hook_wheel(now: u64, last_raw: u64, last_tp: u64) -> bool {
    now.saturating_sub(last_raw) > 35 && now.saturating_sub(last_tp) > 35
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foreign_and_precise_cursors_avoid_double_pointer() {
        assert!(!is_real_cursor(true, true, false, true)); // standard arrow replaced by Pawsor -> draw pet pointer
        assert!(is_real_cursor(true, false, true, true));  // I-beam / resize with keep_shapes on -> real cursor
        assert!(!is_real_cursor(true, false, true, false)); // I-beam with keep_shapes off -> replaced by Pawsor
        assert!(is_real_cursor(true, false, false, true)); // foreign app cursor (Figma/Maps/brush) -> real cursor
        assert!(is_real_cursor(true, false, false, false)); // foreign cursor stays real even when keep_shapes is off
        assert!(!is_real_cursor(false, false, false, true)); // null handle -> not treated as foreign cursor
        // While stationary in a text field (prev_real=true), keystrokes causing CURSOR_SHOWING=0 / hCursor=NULL / arrow flicker keep real=true
        assert!(resolve_real_cursor(false, true, false, false, false, false));
        assert!(resolve_real_cursor(false, true, true, true, false, true));
        // Once the user actually moves the mouse out of the text field -> immediately release back to false
        assert!(!resolve_real_cursor(false, true, true, true, false, false));
        // App sets a transparent cursor (video/game) -> do not hold real=true so auto-hide triggers after 450ms
        assert!(!resolve_real_cursor(false, true, true, true, true, true));
    }

    #[test]
    fn blank_cursor_copy_is_recognized_without_gdi_leak() {
        use windows::Win32::System::Threading::{GetCurrentProcess, GetGuiResources, GR_GDIOBJECTS};
        for (x, y) in [(7, 23), (5, 15), (11, 35), (14, 46)] {
            assert!(is_pawsor_blank_hot(x, y), "({x},{y}) should match Pawsor blank hotspot");
        }
        for (x, y) in [(0, 0), (1, 1), (16, 16)] {
            assert!(!is_pawsor_blank_hot(x, y), "({x},{y}) should not match Pawsor blank hotspot");
        }
        unsafe {
            let inst: HINSTANCE = GetModuleHandleW(None).unwrap().into();
            let blank = CreateCursor(Some(inst), BLANK_HOT.0, BLANK_HOT.1, 32, 32, [0xffu8; 128].as_ptr().cast(), [0u8; 128].as_ptr().cast()).unwrap();
            let copy = HCURSOR(CopyIcon(HICON(blank.0)).unwrap().0);
            let scaled_blank = CreateCursor(Some(inst), 5, 15, 32, 32, [0xffu8; 128].as_ptr().cast(), [0u8; 128].as_ptr().cast()).unwrap();
            let app_hidden = CreateCursor(Some(inst), 0, 0, 32, 32, [0xffu8; 128].as_ptr().cast(), [0u8; 128].as_ptr().cast()).unwrap();
            let mut vis_and = [0xffu8; 128];
            vis_and[0] = 0x7f;
            let visible_mono = CreateCursor(Some(inst), 16, 16, 32, 32, vis_and.as_ptr().cast(), [0u8; 128].as_ptr().cast()).unwrap();
            assert_eq!(classify_blank_cursor(blank), BlankKind::PawsorBlank);
            assert_eq!(classify_blank_cursor(copy), BlankKind::PawsorBlank);
            assert_eq!(classify_blank_cursor(scaled_blank), BlankKind::PawsorBlank);
            assert_eq!(classify_blank_cursor(app_hidden), BlankKind::AppBlank);
            assert_eq!(classify_blank_cursor(visible_mono), BlankKind::Visible);
            let blank_32 = cursor::make(&vec![0u32; 32 * 32], 32, (5, 15)).unwrap();
            let blank_32_app = cursor::make(&vec![0u32; 32 * 32], 32, (0, 0)).unwrap();
            let mut color_vis = vec![0u32; 32 * 32];
            color_vis[0] = u32::from_le_bytes([0, 0, 255, 255]);
            let vis_32 = cursor::make(&color_vis, 32, (0, 0)).unwrap();
            assert_eq!(classify_blank_cursor(blank_32), BlankKind::PawsorBlank);
            assert_eq!(classify_blank_cursor(blank_32_app), BlankKind::AppBlank);
            assert_eq!(classify_blank_cursor(vis_32), BlankKind::Visible);
            assert!(!is_real_cursor(true, classify_blank_cursor(scaled_blank) == BlankKind::PawsorBlank, false, true));
            assert!(is_real_cursor(true, classify_blank_cursor(visible_mono) == BlankKind::PawsorBlank, false, true));
            let proc = GetCurrentProcess();
            let g0 = GetGuiResources(proc, GR_GDIOBJECTS);
            for _ in 0..200 { assert_eq!(classify_blank_cursor(scaled_blank), BlankKind::PawsorBlank); }
            let g1 = GetGuiResources(proc, GR_GDIOBJECTS);
            assert!(g1 <= g0 + 2, "classify_blank_cursor must not leak GDI handles: {g0} -> {g1}");
            let _ = DestroyCursor(blank);
            let _ = DestroyCursor(copy);
            let _ = DestroyCursor(scaled_blank);
            let _ = DestroyCursor(app_hidden);
            let _ = DestroyCursor(visible_mono);
            let _ = DestroyCursor(blank_32);
            let _ = DestroyCursor(blank_32_app);
            let _ = DestroyCursor(vis_32);
        }
    }

    #[test]
    fn hook_wheel_deduplicates_against_raw_and_touchpad() {
        assert!(should_accept_hook_wheel(1000, 0, 0));
        assert!(!should_accept_hook_wheel(1000, 980, 0));
        assert!(!should_accept_hook_wheel(1000, 0, 990));
        assert!(should_accept_hook_wheel(1050, 1000, 1000));
    }

    #[test]
    fn desktop_shell_class_matches_utf16_without_alloc() {
        let u16s = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
        assert!(is_desktop_shell_class(&u16s("Progman")));
        assert!(is_desktop_shell_class(&u16s("WorkerW")));
        assert!(is_desktop_shell_class(&u16s("XamlExplorerHostIslandWindow")));
        assert!(!is_desktop_shell_class(&u16s("Chrome_WidgetWin_1")));
        assert!(!is_desktop_shell_class(&[]));
    }
}
