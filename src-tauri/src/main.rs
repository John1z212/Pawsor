#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod autostart;
mod behavior;
mod cat;
mod cursor;
mod pack;
mod pointer;
mod rig;
mod rig_cute;
mod rig_extra;
mod rig_gl;
mod rig_meme;
mod sdf_cute;
mod sdf_extra;
mod sdf_meme;
mod settings;
mod sound;
mod ui;
mod updater;

use settings::Settings;
use std::{cell::RefCell, path::{Path, PathBuf}, process::{Child, Command}, sync::{atomic::{AtomicU32, Ordering}, mpsc, Mutex}};
use windows::{core::*, Win32::{Foundation::*, System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW}, UI::{Shell::*, WindowsAndMessaging::*}}};

static PENDING_UPDATE: Mutex<Option<updater::ReleaseInfo>> = Mutex::new(None);
static TASKBAR_MSG: AtomicU32 = AtomicU32::new(0);

pub const WM_OPEN_SETTINGS: u32 = WM_APP + 1;
pub const WM_RELOAD: u32 = WM_APP + 2;
const WM_TOGGLE: u32 = WM_APP + 3;
pub const WM_QUIT_DAEMON: u32 = WM_APP + 4;
const WM_UPDATE_FOUND: u32 = WM_APP + 5;
const WM_TRAY: u32 = WM_APP + 10;
const TIMER_TRAY_RETRY: usize = 1;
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

/// Launch on Windows startup via Task Scheduler COM API (with HKCU\...\Run fallback),
/// migrating legacy Run entries and respecting disabled states in Task Manager and Task Scheduler.
pub fn autostart(on: bool) -> Result<()> {
    autostart::apply(on, false)
}

struct AutostartWorker {
    tx: Option<mpsc::Sender<(bool, bool)>>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl AutostartWorker {
    fn spawn() -> Self {
        let (tx, rx) = mpsc::channel::<(bool, bool)>();
        let handle = std::thread::Builder::new().name("autostart-sync".into()).spawn(move || {
            while let Ok((on, explicit)) = rx.recv() {
                let _ = autostart::apply(on, explicit);
            }
        }).ok();
        Self { tx: Some(tx), handle }
    }

    fn queue(&self, on: bool, explicit: bool) {
        if let Some(tx) = &self.tx { let _ = tx.send((on, explicit)); }
    }

    fn join(&mut self) {
        self.tx = None;
        if let Some(h) = self.handle.take() { let _ = h.join(); }
    }
}

struct Daemon {
    hwnd: HWND,
    dir: PathBuf,
    settings: Settings,
    last_autostart: Option<bool>,
    autostart_bg: AutostartWorker,
    model_name: String,
    available_update: Option<updater::ReleaseInfo>,
    cat: Option<cat::Cat>,
    ui_proc: Option<Child>,
    tray_added: bool,
    tray_retry_timer: bool,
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
                "Gau".into()
            }
        };
        if write_disk { let _ = settings::save(&self.dir, &self.settings); }
        if self.last_autostart != Some(self.settings.autostart) {
            let explicit = self.last_autostart.is_some();
            self.last_autostart = Some(self.settings.autostart);
            self.autostart_bg.queue(self.settings.autostart, explicit);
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

    fn open_settings(&mut self, check_now: bool) -> Option<u32> {
        if let Some(ch) = &mut self.ui_proc {
            if ch.try_wait().ok().flatten().is_none() {
                return Some(ch.id());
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
        None
    }

    fn tray_tip_text(&self) -> String {
        match &self.available_update {
            Some(rel) => format!("Pawsor — Update {} available!", rel.tag),
            None => "Pawsor".into(),
        }
    }

    unsafe fn add_tray(&mut self) -> bool {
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
        let ok = Shell_NotifyIconW(NIM_ADD, &nid).as_bool() || Shell_NotifyIconW(NIM_MODIFY, &nid).as_bool();
        if ok {
            self.tray_added = true;
            if self.tray_retry_timer {
                let _ = KillTimer(Some(self.hwnd), TIMER_TRAY_RETRY);
                self.tray_retry_timer = false;
            }
        } else {
            self.tray_added = false;
            if !self.tray_retry_timer && SetTimer(Some(self.hwnd), TIMER_TRAY_RETRY, 1000, None) != 0 {
                self.tray_retry_timer = true;
            }
        }
        ok
    }

    unsafe fn on_update_found(&mut self) {
        let rel = PENDING_UPDATE.lock().ok().and_then(|mut g| g.take());
        let Some(rel) = rel else { return };
        if !updater::is_newer_version(&rel.tag, env!("CARGO_PKG_VERSION")) { return; }
        self.available_update = Some(rel.clone());
        if !self.tray_added && !self.add_tray() {
            return;
        }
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
            let title = format!("Pawsor — New version {}!", rel.tag);
            let body = format!("Click here to open Settings and update now (current: v{}).", env!("CARGO_PKG_VERSION"));
            for (i, u) in title.encode_utf16().take(63).enumerate() { nid.szInfoTitle[i] = u; }
            for (i, u) in body.encode_utf16().take(255).enumerate() { nid.szInfo[i] = u; }
            nid.dwInfoFlags = NIIF_INFO;
        }
        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
    }

    unsafe fn remove_tray(&mut self) {
        if self.tray_retry_timer {
            let _ = KillTimer(Some(self.hwnd), TIMER_TRAY_RETRY);
            self.tray_retry_timer = false;
        }
        let nid = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.hwnd, uID: 1, ..Default::default() };
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        self.tray_added = false;
    }

    fn menu_info(&self) -> (HWND, bool, String, Option<String>) {
        let upd = self.available_update.as_ref().map(|r| r.tag.clone());
        (self.hwnd, self.settings.enabled, self.model_name.clone(), upd)
    }
}

/// Shows the system tray context menu after releasing the DAEMON borrow so Ctrl+Alt+M / WM_TOGGLE / WM_RELOAD never cause a RefCell panic.
unsafe fn show_tray_menu(hwnd: HWND, enabled: bool, mname: &str, update_tag: Option<&str>) {
    let Ok(menu) = CreatePopupMenu() else { return };
    if let Some(tag) = update_tag {
        let ulabel = HSTRING::from(format!("★ Update to {tag}"));
        let _ = AppendMenuW(menu, MF_STRING, ID_UPDATE, &ulabel);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    }
    let label = HSTRING::from(format!("Use {mname} as cursor"));
    let flags = if enabled { MF_STRING | MF_CHECKED } else { MF_STRING };
    let _ = AppendMenuW(menu, flags, ID_TOGGLE, &label);
    let _ = AppendMenuW(menu, MF_STRING, ID_OPEN, w!("Settings"));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING, ID_QUIT, w!("Quit"));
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
    let open_ui = |check_now: bool| {
        let existing_pid = DAEMON.with(|d| d.try_borrow_mut().ok().and_then(|mut g| g.as_mut().and_then(|d| d.open_settings(check_now))));
        if let Some(pid) = existing_pid { focus_pid(pid); }
    };
    match msg {
        WM_OPEN_SETTINGS => { open_ui(false); return LRESULT(0); }
        WM_RELOAD => { DAEMON.with(|d| if let Ok(mut g) = d.try_borrow_mut() { if let Some(d) = g.as_mut() { d.reload(); } }); return LRESULT(0); }
        WM_TOGGLE => { DAEMON.with(|d| if let Ok(mut g) = d.try_borrow_mut() { if let Some(d) = g.as_mut() { d.toggle(); } }); return LRESULT(0); }
        WM_QUIT_DAEMON | WM_CLOSE | WM_DESTROY => { unsafe { PostQuitMessage(0); } return LRESULT(0); }
        WM_UPDATE_FOUND => { DAEMON.with(|d| if let Ok(mut g) = d.try_borrow_mut() { if let Some(d) = g.as_mut() { unsafe { d.on_update_found(); } } }); return LRESULT(0); }
        WM_TRAY => {
            match l.0 as u32 {
                WM_LBUTTONUP => open_ui(false),
                NIN_BALLOONUSERCLICK => open_ui(true),
                WM_RBUTTONUP => {
                    // Extract menu info and release the borrow before TrackPopupMenu enters its nested message loop
                    let info = DAEMON.with(|d| d.try_borrow().ok().and_then(|g| g.as_ref().map(Daemon::menu_info)));
                    if let Some((h, enabled, mname, upd)) = info {
                        unsafe { show_tray_menu(h, enabled, &mname, upd.as_deref()); }
                    }
                }
                _ => {}
            }
            return LRESULT(0);
        }
        WM_COMMAND => {
            match w.0 & 0xffff {
                ID_TOGGLE => DAEMON.with(|d| if let Ok(mut g) = d.try_borrow_mut() { if let Some(d) = g.as_mut() { d.toggle(); } }),
                ID_OPEN => open_ui(false),
                ID_UPDATE => open_ui(true),
                ID_QUIT => unsafe { PostQuitMessage(0); },
                _ => {}
            }
            return LRESULT(0);
        }
        WM_TIMER => {
            if w.0 == TIMER_TRAY_RETRY {
                DAEMON.with(|d| if let Ok(mut g) = d.try_borrow_mut() { if let Some(d) = g.as_mut() { unsafe { d.add_tray(); } } });
            }
            return LRESULT(0);
        }
        WM_ENDSESSION => {
            if w.0 != 0 { cursor::restore(); }
            return LRESULT(0);
        }
        m => {
            let tb = TASKBAR_MSG.load(Ordering::Relaxed);
            if tb != 0 && m == tb {
                DAEMON.with(|d| if let Ok(mut g) = d.try_borrow_mut() {
                    if let Some(d) = g.as_mut() {
                        d.tray_added = false;
                        unsafe { d.add_tray(); }
                        if let Some(c) = &d.cat { c.refresh_shell(); }
                    }
                });
                return LRESULT(0);
            }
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

    // allow only a single background daemon instance at a time
    let _mutex = unsafe {
        let m = CreateMutexW(None, false, w!("Local\\vn.pawsor.app.daemon")).ok();
        let err = GetLastError();
        if err == ERROR_ALREADY_EXISTS || err == ERROR_ACCESS_DENIED {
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
        let _ = std::fs::write(std::env::temp_dir().join("pawsor-error.txt"), p.to_string());
        if std::thread::current().name() == Some("cat") { std::process::exit(1); }
    }));

    cursor::restore();
    let dir = data_dir();
    let _ = pack::install_builtin(&dir.join("models"));
    let settings = settings::load(&dir);

    unsafe {
        let inst: HINSTANCE = GetModuleHandleW(None).unwrap().into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(daemon_wndproc), hInstance: inst, lpszClassName: w!("PawsorDaemon"), ..Default::default() });
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), w!("PawsorDaemon"), w!("PawsorDaemon"), WS_OVERLAPPED, 0, 0, 0, 0, None, None, Some(inst), None).expect("failed to create daemon window");
        let taskbar_msg = RegisterWindowMessageW(w!("TaskbarCreated"));
        TASKBAR_MSG.store(taskbar_msg, Ordering::Relaxed);
        let hwnd_raw = hwnd.0 as usize;
        let cat = cat::Cat::spawn(dir.join("models"), move || {
            let _ = PostMessageW(Some(HWND(hwnd_raw as _)), WM_TOGGLE, WPARAM(0), LPARAM(0));
        });

        let mut d = Daemon { hwnd, dir, settings, last_autostart: None, autostart_bg: AutostartWorker::spawn(), model_name: "Gau".into(), available_update: None, cat: Some(cat), ui_proc: None, tray_added: false, tray_retry_timer: false };
        d.add_tray();
        d.sync(false);
        // Defer secondary tasks (watchdog, %TEMP% cleanup) until after the pet & tray icon are running for fast startup
        let pid = std::process::id().to_string();
        std::thread::spawn(move || {
            if let Ok(exe) = std::env::current_exe() {
                let _ = Command::new(exe).args(["--watchdog", &pid]).spawn();
            }
            std::thread::sleep(std::time::Duration::from_secs(3));
            updater::cleanup_leftovers();
        });
        // Silently check for updates in the background after startup (18s on autostart for Wi-Fi, 6s on manual launch) and every 24h:
        // shows a Windows tray notification and adds an "★ Update to ..." entry to the tray menu.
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
        if !is_autostart { if let Some(pid) = d.open_settings(false) { focus_pid(pid); } }
        DAEMON.with(|slot| *slot.borrow_mut() = Some(d));

        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }

        // clean up before exiting
        DAEMON.with(|slot| {
            if let Some(mut d) = slot.borrow_mut().take() {
                if let Some(mut ch) = d.ui_proc.take() { let _ = ch.kill(); }
                d.remove_tray();
                if let Some(c) = d.cat.take() { c.quit(); }
                d.autostart_bg.join();
            }
        });
        cursor::restore();
    }
}
