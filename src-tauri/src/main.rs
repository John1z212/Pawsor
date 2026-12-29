#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod behavior;
mod cat;
mod cursor;
mod pack;
mod pointer;
mod rig;
mod rig_gl;
mod settings;
mod sound;
mod ui;
mod updater;

use settings::Settings;
use std::{cell::RefCell, os::windows::process::CommandExt, path::{Path, PathBuf}, process::{Child, Command}, sync::{atomic::{AtomicBool, Ordering}, Mutex}};
use windows::{core::*, Win32::{Foundation::*, System::{LibraryLoader::GetModuleHandleW, Registry::*, Threading::{CreateMutexW, CREATE_NO_WINDOW}}, UI::{Shell::*, WindowsAndMessaging::*}}};

static LEGACY_TASK_CLEANED: AtomicBool = AtomicBool::new(false);
static PENDING_UPDATE: Mutex<Option<updater::ReleaseInfo>> = Mutex::new(None);

pub const WM_OPEN_SETTINGS: u32 = WM_APP + 1;
pub const WM_RELOAD: u32 = WM_APP + 2;
const WM_TOGGLE: u32 = WM_APP + 3;
pub const WM_QUIT_DAEMON: u32 = WM_APP + 4;
const WM_UPDATE_FOUND: u32 = WM_APP + 5;
const WM_TRAY: u32 = WM_APP + 10;
const ID_TOGGLE: usize = 101;
const ID_OPEN: usize = 102;
const ID_QUIT: usize = 103;
const ID_UPDATE: usize = 104;

fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData\\Roaming")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("vn.pawsor.app")
}

/// Tự khởi động cùng Windows: chỉ dùng duy nhất khóa HKCU\...\Run để người dùng bật/tắt sạch trong Task Manager -> Startup Apps,
/// đồng thời tự dọn Task Scheduler cũ (từ các bản trước) và cập nhật lại đường dẫn nếu file Pawsor.exe bị dời khỏi Downloads.
pub fn autostart(on: bool) -> Result<()> {
    const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Gau")); // dọn khóa cũ nếu có
        // Dọn Task Scheduler cũ trên luồng nền (chỉ 1 lần mỗi phiên) để KHÔNG bao giờ chặn luồng chính lúc khởi động Windows!
        if !LEGACY_TASK_CLEANED.swap(true, Ordering::Relaxed) {
            std::thread::spawn(|| {
                let _ = Command::new("schtasks").args(["/Delete", "/TN", "Pawsor", "/F"]).creation_flags(CREATE_NO_WINDOW.0).output();
            });
        }
        if !on {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Pawsor"));
            return Ok(());
        }
        let exe = std::env::current_exe()?;
        let exe_s = exe.display().to_string();
        let cmd = HSTRING::from(format!("\"{exe_s}\" --autostart"));
        RegSetKeyValueW(HKEY_CURRENT_USER, RUN, w!("Pawsor"), REG_SZ.0, Some(cmd.as_ptr().cast()), (cmd.len() as u32 + 1) * 2).ok()
    }
}

struct Daemon {
    hwnd: HWND,
    dir: PathBuf,
    settings: Settings,
    last_autostart: Option<bool>,
    model_name: String,
    available_update: Option<updater::ReleaseInfo>,
    cat: Option<cat::Cat>,
    ui_proc: Option<Child>,
    taskbar_msg: u32,
}

thread_local! {
    static DAEMON: RefCell<Option<Daemon>> = const { RefCell::new(None) };
}

impl Daemon {
    fn sync(&mut self, write_disk: bool) {
        let models = self.dir.join("models");
        self.settings = self.settings.clone().clean();
        let pack = pack::builtin_pack(&self.settings.model)
            .or_else(|| if pack::plain(&self.settings.model) { pack::Pack::open(&models.join(&self.settings.model)).ok() } else { None });
        self.model_name = match pack {
            Some(p) => p.name,
            None => {
                self.settings.model = pack::BUILTIN.into();
                "Gấu".into()
            }
        };
        if write_disk { let _ = settings::save(&self.dir, &self.settings); }
        if self.last_autostart != Some(self.settings.autostart) {
            self.last_autostart = Some(self.settings.autostart);
            let _ = autostart(self.settings.autostart);
        }
        if let Some(c) = &self.cat { c.apply(self.settings.clone()); }
    }

    fn reload(&mut self) {
        self.settings = settings::load(&self.dir);
        self.sync(false);
    }

    fn toggle(&mut self) {
        self.settings.enabled = !self.settings.enabled;
        self.sync(true);
    }

    fn open_settings(&mut self, check_now: bool) {
        if let Some(ch) = &mut self.ui_proc {
            if ch.try_wait().ok().flatten().is_none() {
                focus_pid(ch.id());
                return;
            }
            self.ui_proc = None;
        }
        if let Ok(exe) = std::env::current_exe() {
            let hk = if cat::HOTKEY_OK.load(Ordering::Relaxed) { "1" } else { "0" };
            let mut cmd = Command::new(exe);
            cmd.args(["--settings", hk]);
            if check_now { cmd.arg("--check-update"); }
            self.ui_proc = cmd.spawn().ok();
        }
    }

    fn tray_tip_text(&self) -> String {
        let vi = self.settings.lang == "vi";
        match &self.available_update {
            Some(rel) if vi => format!("Pawsor — Có bản mới {}!", rel.tag),
            Some(rel) => format!("Pawsor — Update {} available!", rel.tag),
            None => "Pawsor".into(),
        }
    }

    unsafe fn add_tray(&self) {
        let inst: HINSTANCE = GetModuleHandleW(None).unwrap().into();
        let icon = LoadIconW(Some(inst), PCWSTR(1 as _)).or_else(|_| LoadIconW(None, IDI_APPLICATION)).unwrap_or_default();
        let mut tip = [0u16; 128];
        for (i, u) in self.tray_tip_text().encode_utf16().take(127).enumerate() { tip[i] = u; }
        let nid = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_TRAY,
            hIcon: icon,
            szTip: tip,
            ..Default::default()
        };
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);
    }

    unsafe fn on_update_found(&mut self) {
        let rel = PENDING_UPDATE.lock().ok().and_then(|mut g| g.take());
        let Some(rel) = rel else { return };
        if !updater::is_newer_version(&rel.tag, env!("CARGO_PKG_VERSION")) { return; }
        self.available_update = Some(rel.clone());
        let vi = self.settings.lang == "vi";
        let now = updater::now_unix_secs();
        let show_toast = updater::should_notify_update(&self.dir, &rel.tag, now);
        if show_toast {
            updater::mark_update_notified(&self.dir, &rel.tag, now);
        }
        let mut tip = [0u16; 128];
        for (i, u) in self.tray_tip_text().encode_utf16().take(127).enumerate() { tip[i] = u; }
        let mut nid = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: if show_toast { NIF_TIP | NIF_INFO } else { NIF_TIP },
            szTip: tip,
            ..Default::default()
        };
        if show_toast {
            let title = if vi { format!("Pawsor — Có bản mới {}!", rel.tag) } else { format!("Pawsor — New version {}!", rel.tag) };
            let body = if vi {
                format!("Nhấn vào đây để mở Cài đặt và cập nhật ngay (hiện tại v{}).", env!("CARGO_PKG_VERSION"))
            } else {
                format!("Click here to open Settings and update now (current: v{}).", env!("CARGO_PKG_VERSION"))
            };
            for (i, u) in title.encode_utf16().take(63).enumerate() { nid.szInfoTitle[i] = u; }
            for (i, u) in body.encode_utf16().take(255).enumerate() { nid.szInfo[i] = u; }
            nid.dwInfoFlags = NIIF_INFO;
        }
        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
    }

    unsafe fn remove_tray(&self) {
        let nid = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.hwnd, uID: 1, ..Default::default() };
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }

    fn menu_info(&self) -> (HWND, bool, bool, String, Option<String>) {
        let vi = self.settings.lang == "vi";
        let mname = if !vi && self.settings.model == "cam" { "Orange Cat".into() } else { self.model_name.clone() };
        let upd = self.available_update.as_ref().map(|r| r.tag.clone());
        (self.hwnd, self.settings.enabled, vi, mname, upd)
    }
}

/// Hiển thị menu khay hệ thống sau khi đã thả borrow DAEMON để Ctrl+Alt+M / WM_TOGGLE / WM_RELOAD không bao giờ gây RefCell panic.
unsafe fn show_tray_menu(hwnd: HWND, enabled: bool, vi: bool, mname: &str, update_tag: Option<&str>) {
    let Ok(menu) = CreatePopupMenu() else { return };
    if let Some(tag) = update_tag {
        let ulabel = HSTRING::from(if vi { format!("★ Cập nhật bản mới {tag}") } else { format!("★ Update to {tag}") });
        let _ = AppendMenuW(menu, MF_STRING, ID_UPDATE, &ulabel);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    }
    let label = HSTRING::from(if vi { format!("Bật con trỏ {mname}") } else { format!("Use {mname} as cursor") });
    let flags = if enabled { MF_STRING | MF_CHECKED } else { MF_STRING };
    let _ = AppendMenuW(menu, flags, ID_TOGGLE, &label);
    let _ = AppendMenuW(menu, MF_STRING, ID_OPEN, if vi { w!("Cài đặt") } else { w!("Settings") });
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING, ID_QUIT, if vi { w!("Thoát") } else { w!("Quit") });
    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let _ = SetForegroundWindow(hwnd);
    let _ = TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, pt.x, pt.y, None, hwnd, None);
    let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
    let _ = DestroyMenu(menu);
}

fn focus_pid(pid: u32) {
    unsafe extern "system" fn cb(hwnd: HWND, l: LPARAM) -> BOOL {
        let mut p = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut p));
        if p == l.0 as u32 && IsWindowVisible(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
            return BOOL(0);
        }
        BOOL(1)
    }
    unsafe { let _ = EnumWindows(Some(cb), LPARAM(pid as isize)); }
}

extern "system" fn daemon_wndproc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_OPEN_SETTINGS => { DAEMON.with(|d| if let Some(d) = d.borrow_mut().as_mut() { d.open_settings(false); }); return LRESULT(0); }
        WM_RELOAD => { DAEMON.with(|d| if let Some(d) = d.borrow_mut().as_mut() { d.reload(); }); return LRESULT(0); }
        WM_TOGGLE => { DAEMON.with(|d| if let Some(d) = d.borrow_mut().as_mut() { d.toggle(); }); return LRESULT(0); }
        WM_QUIT_DAEMON => { unsafe { PostQuitMessage(0); } return LRESULT(0); }
        WM_UPDATE_FOUND => { DAEMON.with(|d| if let Some(d) = d.borrow_mut().as_mut() { unsafe { d.on_update_found(); } }); return LRESULT(0); }
        WM_TRAY => {
            match l.0 as u32 {
                WM_LBUTTONUP => DAEMON.with(|d| if let Some(d) = d.borrow_mut().as_mut() { d.open_settings(false); }),
                NIN_BALLOONUSERCLICK => DAEMON.with(|d| if let Some(d) = d.borrow_mut().as_mut() { d.open_settings(true); }),
                WM_RBUTTONUP => {
                    // Lấy thông tin menu ra trước rồi thả borrow trước khi TrackPopupMenu chạy vòng lặp thông điệp lồng
                    let info = DAEMON.with(|d| d.borrow().as_ref().map(Daemon::menu_info));
                    if let Some((h, enabled, vi, mname, upd)) = info {
                        unsafe { show_tray_menu(h, enabled, vi, &mname, upd.as_deref()); }
                    }
                }
                _ => {}
            }
            return LRESULT(0);
        }
        WM_COMMAND => {
            match w.0 & 0xffff {
                ID_TOGGLE => DAEMON.with(|d| if let Some(d) = d.borrow_mut().as_mut() { d.toggle(); }),
                ID_OPEN => DAEMON.with(|d| if let Some(d) = d.borrow_mut().as_mut() { d.open_settings(false); }),
                ID_UPDATE => DAEMON.with(|d| if let Some(d) = d.borrow_mut().as_mut() { d.open_settings(true); }),
                ID_QUIT => unsafe { PostQuitMessage(0); },
                _ => {}
            }
            return LRESULT(0);
        }
        WM_ENDSESSION => {
            if w.0 != 0 { cursor::restore(); }
            return LRESULT(0);
        }
        m => {
            let recreated = DAEMON.with(|d| d.borrow().as_ref().is_some_and(|d| d.taskbar_msg != 0 && m == d.taskbar_msg));
            if recreated { DAEMON.with(|d| if let Some(d) = d.borrow().as_ref() { unsafe { d.add_tray(); } }); return LRESULT(0); }
        }
    }
    unsafe { DefWindowProcW(hwnd, msg, w, l) }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let [_, flag, target, staged] = &args[..] {
        if flag == "--apply-update" {
            return updater::apply_update(Path::new(target), Path::new(staged));
        }
    }
    if let [_, flag, val] = &args[..] {
        if flag == "--watchdog" { return cursor::watchdog(val.parse().unwrap_or(0)); }
        if flag == "--settings" { return ui::run(data_dir(), val != "0", false); }
    }
    if args.get(1).is_some_and(|a| a == "--settings") {
        let hk_ok = args.get(2).is_none_or(|v| v != "0");
        let check_now = args.iter().any(|a| a == "--check-update");
        return ui::run(data_dir(), hk_ok, check_now);
    }

    let is_autostart = args.get(1).is_some_and(|a| a == "--autostart");

    // chỉ cho phép 1 tiến trình nền chạy cùng lúc
    let _mutex = unsafe {
        let m = CreateMutexW(None, false, w!("Local\\vn.pawsor.app.daemon")).ok();
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if !is_autostart {
                if let Ok(hwnd) = FindWindowW(w!("PawsorDaemon"), None) {
                    if !hwnd.is_invalid() { let _ = PostMessageW(Some(hwnd), WM_OPEN_SETTINGS, WPARAM(0), LPARAM(0)); }
                }
            }
            return;
        }
        m
    };

    std::panic::set_hook(Box::new(|p| {
        cursor::restore();
        let _ = std::fs::write(std::env::temp_dir().join("pawsor-loi.txt"), p.to_string());
        if std::thread::current().name() == Some("cat") { std::process::exit(1); }
    }));

    cursor::restore();
    let dir = data_dir();
    let _ = pack::install_builtin(&dir.join("models"));
    let settings = settings::load(&dir);

    unsafe {
        let inst: HINSTANCE = GetModuleHandleW(None).unwrap().into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(daemon_wndproc), hInstance: inst, lpszClassName: w!("PawsorDaemon"), ..Default::default() });
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), w!("PawsorDaemon"), w!("PawsorDaemon"), WS_OVERLAPPED, 0, 0, 0, 0, None, None, Some(inst), None).expect("không tạo được cửa sổ nền");
        let taskbar_msg = RegisterWindowMessageW(w!("TaskbarCreated"));
        let hwnd_raw = hwnd.0 as usize;
        let cat = cat::Cat::spawn(dir.join("models"), move || {
            let _ = PostMessageW(Some(HWND(hwnd_raw as _)), WM_TOGGLE, WPARAM(0), LPARAM(0));
        });

        let mut d = Daemon { hwnd, dir, settings, last_autostart: None, model_name: "Gấu".into(), available_update: None, cat: Some(cat), ui_proc: None, taskbar_msg };
        d.add_tray();
        d.sync(false);
        // Đẩy các việc phụ (watchdog, dọn %TEMP%, prewarm shader) ra sau khi pet & khay hệ thống đã chạy để boot cực nhanh!
        let pid = std::process::id().to_string();
        std::thread::spawn(move || {
            if let Ok(exe) = std::env::current_exe() {
                let _ = Command::new(exe).args(["--watchdog", &pid]).spawn();
            }
            std::thread::sleep(std::time::Duration::from_secs(3));
            updater::cleanup_leftovers();
        });
        let active_skin = pack::builtin_pack(&d.settings.model).and_then(|p| p.gpu_skin_id()).map(|s| s as i32);
        rig_gl::prewarm_shader_cache_bg(active_skin, if is_autostart { 6000 } else { 2200 });
        // Tự kiểm tra bản mới ngầm ở tiến trình nền sau khi mở máy (18 giây để Wi-Fi ổn định, hoặc 6 giây nếu mở tay) và lặp lại mỗi 24 giờ:
        // hiện thông báo Windows ở góc khay hệ thống + thêm mục "★ Cập nhật bản mới" ngay trong menu chuột phải!
        std::thread::Builder::new().name("update-watcher".into()).spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(if is_autostart { 18 } else { 6 }));
            loop {
                if let Some(rel) = updater::fetch_latest_release() {
                    if updater::is_newer_version(&rel.tag, env!("CARGO_PKG_VERSION")) {
                        if let Ok(mut g) = PENDING_UPDATE.lock() { *g = Some(rel); }
                        let _ = PostMessageW(Some(HWND(hwnd_raw as _)), WM_UPDATE_FOUND, WPARAM(0), LPARAM(0));
                    }
                }
                std::thread::sleep(std::time::Duration::from_secs(24 * 3600));
            }
        }).ok();
        if !is_autostart { d.open_settings(false); }
        DAEMON.with(|slot| *slot.borrow_mut() = Some(d));

        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }

        // dọn sạch trước khi thoát
        DAEMON.with(|slot| {
            if let Some(mut d) = slot.borrow_mut().take() {
                if let Some(mut ch) = d.ui_proc.take() { let _ = ch.kill(); }
                d.remove_tray();
                if let Some(c) = d.cat.take() { c.quit(); }
            }
        });
        cursor::restore();
    }
}
