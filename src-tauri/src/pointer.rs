//! Custom user pointers (.cur, .ani, .png, .webp, .gif): safe decoding, border trimming, persistent storage, and scaled caching.
use image::{ImageFormat, ImageReader, RgbaImage};
use serde::{Deserialize, Serialize};
use std::{fs, io::Cursor, path::Path, time::SystemTime};
use windows::{core::HSTRING, Win32::{Graphics::Gdi::*, UI::WindowsAndMessaging::*}};

pub const MAX_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_DIM: u32 = 4096;
pub const MAX_STORED: u32 = 256;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomPointer {
    pub w: u32,
    pub h: u32,
    /// Straight (unpremultiplied) RGBA8 pixel data (w * h * 4 bytes).
    pub rgba: Vec<u8>,
    pub hot_x: u32,
    pub hot_y: u32,
}

#[derive(Serialize, Deserialize)]
struct Meta {
    hot_x: u32,
    hot_y: u32,
}

/// Scaled and premultiplied pointer image (BGRA or RGBA), ready to blit onto rendered frames.
#[derive(Clone)]
pub struct ScaledPointer {
    pub w: usize,
    pub h: usize,
    pub hot_x: i32,
    pub hot_y: i32,
    pub pixels: Vec<u32>,
}

/// Cache to avoid disk I/O, decoding, or rescaling on every frame.
#[derive(Default)]
pub struct PointerCache {
    src: Option<CustomPointer>,
    ver: u64,
    scaled: Option<(u64, usize, bool, ScaledPointer)>,
}

impl PointerCache {
    pub fn set(&mut self, ptr: Option<CustomPointer>) {
        self.src = ptr;
        self.ver = self.ver.wrapping_add(1);
        self.scaled = None;
    }

    pub fn get(&self) -> Option<&CustomPointer> { self.src.as_ref() }
    pub fn has(&self) -> bool { self.src.is_some() }

    /// Returns a scaled version for scale factor `k` (100% at 96 DPI => 32 px on the long edge).
    pub fn scaled(&mut self, k: f32, bgra: bool) -> Option<&ScaledPointer> {
        if !k.is_finite() { return None; }
        let src = self.src.as_ref()?;
        let target_long = (32.0 * k).round().clamp(4.0, MAX_STORED as f32) as usize;
        let hit = self.scaled.as_ref().is_some_and(|(v, tl, b, _)| *v == self.ver && *tl == target_long && *b == bgra);
        if !hit {
            let sp = scale_premul(src, target_long, bgra);
            self.scaled = Some((self.ver, target_long, bgra, sp));
        }
        self.scaled.as_ref().map(|(_, _, _, sp)| sp)
    }
}

pub fn mtimes(dir: &Path) -> (Option<SystemTime>, Option<SystemTime>) {
    (
        fs::metadata(dir.join("pointer.png")).and_then(|m| m.modified()).ok(),
        fs::metadata(dir.join("pointer.json")).and_then(|m| m.modified()).ok(),
    )
}

pub fn remove(dir: &Path) {
    let _ = fs::remove_file(dir.join("pointer.png"));
    let _ = fs::remove_file(dir.join("pointer.json"));
}

fn rename_retry(tmp: &Path, dst: &Path) -> std::io::Result<()> {
    let mut last_err = None;
    for attempt in 0..4 {
        match fs::rename(tmp, dst) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last_err = Some(e);
                if attempt < 3 { std::thread::sleep(std::time::Duration::from_millis(15)); }
            }
        }
    }
    let _ = fs::remove_file(tmp);
    Err(last_err.unwrap())
}

/// Atomically writes `pointer.png` and `pointer.json` via temporary files (never stores the original source path).
pub fn save(dir: &Path, ptr: &CustomPointer) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|_| "Could not create pointer storage folder".to_string())?;
    let img = RgbaImage::from_raw(ptr.w, ptr.h, ptr.rgba.clone()).ok_or("Invalid pointer image data")?;
    let pid = std::process::id();
    let png_tmp = dir.join(format!("pointer.{pid}.png.tmp"));
    let png_dst = dir.join("pointer.png");
    let mut png_bytes = Vec::new();
    img.write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png).map_err(|_| "Could not encode pointer image")?;
    fs::write(&png_tmp, &png_bytes).map_err(|_| "Could not write pointer image")?;
    rename_retry(&png_tmp, &png_dst).map_err(|_| "Could not save pointer image")?;
    save_hotspot(dir, ptr.hot_x.min(ptr.w.saturating_sub(1)), ptr.hot_y.min(ptr.h.saturating_sub(1)))
}

pub fn save_hotspot(dir: &Path, hot_x: u32, hot_y: u32) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|_| "Could not create hotspot storage folder".to_string())?;
    let meta = serde_json::to_vec_pretty(&Meta { hot_x, hot_y }).map_err(|_| "Could not encode hotspot")?;
    let pid = std::process::id();
    let tmp = dir.join(format!("pointer.{pid}.json.tmp"));
    let dst = dir.join("pointer.json");
    fs::write(&tmp, &meta).map_err(|_| "Could not write hotspot")?;
    rename_retry(&tmp, &dst).map_err(|_| "Could not save hotspot".to_string())
}

/// Reloads `pointer.png` and `pointer.json`. Returns `None` if missing, corrupted, or fully transparent.
pub fn load(dir: &Path) -> Option<CustomPointer> {
    let bytes = fs::read(dir.join("pointer.png")).ok()?;
    if bytes.is_empty() || bytes.len() > MAX_BYTES { return None; }
    let (w, h) = ImageReader::new(Cursor::new(&bytes)).with_guessed_format().ok()?.into_dimensions().ok()?;
    if w == 0 || h == 0 || w > MAX_DIM || h > MAX_DIM { return None; }
    let img = ImageReader::new(Cursor::new(&bytes)).with_guessed_format().ok()?.decode().ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 || w > MAX_DIM || h > MAX_DIM { return None; }
    let rgba = img.into_raw();
    if rgba.len() != (w as usize).saturating_mul(h as usize).saturating_mul(4) { return None; }
    if !rgba.as_chunks::<4>().0.iter().any(|p| p[3] > 0) { return None; }
    let meta: Option<Meta> = fs::read(dir.join("pointer.json")).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let (hx, hy) = match meta {
        Some(m) => (m.hot_x.min(w - 1), m.hot_y.min(h - 1)),
        None => first_opaque(&rgba, w, h)?,
    };
    Some(CustomPointer { w, h, rgba, hot_x: hx, hot_y: hy })
}

pub fn is_cursor_ext(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "cur" | "ani"))
}

pub fn is_supported_ext(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "cur" | "ani" | "png" | "webp" | "gif"))
}

/// Imports a user-selected file (.cur, .ani, .png, .webp, .gif), validates size before decoding, trims transparent borders, and downscales to <= 256 px.
pub fn import_file(path: &Path) -> Result<CustomPointer, String> {
    if !is_supported_ext(path) {
        return Err("Only .cur, .ani, .png, .webp, and .gif files are supported".into());
    }
    let meta = fs::metadata(path).map_err(|_| "Could not read selected file")?;
    let len = meta.len();
    if len == 0 { return Err("File is empty".into()); }
    if len > MAX_BYTES as u64 { return Err("File is too large (max 8 MB)".into()); }
    if is_cursor_ext(path) {
        let (rgba, w, h, hx, hy) = load_win_cursor(path)?;
        finalize_image(&rgba, w, h, Some((hx, hy)))
    } else {
        let bytes = fs::read(path).map_err(|_| "Could not read selected file")?;
        import_image_bytes(&bytes)
    }
}

pub fn import_image_bytes(bytes: &[u8]) -> Result<CustomPointer, String> {
    if bytes.is_empty() { return Err("File is empty".into()); }
    if bytes.len() > MAX_BYTES { return Err("File is too large (max 8 MB)".into()); }
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().map_err(|_| "File is not a valid image")?;
    let (w, h) = reader.into_dimensions().map_err(|_| "File is not a valid image")?;
    if w == 0 || h == 0 || w > MAX_DIM || h > MAX_DIM {
        return Err("Image exceeds maximum size of 4096x4096".into());
    }
    let img = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format().map_err(|_| "File is not a valid image")?
        .decode().map_err(|_| "Could not decode image")?
        .into_rgba8();
    finalize_image(&img.into_raw(), w, h, None)
}

fn first_opaque(rgba: &[u8], w: u32, h: u32) -> Option<(u32, u32)> {
    let mut fallback = None;
    for y in 0..h {
        for x in 0..w {
            let a = rgba[((y * w + x) * 4 + 3) as usize];
            if a >= 128 { return Some((x, y)); }
            if a > 0 && fallback.is_none() { fallback = Some((x, y)); }
        }
    }
    fallback
}

/// Trims transparent margins (adjusting the hotspot accordingly) and scales the long edge to at most 256 px without dark fringes.
pub fn finalize_image(rgba: &[u8], w: u32, h: u32, hotspot: Option<(u32, u32)>) -> Result<CustomPointer, String> {
    if w == 0 || h == 0 || rgba.len() != (w as usize) * (h as usize) * 4 {
        return Err("Invalid image data".into());
    }
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (w, h, 0u32, 0u32);
    for y in 0..h {
        for x in 0..w {
            if rgba[((y * w + x) * 4 + 3) as usize] > 0 {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if min_x > max_x || min_y > max_y {
        return Err("Image is completely transparent".into());
    }
    let (hx0, hy0) = hotspot.unwrap_or_else(|| first_opaque(rgba, w, h).unwrap_or((min_x, min_y)));
    let tw = max_x - min_x + 1;
    let th = max_y - min_y + 1;
    let mut trimmed = vec![0u8; (tw * th * 4) as usize];
    for y in 0..th {
        let src_off = (((min_y + y) * w + min_x) * 4) as usize;
        let dst_off = (y * tw * 4) as usize;
        trimmed[dst_off..dst_off + (tw * 4) as usize].copy_from_slice(&rgba[src_off..src_off + (tw * 4) as usize]);
    }
    let hx = hx0.saturating_sub(min_x).min(tw - 1);
    let hy = hy0.saturating_sub(min_y).min(th - 1);
    if tw.max(th) <= MAX_STORED {
        return Ok(CustomPointer { w: tw, h: th, rgba: trimmed, hot_x: hx, hot_y: hy });
    }
    let (nw, nh) = fit_dims(tw, th, MAX_STORED);
    let resized = resize_rgba_premul(&trimmed, tw as usize, th as usize, nw as usize, nh as usize);
    let nhx = map_hot(hx, tw, nw);
    let nhy = map_hot(hy, th, nh);
    Ok(CustomPointer { w: nw, h: nh, rgba: resized, hot_x: nhx, hot_y: nhy })
}

fn fit_dims(w: u32, h: u32, max_side: u32) -> (u32, u32) {
    if w >= h {
        (max_side, ((h as f32 * max_side as f32 / w as f32).round() as u32).max(1))
    } else {
        (((w as f32 * max_side as f32 / h as f32).round() as u32).max(1), max_side)
    }
}

fn map_hot(hot: u32, src: u32, dst: u32) -> u32 {
    if src == 0 || dst <= 1 { return 0; }
    (((hot as f32 + 0.5) * dst as f32 / src as f32).floor() as i32).clamp(0, dst as i32 - 1) as u32
}

/// Downscales an RGBA8 image in premultiplied space (area/bilinear) to avoid dark fringes along semi-transparent edges.
fn resize_rgba_premul(src: &[u8], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<u8> {
    let premul = sample_premul_f32(src, sw, sh, dw, dh);
    let mut out = vec![0u8; dw * dh * 4];
    for (i, p) in premul.iter().enumerate() {
        let a = p[3].clamp(0.0, 1.0);
        if a <= 1.0 / 510.0 { continue; }
        out[i * 4] = ((p[0] / a).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        out[i * 4 + 1] = ((p[1] / a).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        out[i * 4 + 2] = ((p[2] / a).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        out[i * 4 + 3] = (a * 255.0 + 0.5) as u8;
    }
    out
}

/// Scales an RGBA8 image into a premultiplied u32 buffer (BGRA or RGBA) ready for direct canvas blitting.
pub fn scale_premul(src: &CustomPointer, target_long: usize, bgra: bool) -> ScaledPointer {
    let (dw, dh) = fit_dims(src.w, src.h, target_long as u32);
    let (dw, dh) = (dw as usize, dh as usize);
    let premul = sample_premul_f32(&src.rgba, src.w as usize, src.h as usize, dw, dh);
    let mut pixels = vec![0u32; dw * dh];
    for (i, p) in premul.iter().enumerate() {
        let r = (p[0].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        let g = (p[1].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        let b = (p[2].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        let a = (p[3].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        pixels[i] = if bgra { u32::from_le_bytes([b, g, r, a]) } else { u32::from_le_bytes([r, g, b, a]) };
    }
    ScaledPointer {
        w: dw,
        h: dh,
        hot_x: map_hot(src.hot_x, src.w, dw as u32) as i32,
        hot_y: map_hot(src.hot_y, src.h, dh as u32) as i32,
        pixels,
    }
}

/// Separable horizontal/vertical resampling in premultiplied alpha space (area average when shrinking, bilinear when enlarging).
fn sample_premul_f32(src: &[u8], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<[f32; 4]> {
    let make_spans = |s: usize, d: usize| -> Vec<Vec<(usize, f32)>> {
        if d <= s {
            let k = s as f32 / d as f32;
            (0..d).map(|i| {
                let (a, b) = (i as f32 * k, (i + 1) as f32 * k);
                (a as usize..(b.ceil() as usize).min(s))
                    .map(|idx| (idx, (((idx + 1) as f32).min(b) - (idx as f32).max(a)) / k))
                    .filter(|&(_, w)| w > 0.0)
                    .collect()
            }).collect()
        } else {
            (0..d).map(|i| {
                let c = ((i as f32 + 0.5) * s as f32 / d as f32 - 0.5).clamp(0.0, (s - 1) as f32);
                let i0 = c.floor() as usize;
                let i1 = (i0 + 1).min(s - 1);
                let f = c - i0 as f32;
                if i0 == i1 { vec![(i0, 1.0)] } else { vec![(i0, 1.0 - f), (i1, f)] }
            }).collect()
        }
    };
    let xs = make_spans(sw, dw);
    let ys = make_spans(sh, dh);
    let mut rows = vec![[0f32; 4]; sh * dw];
    for y in 0..sh {
        for (x, span) in xs.iter().enumerate() {
            let mut acc = [0f32; 4];
            for &(sx, w) in span {
                let off = (y * sw + sx) * 4;
                let a = src[off + 3] as f32 / 255.0;
                if a == 0.0 { continue; }
                let wa = w * a;
                acc[0] += (src[off] as f32 / 255.0) * wa;
                acc[1] += (src[off + 1] as f32 / 255.0) * wa;
                acc[2] += (src[off + 2] as f32 / 255.0) * wa;
                acc[3] += wa;
            }
            rows[y * dw + x] = acc;
        }
    }
    let mut out = vec![[0f32; 4]; dh * dw];
    for (y, span) in ys.iter().enumerate() {
        for x in 0..dw {
            let mut acc = [0f32; 4];
            for &(sy, w) in span {
                let p = rows[sy * dw + x];
                for c in 0..4 { acc[c] += p[c] * w; }
            }
            out[y * dw + x] = acc;
        }
    }
    out
}

/// Blits a premultiplied `ScaledPointer` onto an `n x n` buffer `px` with its hotspot aligned to `(cx, cy)`.
pub fn blit_scaled(px: &mut [u32], n: usize, cx: f32, cy: f32, sp: &ScaledPointer) {
    let ox = cx.round() as i32 - sp.hot_x;
    let oy = cy.round() as i32 - sp.hot_y;
    let ni = n as i32;
    for y in 0..sp.h as i32 {
        let dy = oy + y;
        if dy < 0 || dy >= ni { continue; }
        let row_dst = dy as usize * n;
        let row_src = y as usize * sp.w;
        for x in 0..sp.w as i32 {
            let dx = ox + x;
            if dx < 0 || dx >= ni { continue; }
            let s = sp.pixels[row_src + x as usize].to_le_bytes();
            if s[3] == 0 { continue; }
            let idx = row_dst + dx as usize;
            if s[3] == 255 {
                px[idx] = sp.pixels[row_src + x as usize];
            } else {
                let d = px[idx].to_le_bytes();
                let inv = (255 - s[3]) as u32;
                let r0 = (s[0] as u32 + (d[0] as u32 * inv + 127) / 255).min(255) as u8;
                let r1 = (s[1] as u32 + (d[1] as u32 * inv + 127) / 255).min(255) as u8;
                let r2 = (s[2] as u32 + (d[2] as u32 * inv + 127) / 255).min(255) as u8;
                let ra = (s[3] as u32 + (d[3] as u32 * inv + 127) / 255).min(255) as u8;
                px[idx] = u32::from_le_bytes([r0, r1, r2, ra]);
            }
        }
    }
}

// ---- Decode .cur / .ani via Win32 LoadImageW + GetIconInfo + black/white DIB pair with RAII guards for all GDI handles ----

struct CursorGuard(HCURSOR);
impl Drop for CursorGuard { fn drop(&mut self) { unsafe { let _ = DestroyCursor(self.0); } } }

struct ObjGuard(HGDIOBJ);
impl Drop for ObjGuard { fn drop(&mut self) { if !self.0.is_invalid() { unsafe { let _ = DeleteObject(self.0); } } } }

struct DcGuard(HDC);
impl Drop for DcGuard { fn drop(&mut self) { if !self.0.is_invalid() { unsafe { let _ = DeleteDC(self.0); } } } }

fn load_win_cursor(path: &Path) -> Result<(Vec<u8>, u32, u32, u32, u32), String> {
    unsafe {
        let hpath = HSTRING::from(path.as_os_str());
        let h = LoadImageW(None, &hpath, IMAGE_CURSOR, 0, 0, LR_LOADFROMFILE)
            .map_err(|_| "Could not load cursor file (.cur / .ani)".to_string())?;
        let cur = CursorGuard(HCURSOR(h.0));
        let mut info = ICONINFO::default();
        GetIconInfo(HICON(cur.0.0), &mut info).map_err(|_| "Could not query cursor info".to_string())?;
        let _mask_g = ObjGuard(info.hbmMask.into());
        let _col_g = ObjGuard(info.hbmColor.into());

        let (w, h_px) = if !info.hbmColor.is_invalid() {
            let mut bm = BITMAP::default();
            if GetObjectW(info.hbmColor.into(), size_of::<BITMAP>() as i32, Some((&raw mut bm).cast())) == 0 {
                return Err("Could not read cursor dimensions".into());
            }
            (bm.bmWidth.unsigned_abs(), bm.bmHeight.unsigned_abs())
        } else {
            let mut bm = BITMAP::default();
            if GetObjectW(info.hbmMask.into(), size_of::<BITMAP>() as i32, Some((&raw mut bm).cast())) == 0 {
                return Err("Could not read cursor dimensions".into());
            }
            (bm.bmWidth.unsigned_abs(), (bm.bmHeight.unsigned_abs() / 2).max(1))
        };
        if w == 0 || h_px == 0 || w > MAX_DIM || h_px > MAX_DIM {
            return Err("Cursor dimensions exceed 4096x4096".into());
        }
        let hx = info.xHotspot.min(w - 1);
        let hy = info.yHotspot.min(h_px - 1);

        let black = render_cursor_on_bg(cur.0, w, h_px, 0x0000_0000)?;
        let white = render_cursor_on_bg(cur.0, w, h_px, 0x00FF_FFFF)?;

        let mut rgba = vec![0u8; (w * h_px * 4) as usize];
        for i in 0..(w * h_px) as usize {
            let [bb, bg, br, _] = black[i].to_le_bytes();
            let [wb, wg, wr, _] = white[i].to_le_bytes();
            // Inverted pixels of monochrome cursors (brighter on black than on white) -> render as solid black
            if wr < br || wg < bg || wb < bb {
                rgba[i * 4..i * 4 + 4].copy_from_slice(&[0, 0, 0, 255]);
                continue;
            }
            let diff = ((wr - br) as u32 + (wg - bg) as u32 + (wb - bb) as u32 + 1) / 3;
            let a = 255u32.saturating_sub(diff);
            if a == 0 { continue; }
            rgba[i * 4] = ((br as u32 * 255 + a / 2) / a).min(255) as u8;
            rgba[i * 4 + 1] = ((bg as u32 * 255 + a / 2) / a).min(255) as u8;
            rgba[i * 4 + 2] = ((bb as u32 * 255 + a / 2) / a).min(255) as u8;
            rgba[i * 4 + 3] = a as u8;
        }
        Ok((rgba, w, h_px, hx, hy))
    }
}

struct SelectGuard(HDC, HGDIOBJ);
impl Drop for SelectGuard { fn drop(&mut self) { if !self.0.is_invalid() && !self.1.is_invalid() { unsafe { let _ = SelectObject(self.0, self.1); } } } }

unsafe fn render_cursor_on_bg(cur: HCURSOR, w: u32, h: u32, fill_bgra: u32) -> Result<Vec<u32>, String> {
    let dc = DcGuard(CreateCompatibleDC(None));
    if dc.0.is_invalid() { return Err("Could not create cursor rendering DC".into()); }
    let bi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32),
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    let bmp = CreateDIBSection(Some(dc.0), &bi, DIB_RGB_COLORS, &mut bits, None, 0)
        .map_err(|_| "Could not create 32-bit DIB".to_string())?;
    let _bmp_g = ObjGuard(bmp.into());
    if bits.is_null() { return Err("DIB section returned null pixel buffer".into()); }
    let _sel_g = SelectGuard(dc.0, SelectObject(dc.0, bmp.into()));
    let slice = std::slice::from_raw_parts_mut(bits.cast::<u32>(), (w * h) as usize);
    slice.fill(fill_bgra);
    let ok = DrawIconEx(dc.0, 0, 0, HICON(cur.0), w as i32, h as i32, 0, None, DI_NORMAL);
    let _ = GdiFlush();
    let out = slice.to_vec();
    ok.map_err(|_| "Could not draw cursor".to_string())?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    use windows::Win32::System::Threading::{GetCurrentProcess, GetGuiResources, GR_GDIOBJECTS};

    static SEQ: AtomicU32 = AtomicU32::new(0);
    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("pawsor-ptr-{tag}-{}-{}", std::process::id(), SEQ.fetch_add(1, Ordering::Relaxed)));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn make_png(w: u32, h: u32, fill: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
        let mut img = RgbaImage::new(w, h);
        for y in 0..h {
            for x in 0..w { img.put_pixel(x, y, image::Rgba(fill(x, y))); }
        }
        let mut out = Vec::new();
        img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png).unwrap();
        out
    }

    /// Builds a valid 32-bit ARGB .cur file with hotspot (hx, hy) and a solid red pixel at (hx, hy).
    fn make_cur_32bit(w: u8, h: u8, hx: u16, hy: u16) -> Vec<u8> {
        let wi = w as usize;
        let hi = h as usize;
        let xor_sz = wi * hi * 4;
        let and_stride = wi.div_ceil(32) * 4;
        let and_sz = and_stride * hi;
        let img_sz = 40 + xor_sz + and_sz;
        let mut b = Vec::new();
        // ICONDIR: reserved=0, type=2 (cursor), count=1
        b.extend_from_slice(&0u16.to_le_bytes());
        b.extend_from_slice(&2u16.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        // ICONDIRENTRY
        b.push(w); b.push(h); b.push(0); b.push(0);
        b.extend_from_slice(&hx.to_le_bytes());
        b.extend_from_slice(&hy.to_le_bytes());
        b.extend_from_slice(&(img_sz as u32).to_le_bytes());
        b.extend_from_slice(&22u32.to_le_bytes()); // offset = 6 + 16
        // BITMAPINFOHEADER (biHeight = 2 * h)
        b.extend_from_slice(&40u32.to_le_bytes());
        b.extend_from_slice(&(w as i32).to_le_bytes());
        b.extend_from_slice(&(h as i32 * 2).to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&32u16.to_le_bytes());
        b.extend_from_slice(&[0u8; 24]);
        // XOR bitmap (bottom-up BGRA)
        let mut xor = vec![0u8; xor_sz];
        for y in 0..hi {
            for x in 0..wi {
                let row = hi - 1 - y;
                let off = (row * wi + x) * 4;
                if x == hx as usize && y == hy as usize {
                    xor[off..off + 4].copy_from_slice(&[0, 0, 255, 255]); // Red in BGRA
                } else if (4..=12).contains(&x) && (4..=12).contains(&y) {
                    xor[off..off + 4].copy_from_slice(&[255, 128, 0, 128]); // semi-transparent cyan-blue
                }
            }
        }
        b.extend_from_slice(&xor);
        b.extend_from_slice(&vec![0u8; and_sz]);
        b
    }

    /// Builds a 1-bit monochrome .cur file containing white, black, and inverted (AND=1, XOR=1) pixels.
    fn make_cur_mono(hx: u16, hy: u16) -> Vec<u8> {
        let (w, h) = (16usize, 16usize);
        let stride = 4usize; // 32-bit aligned
        let img_sz = 40 + 8 + stride * h * 2;
        let mut b = Vec::new();
        b.extend_from_slice(&0u16.to_le_bytes());
        b.extend_from_slice(&2u16.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.push(w as u8); b.push(h as u8); b.push(0); b.push(0);
        b.extend_from_slice(&hx.to_le_bytes());
        b.extend_from_slice(&hy.to_le_bytes());
        b.extend_from_slice(&(img_sz as u32).to_le_bytes());
        b.extend_from_slice(&22u32.to_le_bytes());
        // BITMAPINFOHEADER (1bpp, 2 palette entries)
        b.extend_from_slice(&40u32.to_le_bytes());
        b.extend_from_slice(&(w as i32).to_le_bytes());
        b.extend_from_slice(&(h as i32 * 2).to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&[0u8; 24]);
        // Palette: 0 = black, 1 = white
        b.extend_from_slice(&[0, 0, 0, 0, 255, 255, 255, 0]);
        // XOR mask (bottom-up): (2,2)=0(black), (3,2)=1(white), (4,2)=1(invert)
        let mut xor = vec![0u8; stride * h];
        let mut and = vec![0xFFu8; stride * h]; // 1 = transparent
        let set_bit = |buf: &mut [u8], x: usize, y: usize, val: bool| {
            let row = h - 1 - y;
            let byte = &mut buf[row * stride + x / 8];
            let bit = 7 - (x % 8);
            if val { *byte |= 1 << bit; } else { *byte &= !(1 << bit); }
        };
        set_bit(&mut and, 2, 2, false); set_bit(&mut xor, 2, 2, false); // opaque black
        set_bit(&mut and, 3, 2, false); set_bit(&mut xor, 3, 2, true);  // opaque white
        set_bit(&mut and, 4, 2, true);  set_bit(&mut xor, 4, 2, true);  // inverted -> must become opaque black!
        b.extend_from_slice(&xor);
        b.extend_from_slice(&and);
        b
    }

    #[test]
    fn save_load_roundtrip_and_corrupt_fallback() {
        let dir = temp_dir("rt");
        let png = make_png(20, 20, |x, y| if (4..14).contains(&x) && (5..15).contains(&y) { [240, 80, 40, 255] } else { [0, 0, 0, 0] });
        let mut ptr = import_image_bytes(&png).unwrap();
        assert_eq!((ptr.w, ptr.h), (10, 10));
        ptr.hot_x = 3; ptr.hot_y = 6;
        save(&dir, &ptr).unwrap();
        let loaded = load(&dir).unwrap();
        assert_eq!(loaded, ptr);

        // Corrupted pointer.png -> return None (so the app falls back to "cat")
        fs::write(dir.join("pointer.png"), b"not a png").unwrap();
        assert!(load(&dir).is_none());
        remove(&dir);
        assert!(load(&dir).is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn hotspot_preserved_after_trim_and_all_dpi_size_combos() {
        // 32x32 image with 6px left and 8px top transparent margins; solid red pixel at (10, 12) is hotspot (6+4, 8+4)
        let mut rgba = vec![0u8; 32 * 32 * 4];
        for y in 8..24 {
            for x in 6..22 {
                let off = (y * 32 + x) * 4;
                let col = if x == 10 && y == 12 { [255, 0, 0, 255] } else { [0, 255, 0, 255] };
                rgba[off..off + 4].copy_from_slice(&col);
            }
        }
        let ptr = finalize_image(&rgba, 32, 32, Some((10, 12))).unwrap();
        assert_eq!((ptr.w, ptr.h, ptr.hot_x, ptr.hot_y), (16, 16, 4, 4));

        let mut cache = PointerCache::default();
        cache.set(Some(ptr));
        for dpi in [96.0f32, 144.0, 192.0] {
            for sz in [50.0f32, 100.0, 150.0] {
                let k = (dpi / 96.0) * (sz / 100.0);
                let sp = cache.scaled(k, true).unwrap();
                let n = 192usize;
                let mut buf = vec![0u32; n * n];
                let (cx, cy) = (96.0, 96.0);
                blit_scaled(&mut buf, n, cx, cy, sp);
                let center = buf[96 * n + 96].to_le_bytes(); // BGRA exactly at hotspot (96, 96)
                assert_eq!(center[3], 255, "alpha at hotspot for dpi={dpi} sz={sz}");
                assert!(center[2] > center[1] && center[2] >= 120, "red pixel at hotspot must land on (96,96) for dpi={dpi} sz={sz}: {center:?}");
            }
        }
    }

    #[test]
    fn color_order_bgra_vs_rgba_and_no_black_fringe() {
        // 16x16 semi-transparent red image (alpha=128) against transparency -> downscale to 8x8
        let mut rgba = vec![0u8; 16 * 16 * 4];
        for y in 0..16 {
            for x in 0..16 {
                let off = (y * 16 + x) * 4;
                rgba[off..off + 4].copy_from_slice(&[255, 20, 10, 128]);
            }
        }
        let ptr = finalize_image(&rgba, 16, 16, Some((0, 0))).unwrap();
        let sp_bgra = scale_premul(&ptr, 8, true);
        let sp_rgba = scale_premul(&ptr, 8, false);
        let b = sp_bgra.pixels[0].to_le_bytes(); // [B, G, R, A] premul
        let r = sp_rgba.pixels[0].to_le_bytes(); // [R, G, B, A] premul
        assert!(b[2] > 110 && b[0] < 20, "BGRA must place red in channel 2: {b:?}");
        assert!(r[0] > 110 && r[2] < 20, "RGBA must place red in channel 0: {r:?}");
        assert!((b[3] as i32 - 128).abs() <= 2);
        // Unpremultiply to verify there is no dark fringe (R must stay ~255)
        let un_r = (r[0] as f32 / (r[3] as f32 / 255.0)).round();
        assert!(un_r >= 245.0, "must not produce dark fringe when downscaling semi-transparent pixels: R={un_r}");
    }

    #[test]
    fn rejects_invalid_inputs() {
        assert!(import_image_bytes(&[]).is_err());
        assert!(import_image_bytes(b"not an image at all").is_err());
        assert!(import_image_bytes(&vec![0u8; MAX_BYTES + 1]).is_err());
        let blank = make_png(16, 16, |_, _| [0, 0, 0, 0]);
        assert!(import_image_bytes(&blank).is_err());
    }

    #[test]
    fn loads_32bit_and_monochrome_cur_without_gdi_leak() {
        let dir = temp_dir("cur");
        let cur32 = dir.join("test32.cur");
        fs::write(&cur32, make_cur_32bit(16, 16, 2, 3)).unwrap();
        let p32 = import_file(&cur32).unwrap();
        // Solid red pixel at (2, 3) becomes the top-left corner after trimming -> hotspot (0, 0)
        assert_eq!((p32.hot_x, p32.hot_y), (0, 0));
        assert_eq!(&p32.rgba[0..4], &[255, 0, 0, 255]);

        let cur1 = dir.join("test1.cur");
        fs::write(&cur1, make_cur_mono(2, 2)).unwrap();
        let p1 = import_file(&cur1).unwrap();
        assert_eq!((p1.w, p1.h, p1.hot_x, p1.hot_y), (3, 1, 0, 0));
        assert_eq!(&p1.rgba[0..4], &[0, 0, 0, 255]);       // black
        assert_eq!(&p1.rgba[4..8], &[255, 255, 255, 255]); // white
        assert_eq!(&p1.rgba[8..12], &[0, 0, 0, 255]);      // inverted -> solid black

        // Also test against a real Windows system .cur file if present
        let sys_cur = Path::new(r"C:\Windows\Cursors\aero_arrow.cur");
        if sys_cur.is_file() {
            let ps = import_file(sys_cur).unwrap();
            assert!(ps.w > 0 && ps.h > 0);
        }

        // Import 200 times: GDI object count must not grow
        let proc = unsafe { GetCurrentProcess() };
        let _ = import_file(&cur32).unwrap(); // warm-up
        let gdi_before = unsafe { GetGuiResources(proc, GR_GDIOBJECTS) };
        for _ in 0..200 {
            let _ = import_file(&cur32).unwrap();
        }
        let gdi_after = unsafe { GetGuiResources(proc, GR_GDIOBJECTS) };
        assert!(gdi_after <= gdi_before + 2, "GDI handle leak: before={gdi_before} after={gdi_after}");
        let _ = fs::remove_dir_all(&dir);
    }
}
