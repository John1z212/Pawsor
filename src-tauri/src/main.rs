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
use std::{cell::RefCell, os::windows::process::CommandExt, path::{Path, PathBuf}, process::{Child, Command}, sync::atomic::{AtomicBool, Ordering}};
use windows::{core::*, Win32::{Foundation::*, System::{LibraryLoader::GetModuleHandleW, Registry::*, Threading::{CreateMutexW, CREATE_NO_WINDOW}}, UI::{Shell::*, WindowsAndMessaging::*}}};

static LEGACY_TASK_CLEANED: AtomicBool = AtomicBool::new(false);

pub const WM_OPEN_SETTINGS: u32 = WM_APP + 1;
pub const WM_RELOAD: u32 = WM_APP + 2;
const WM_TOGGLE: u32 = WM_APP + 3;
pub const WM_QUIT_DAEMON: u32 = WM_APP + 4;
const WM_TRAY: u32 = WM_APP + 10;
const ID_TOGGLE: usize = 101;
const ID_OPEN: usize = 102;
const ID_QUIT: usize = 103;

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

    fn open_settings(&mut self) {
        if let Some(ch) = &mut self.ui_proc {
            if ch.try_wait().ok().flatten().is_none() {
                focus_pid(ch.id());
                return;
            }
            self.ui_proc = None;
        }
        if let Ok(exe) = std::env::current_exe() {
            let hk = if cat::HOTKEY_OK.load(Ordering::Relaxed) { "1" } else { "0" };
            self.ui_proc = Command::new(exe).args(["--settings", hk]).spawn().ok();
        }
    }

    unsafe fn add_tray(&self) {
        let inst: HINSTANCE = GetModuleHandleW(None).unwrap().into();
        let icon = LoadIconW(Some(inst), PCWSTR(1 as _)).or_else(|_| LoadIconW(None, IDI_APPLICATION)).unwrap_or_default();
        let mut tip = [0u16; 128];
        for (i, u) in "Pawsor".encode_utf16().enumerate() { tip[i] = u; }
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

    unsafe fn remove_tray(&self) {
        let nid = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.hwnd, uID: 1, ..Default::default() };
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }

    fn menu_info(&self) -> (HWND, bool, bool, String) {
        let vi = self.settings.lang == "vi";
        let mname = if !vi && self.settings.model == "cam" { "Orange Cat".into() } else { self.model_name.clone() };
        (self.hwnd, self.settings.enabled, vi, mname)
    }
}

/// Hiển thị menu khay hệ thống sau khi đã thả borrow DAEMON để Ctrl+Alt+M / WM_TOGGLE / WM_RELOAD không bao giờ gây RefCell panic.
unsafe fn show_tray_menu(hwnd: HWND, enabled: bool, vi: bool, mname: &str) {
    let Ok(menu) = CreatePopupMenu() else { return };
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
        WM_OPEN_SETTINGS => { DAEMON.with(|d| if let Some(d) = d.borrow_mut().as_mut() { d.open_settings(); }); return LRESULT(0); }
        WM_RELOAD => { DAEMON.with(|d| if let Some(d) = d.borrow_mut().as_mut() { d.reload(); }); return LRESULT(0); }
        WM_TOGGLE => { DAEMON.with(|d| if let Some(d) = d.borrow_mut().as_mut() { d.toggle(); }); return LRESULT(0); }
        WM_QUIT_DAEMON => { unsafe { PostQuitMessage(0); } return LRESULT(0); }
        WM_TRAY => {
            match l.0 as u32 {
                WM_LBUTTONUP => DAEMON.with(|d| if let Some(d) = d.borrow_mut().as_mut() { d.open_settings(); }),
                WM_RBUTTONUP => {
                    // Lấy thông tin menu ra trước rồi thả borrow trước khi TrackPopupMenu chạy vòng lặp thông điệp lồng
                    let info = DAEMON.with(|d| d.borrow().as_ref().map(Daemon::menu_info));
                    if let Some((h, enabled, vi, mname)) = info {
                        unsafe { show_tray_menu(h, enabled, vi, &mname); }
                    }
                }
                _ => {}
            }
            return LRESULT(0);
        }
        WM_COMMAND => {
            match w.0 & 0xffff {
                ID_TOGGLE => DAEMON.with(|d| if let Some(d) = d.borrow_mut().as_mut() { d.toggle(); }),
                ID_OPEN => DAEMON.with(|d| if let Some(d) = d.borrow_mut().as_mut() { d.open_settings(); }),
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
        if flag == "--settings" { return ui::run(data_dir(), val != "0"); }
    }
    if args.get(1).is_some_and(|a| a == "--settings") {
        return ui::run(data_dir(), true);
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
    updater::cleanup_leftovers();
    if let Ok(exe) = std::env::current_exe() {
        let _ = Command::new(exe).args(["--watchdog", &std::process::id().to_string()]).spawn();
    }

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

        let mut d = Daemon { hwnd, dir, settings, last_autostart: None, model_name: "Gấu".into(), cat: Some(cat), ui_proc: None, taskbar_msg };
        d.add_tray();
        d.sync(false);
        if !is_autostart { d.open_settings(); }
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
