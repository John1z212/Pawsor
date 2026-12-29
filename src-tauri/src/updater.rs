//! Tự động kiểm tra bản mới trên GitHub Releases, tải về, kiểm tra định dạng PE hợp lệ,
//! ghi đè nguyên tử lên đúng file Pawsor.exe hiện tại và tự khởi động lại sạch sẽ.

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

/// Kiểm tra tiêu đề PE hợp lệ (`MZ` + `PE\0\0`) để tuyệt đối không bao giờ ghi đè bằng file HTML lỗi hay file hỏng.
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

/// Tải bản mới về `%TEMP%`, kiểm tra PE hợp lệ, kiểm tra quyền ghi thư mục cài đặt và chuẩn bị helper `--apply-update`.
/// Nếu có bất kỳ lỗi nào ở bước này, Pawsor đang chạy vẫn nguyên vẹn 100%.
pub fn download_and_prepare(url: &str, vi: bool) -> Result<PreparedUpdate, String> {
    if !is_allowed_release_url(url) {
        return Err(if vi { "Đường dẫn tải không hợp lệ." } else { "Invalid download URL." }.into());
    }
    let target_exe = std::env::current_exe().map_err(|_| {
        if vi { "Không xác định được vị trí Pawsor.exe." } else { "Could not locate Pawsor.exe." }
    })?;
    let target_dir = target_exe.parent().ok_or(if vi {
        "Không xác định được thư mục Pawsor."
    } else {
        "Could not locate Pawsor folder."
    })?;

    // Kiểm tra quyền ghi thư mục trước khi tải để tránh tắt app vô ích nếu đang ở Program Files không có Admin
    let probe = target_dir.join(format!(".pawsor_upd_probe_{}", std::process::id()));
    if fs::write(&probe, b"ok").is_err() {
        return Err(if vi {
            "Thư mục chứa Pawsor.exe không có quyền ghi — hãy chạy bằng quyền Admin hoặc tải thủ công."
        } else {
            "Pawsor folder is read-only — run as Administrator or download manually."
        }
        .into());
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
        .map_err(|_| if vi { "Không thể khởi chạy trình tải." } else { "Failed to start downloader." })?;

    if !status.success() {
        let _ = fs::remove_file(&staged_exe);
        return Err(if vi { "Tải bản cập nhật thất bại. Kiểm tra mạng rồi thử lại." } else { "Download failed. Check your connection and retry." }.into());
    }

    let bytes = fs::read(&staged_exe).map_err(|_| {
        let _ = fs::remove_file(&staged_exe);
        if vi { "Không đọc được file vừa tải." } else { "Could not read downloaded file." }
    })?;
    if !is_valid_pe_exe(&bytes) {
        let _ = fs::remove_file(&staged_exe);
        return Err(if vi { "File tải về không hợp lệ hoặc bị hỏng." } else { "Downloaded file is invalid or corrupted." }.into());
    }

    // Sao chép bản Pawsor hiện tại ra %TEMP% làm updater tạm để không giữ khóa lên target_exe
    let helper_exe = std::env::temp_dir().join(format!("pawsor-updater-{}.exe", std::process::id()));
    let _ = fs::remove_file(&helper_exe);
    fs::copy(&target_exe, &helper_exe).map_err(|_| {
        let _ = fs::remove_file(&staged_exe);
        if vi { "Không chuẩn bị được bộ cài tự động." } else { "Could not prepare updater helper." }
    })?;

    Ok(PreparedUpdate { target_exe, staged_exe, helper_exe })
}

/// Khởi chạy helper `%TEMP%\pawsor-updater-*.exe --apply-update`, gửi lệnh thoát sạch cho daemon,
/// và kết thúc cửa sổ Cài đặt để toàn bộ khóa file trên `Pawsor.exe` được giải phóng ngay.
pub fn launch_apply_and_exit(prep: &PreparedUpdate, vi: bool) -> Result<(), String> {
    Command::new(&prep.helper_exe)
        .arg("--apply-update")
        .arg(&prep.target_exe)
        .arg(&prep.staged_exe)
        .creation_flags(CREATE_NO_WINDOW.0)
        .spawn()
        .map_err(|_| if vi { "Không chạy được bộ cập nhật." } else { "Could not launch updater." })?;

    unsafe {
        if let Ok(hwnd) = FindWindowW(w!("PawsorDaemon"), None) {
            if !hwnd.is_invalid() {
                let _ = PostMessageW(Some(hwnd), crate::WM_QUIT_DAEMON, WPARAM(0), LPARAM(0));
            }
        }
    }
    std::process::exit(0);
}

/// Đổi tên nguyên tử trên cùng ổ đĩa (`target -> target.old`, `staged_same_dir -> target`),
/// có tự động hoàn tác nếu bước thứ hai thất bại để người dùng không bao giờ bị mất file `.exe`.
pub fn swap_exe_atomic(target: &Path, staged_same_dir: &Path) -> std::io::Result<()> {
    let backup = backup_path(target);
    let _ = fs::remove_file(&backup);
    if target.exists() {
        fs::rename(target, &backup)?;
    }
    if let Err(e) = fs::rename(staged_same_dir, target) {
        if backup.exists() {
            let _ = fs::rename(&backup, target);
        }
        return Err(e);
    }
    let _ = fs::remove_file(&backup);
    Ok(())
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

/// Chạy từ `%TEMP%\pawsor-updater-*.exe --apply-update <target_exe> <staged_exe>`:
/// sao chép file mới sang cùng ổ đĩa, chờ daemon/UI/watchdog đóng hẳn, ghi đè nguyên tử và mở lại Pawsor mới.
pub fn apply_update(target: &Path, staged: &Path) {
    crate::cursor::restore();
    let local_new = temp_sibling_path(target);
    let _ = fs::remove_file(&local_new);

    if fs::copy(staged, &local_new).is_err() {
        let _ = fs::remove_file(staged);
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

    // Chờ nhẹ để mutex tiến trình cũ giải phóng hoàn toàn rồi khởi chạy lại đúng đường dẫn cũ
    thread::sleep(Duration::from_millis(260));
    crate::cursor::restore();
    let _ = Command::new(target).spawn();
}

pub fn now_unix_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

const NOTIFY_COOLDOWN_SECS: u64 = 24 * 3600;

/// Chỉ hiện thông báo Windows tối đa 1 lần mỗi 24 giờ cho cùng 1 phiên bản mới (chống làm phiền nếu người dùng tắt bật app nhiều lần trong ngày).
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

/// Dọn file `.old`, `.new` và file helper tạm trong `%TEMP%` còn sót sau lần tự cập nhật trước.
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

        // Nếu dòng 2 trống vẫn tạo link tải chính chủ hợp lệ
        let fallback = parse_release_output("v1.8.1\n").unwrap();
        assert_eq!(fallback.url, "https://github.com/John1z212/Pawsor/releases/download/v1.8.1/Pawsor.exe");

        // Chặn mọi URL ngoài repo hoặc chứa ký tự lạ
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
        assert!(!is_valid_pe_exe(&fake_pe)); // quá nhỏ (< 512 KB)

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
        // Cùng bản mới trong vòng 24 giờ -> không spam lại
        assert!(!should_notify_update(&dir, "v1.8.2", 1_000_000 + 3600));
        // Sang bản mới hơn -> thông báo ngay
        assert!(should_notify_update(&dir, "v1.9.0", 1_000_000 + 3600));
        // Sau 24 giờ vẫn chưa cập nhật -> nhắc nhẹ 1 lần nữa
        assert!(should_notify_update(&dir, "v1.8.2", 1_000_000 + NOTIFY_COOLDOWN_SECS));
        let _ = fs::remove_dir_all(&dir);
    }
}
