//! Checks GitHub Releases for updates, downloads and verifies a valid PE executable,
//! atomically swaps the current Pawsor.exe in place, and relaunches cleanly.

use std::{
    fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};
use windows::{
    core::w,
    Win32::{
        Foundation::{LPARAM, WPARAM},
        System::Threading::CREATE_NO_WINDOW,
        UI::WindowsAndMessaging::{FindWindowW, PostMessageW},
    },
};

const REPO_API_LATEST: &str = "https://api.github.com/repos/John1z212/Pawsor/releases/latest";
const ALLOWED_DL_PREFIX: &str = "https://github.com/John1z212/Pawsor/releases/download/";
const MIN_EXE_BYTES: usize = 512 * 1024;
const MAX_EXE_BYTES: usize = 120 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag: String,
    pub url: String,
}

pub struct PreparedUpdate {
    pub target_exe: PathBuf,
    pub staged_exe: PathBuf,
    pub helper_exe: PathBuf,
}

pub fn is_newer_version(remote: &str, local: &str) -> bool {
    let parse = |s: &str| -> (u32, u32, u32) {
        let mut it = s
            .trim()
            .trim_start_matches(['v', 'V'])
            .split('.')
            .map(|p| {
                p.chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .parse::<u32>()
                    .unwrap_or(0)
            });
        (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0))
    };
    parse(remote) > parse(local)
}

pub fn is_allowed_release_url(url: &str) -> bool {
    let u = url.trim();
    u.starts_with(ALLOWED_DL_PREFIX)
        && u.to_ascii_lowercase().ends_with(".exe")
        && !u.chars().any(|c| c.is_whitespace() || matches!(c, '"' | '\'' | '`' | '$' | ';'))
}

pub fn parse_release_output(out: &str) -> Option<ReleaseInfo> {
    let mut lines = out.lines().map(str::trim).filter(|l| !l.is_empty());
    let tag = lines.next()?.to_string();
    let raw_url = lines.next().map(str::to_string).filter(|u| is_allowed_release_url(u));
    let url = raw_url.unwrap_or_else(|| format!("{ALLOWED_DL_PREFIX}{tag}/Pawsor.exe"));
    if !is_allowed_release_url(&url) {
        return None;
    }
    Some(ReleaseInfo { tag, url })
}

/// Verifies a valid PE header (`MZ` + `PE\0\0`) so we never overwrite the binary with an HTML error page or corrupt file.
pub fn is_valid_pe_header(data: &[u8]) -> bool {
    if data.len() < 0x40 || &data[0..2] != b"MZ" {
        return false;
    }
    let off = u32::from_le_bytes([data[0x3c], data[0x3d], data[0x3e], data[0x3f]]) as usize;
    off >= 0x40 && off.checked_add(4).is_some_and(|end| end <= data.len() && &data[off..end] == b"PE\0\0")
}

pub fn is_valid_pe_exe(data: &[u8]) -> bool {
    data.len() >= MIN_EXE_BYTES && data.len() <= MAX_EXE_BYTES && is_valid_pe_header(data)
}

pub fn fetch_latest_release() -> Option<ReleaseInfo> {
    let script = format!(
        "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
         $r = Invoke-RestMethod -Uri '{REPO_API_LATEST}' -Headers @{{'User-Agent'='Pawsor-Updater'}} -TimeoutSec 8; \
         if ($r.tag_name) {{ \
           Write-Output $r.tag_name; \
           $a = $r.assets | Where-Object {{ $_.name -ieq 'Pawsor.exe' }} | Select-Object -First 1; \
           if ($a -and $a.browser_download_url) {{ Write-Output $a.browser_download_url }} \
         }}"
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW.0)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_release_output(&String::from_utf8_lossy(&out.stdout))
}

/// Downloads the release to `%TEMP%`, verifies the PE binary, checks write access to the install folder,
/// and stages the `--apply-update` helper. If anything fails here, the running Pawsor stays 100% intact.
pub fn download_and_prepare(url: &str) -> Result<PreparedUpdate, String> {
    if !is_allowed_release_url(url) {
        return Err("Invalid download URL.".into());
    }
    let target_exe = std::env::current_exe().map_err(|_| "Could not locate Pawsor.exe.")?;
    let target_dir = target_exe.parent().ok_or("Could not locate Pawsor folder.")?;

    // Check write permission before downloading so we never exit needlessly from a read-only folder (e.g. Program Files)
    let probe = target_dir.join(format!(".pawsor_upd_probe_{}", std::process::id()));
    if fs::write(&probe, b"ok").is_err() {
        return Err("Pawsor folder is read-only — run as Administrator or download manually.".into());
    }
    let _ = fs::remove_file(&probe);

    let staged_exe = std::env::temp_dir().join(format!("pawsor-update-{}.exe", std::process::id()));
    let _ = fs::remove_file(&staged_exe);

    let dl_script = "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
                     $ProgressPreference = 'SilentlyContinue'; \
                     Invoke-WebRequest -Uri $env:PAWSOR_URL -OutFile $env:PAWSOR_DST -UseBasicParsing -TimeoutSec 120";
    let status = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", dl_script])
        .env("PAWSOR_URL", url)
        .env("PAWSOR_DST", &staged_exe)
        .creation_flags(CREATE_NO_WINDOW.0)
        .status()
        .map_err(|_| "Failed to start downloader.")?;

    if !status.success() {
        let _ = fs::remove_file(&staged_exe);
        return Err("Download failed. Check your connection and retry.".into());
    }

    let bytes = fs::read(&staged_exe).map_err(|_| {
        let _ = fs::remove_file(&staged_exe);
        "Could not read downloaded file."
    })?;
    if !is_valid_pe_exe(&bytes) {
        let _ = fs::remove_file(&staged_exe);
        return Err("Downloaded file is invalid or corrupted.".into());
    }

    // Copy the current Pawsor binary to %TEMP% as a helper so it does not hold a file lock on target_exe
    let helper_exe = std::env::temp_dir().join(format!("pawsor-updater-{}.exe", std::process::id()));
    let _ = fs::remove_file(&helper_exe);
    fs::copy(&target_exe, &helper_exe).map_err(|_| {
        let _ = fs::remove_file(&staged_exe);
        "Could not prepare updater helper."
    })?;

    Ok(PreparedUpdate { target_exe, staged_exe, helper_exe })
}

/// Launches `%TEMP%\pawsor-updater-*.exe --apply-update`, signals the daemon to exit cleanly,
/// and exits the Settings window so all file locks on `Pawsor.exe` are released immediately.
pub fn launch_apply_and_exit(prep: &PreparedUpdate) -> Result<(), String> {
    Command::new(&prep.helper_exe)
        .arg("--apply-update")
        .arg(&prep.target_exe)
        .arg(&prep.staged_exe)
        .creation_flags(CREATE_NO_WINDOW.0)
        .spawn()
        .map_err(|_| "Could not launch updater.")?;

    unsafe {
        if let Ok(hwnd) = FindWindowW(w!("PawsorDaemon"), None) {
            if !hwnd.is_invalid() {
                let _ = PostMessageW(Some(hwnd), crate::WM_QUIT_DAEMON, WPARAM(0), LPARAM(0));
            }
        }
    }
    std::process::exit(0);
}

/// Atomically renames on the same volume (`target -> target.old`, `staged_same_dir -> target`),
/// rolling back automatically if the second rename fails so the user never loses their `.exe`.
pub fn swap_exe_atomic(target: &Path, staged_same_dir: &Path) -> std::io::Result<()> {
    let backup = backup_path(target);
    if target.exists() {
        let _ = fs::remove_file(&backup);
        fs::rename(target, &backup)?;
    }
    if let Err(e) = fs::rename(staged_same_dir, target) {
        if !target.exists() && backup.exists() {
            let _ = fs::rename(&backup, target);
        }
        return Err(e);
    }
    let _ = fs::remove_file(&backup);
    Ok(())
}

fn wait_for_daemon_exit(timeout: Duration) {
    use windows::{core::w, Win32::{Foundation::{CloseHandle, GetLastError, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS}, System::Threading::CreateMutexW}};
    let start = std::time::Instant::now();
    while start.elapsed() < timeout {
        unsafe {
            let h = CreateMutexW(None, false, w!("Local\\vn.pawsor.app.daemon")).ok();
            let err = GetLastError();
            if let Some(handle) = h { let _ = CloseHandle(handle); }
            if err != ERROR_ALREADY_EXISTS && err != ERROR_ACCESS_DENIED {
                return;
            }
        }
        thread::sleep(Duration::from_millis(80));
    }
}

fn backup_path(target: &Path) -> PathBuf {
    let mut os = target.as_os_str().to_os_string();
    os.push(".old");
    PathBuf::from(os)
}

fn temp_sibling_path(target: &Path) -> PathBuf {
    let mut os = target.as_os_str().to_os_string();
    os.push(".new");
    PathBuf::from(os)
}

/// Runs from `%TEMP%\pawsor-updater-*.exe --apply-update <target_exe> <staged_exe>`:
/// copies the new binary to the same volume, waits for daemon/UI/watchdog to exit, swaps atomically, and relaunches Pawsor.
pub fn apply_update(target: &Path, staged: &Path) {
    crate::cursor::restore();
    let local_new = temp_sibling_path(target);
    let _ = fs::remove_file(&local_new);

    if fs::copy(staged, &local_new).is_err() {
        let _ = fs::remove_file(staged);
        wait_for_daemon_exit(Duration::from_secs(10));
        let _ = Command::new(target).spawn();
        return;
    }

    let mut swapped = false;
    for _ in 0..80 {
        if swap_exe_atomic(target, &local_new).is_ok() {
            swapped = true;
            break;
        }
        thread::sleep(Duration::from_millis(150));
    }

    let _ = fs::remove_file(staged);
    if !swapped {
        let _ = fs::remove_file(&local_new);
    }

    // Explicitly wait until the exiting daemon releases its single-instance mutex before relaunching
    wait_for_daemon_exit(Duration::from_secs(10));
    crate::cursor::restore();
    let _ = Command::new(target).spawn();
}

pub fn now_unix_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

const NOTIFY_COOLDOWN_SECS: u64 = 24 * 3600;

/// Shows the Windows update notification at most once per 24 hours for the same tag to avoid nagging on restarts.
pub fn should_notify_update(dir: &Path, tag: &str, now_secs: u64) -> bool {
    let Ok(raw) = fs::read_to_string(dir.join("last_update_notify.txt")) else {
        return true;
    };
    let mut lines = raw.lines().map(str::trim);
    let prev_tag = lines.next().unwrap_or("");
    let prev_ts = lines.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    prev_tag != tag.trim() || now_secs.saturating_sub(prev_ts) >= NOTIFY_COOLDOWN_SECS
}

pub fn mark_update_notified(dir: &Path, tag: &str, now_secs: u64) {
    let _ = fs::create_dir_all(dir);
    let _ = fs::write(dir.join("last_update_notify.txt"), format!("{}\n{now_secs}", tag.trim()));
}

/// Cleans up leftover `.old`, `.new`, and temporary helper files in `%TEMP%` from a previous self-update.
pub fn cleanup_leftovers() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = fs::remove_file(backup_path(&exe));
        let _ = fs::remove_file(temp_sibling_path(&exe));
    }
    if let Ok(entries) = fs::read_dir(std::env::temp_dir()) {
        for e in entries.flatten() {
            let name = e.file_name();
            let s = name.to_string_lossy();
            if (s.starts_with("pawsor-updater-") || s.starts_with("pawsor-update-")) && s.ends_with(".exe") {
                let _ = fs::remove_file(e.path());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_handles_tags_and_double_digits() {
        assert!(is_newer_version("v1.7.0", "1.6.0"));
        assert!(is_newer_version("v1.10.0", "1.9.9"));
        assert!(is_newer_version("v2.0.0", "1.99.99"));
        assert!(!is_newer_version("v1.6.0", "1.6.0"));
        assert!(!is_newer_version("v1.6.0", "1.7.0"));
        assert!(!is_newer_version("", "1.7.0"));
    }

    #[test]
    fn release_url_validation_and_parsing() {
        let parsed = parse_release_output("v1.8.0\nhttps://github.com/John1z212/Pawsor/releases/download/v1.8.0/Pawsor.exe\n").unwrap();
        assert_eq!(parsed.tag, "v1.8.0");
        assert_eq!(parsed.url, "https://github.com/John1z212/Pawsor/releases/download/v1.8.0/Pawsor.exe");

        // Even if line 2 is empty, synthesize the official release download URL
        let fallback = parse_release_output("v1.8.1\n").unwrap();
        assert_eq!(fallback.url, "https://github.com/John1z212/Pawsor/releases/download/v1.8.1/Pawsor.exe");

        // Reject any URL outside this repository or containing unsafe characters
        assert!(!is_allowed_release_url("http://github.com/John1z212/Pawsor/releases/download/v1.8.0/Pawsor.exe"));
        assert!(!is_allowed_release_url("https://evil.example/Pawsor.exe"));
        assert!(!is_allowed_release_url("https://github.com/John1z212/Pawsor/releases/download/v1.8.0/readme.txt"));
        assert!(!is_allowed_release_url("https://github.com/John1z212/Pawsor/releases/download/v1.8.0/Pawsor.exe;calc"));
    }

    #[test]
    fn pe_header_validation_rejects_html_and_accepts_pe() {
        assert!(!is_valid_pe_header(b""));
        assert!(!is_valid_pe_header(b"<!DOCTYPE html><html>404</html>"));
        let mut fake_pe = vec![0u8; 0x100];
        fake_pe[0..2].copy_from_slice(b"MZ");
        fake_pe[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        fake_pe[0x80..0x84].copy_from_slice(b"PE\0\0");
        assert!(is_valid_pe_header(&fake_pe));
        assert!(!is_valid_pe_exe(&fake_pe)); // too small (< 512 KB)

        fake_pe.resize(MIN_EXE_BYTES, 0);
        assert!(is_valid_pe_exe(&fake_pe));
    }

    #[test]
    fn atomic_swap_replaces_target_and_cleans_backup() {
        let dir = std::env::temp_dir().join(format!("pawsor-upd-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let target = dir.join("Pawsor.exe");
        let staged = dir.join("Pawsor.exe.new");
        fs::write(&target, b"OLD_BINARY").unwrap();
        fs::write(&staged, b"NEW_BINARY").unwrap();

        swap_exe_atomic(&target, &staged).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"NEW_BINARY");
        assert!(!staged.exists());
        assert!(!backup_path(&target).exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn notify_throttle_respects_tag_and_24h_cooldown() {
        let dir = std::env::temp_dir().join(format!("pawsor-notify-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        assert!(should_notify_update(&dir, "v1.8.2", 1_000_000));
        mark_update_notified(&dir, "v1.8.2", 1_000_000);
        // Same release within 24 hours -> do not notify again
        assert!(!should_notify_update(&dir, "v1.8.2", 1_000_000 + 3600));
        // Newer release -> notify immediately
        assert!(should_notify_update(&dir, "v1.9.0", 1_000_000 + 3600));
        // After 24 hours without updating -> remind once more
        assert!(should_notify_update(&dir, "v1.8.2", 1_000_000 + NOTIFY_COOLDOWN_SECS));
        let _ = fs::remove_dir_all(&dir);
    }
}
