//! System cursor replacement. Modifies only the current session without touching the registry, so it can always be restored.
use windows::Win32::{Foundation::CloseHandle, Graphics::Gdi::*, System::Threading::*, UI::WindowsAndMessaging::*};

const PLAIN: [SYSTEM_CURSOR_ID; 7] = [OCR_NORMAL, OCR_WAIT, OCR_UP, OCR_NO, OCR_HAND, OCR_APPSTARTING, SYSTEM_CURSOR_ID(32651)];
/// I-beam, crosshair, and resize arrows need precision, so they are kept intact by default.
const PRECISE: [SYSTEM_CURSOR_ID; 7] = [OCR_IBEAM, OCR_CROSS, OCR_SIZENWSE, OCR_SIZENESW, OCR_SIZEWE, OCR_SIZENS, OCR_SIZEALL];

pub fn restore() { unsafe { let _ = SystemParametersInfoW(SPI_SETCURSORS, 0, None, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); } }

pub fn replace(with: HCURSOR, keep_shapes: bool) {
    for id in PLAIN.iter().chain(PRECISE.iter().filter(|_| !keep_shapes)) {
        unsafe { if let Ok(c) = CopyIcon(HICON(with.0)) { let _ = SetSystemCursor(HCURSOR(c.0), *id); } } // SetSystemCursor destroys the handle passed in, so copy it first
    }
}

/// Converts premultiplied BGRA pixels into a hardware cursor.
pub fn make(px: &[u32], n: i32, hot: (i32, i32)) -> Option<HCURSOR> {
    unsafe {
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: n, biHeight: -n, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let color = CreateDIBSection(None, &bi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        for (i, p) in px.iter().enumerate() {
            let [b, g, r, a] = p.to_le_bytes();
            let un = |c: u8| if a == 0 { 0 } else { (c as u32 * 255 / a as u32).min(255) as u8 };
            *(bits as *mut u32).add(i) = u32::from_le_bytes([un(b), un(g), un(r), a]);
        }
        let mask = CreateBitmap(n, n, 1, 1, Some(vec![0xffu8; ((n + 15) / 16 * 2 * n) as usize].as_ptr().cast()));
        if mask.is_invalid() {
            let _ = DeleteObject(color.into());
            return None;
        }
        let c = CreateIconIndirect(&ICONINFO { fIcon: false.into(), xHotspot: hot.0 as u32, yHotspot: hot.1 as u32, hbmMask: mask, hbmColor: color });
        let _ = DeleteObject(mask.into());
        let _ = DeleteObject(color.into());
        c.ok().map(|c| HCURSOR(c.0))
    }
}

/// Hotspot of the current arrow cursor: used to detect when Windows reloads the default system cursor.
pub fn arrow_hotspot() -> Option<(i32, i32)> {
    unsafe {
        let mut i = ICONINFO::default();
        GetIconInfo(LoadCursorW(None, IDC_ARROW).ok()?.into(), &mut i).ok()?;
        if !i.hbmMask.is_invalid() { let _ = DeleteObject(i.hbmMask.into()); }
        if !i.hbmColor.is_invalid() { let _ = DeleteObject(i.hbmColor.into()); }
        Some((i.xHotspot as i32, i.yHotspot as i32))
    }
}

/// Watchdog process: restores the original system cursor no matter how Pawsor exits.
pub fn watchdog(pid: u32) {
    unsafe {
        // Trim physical working set while waiting idle so the watchdog uses minimal RAM
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        if let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) { WaitForSingleObject(h, INFINITE); let _ = CloseHandle(h); }
    }
    restore();
}
