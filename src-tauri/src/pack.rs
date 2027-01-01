//! Model packs: pack.json + sprite sheets. Handles reading, importing (zip or single image), and in-RAM frame compression.
use image::{codecs::{gif::GifDecoder, webp::WebPDecoder}, AnimationDecoder, ImageFormat, ImageReader, RgbaImage};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io::{Cursor, Read}, path::Path};

pub const BUILTIN: &str = "gau";
pub const BUILTINS: [&str; 30] = [
    "gau", "cam", "tom", "draco", "capybara", "corgi", "bunny", "redpanda", "axolotl", "gojo", "cinna",
    "pompompurin", "kuromi", "hamster", "frog", "octopus", "seal", "dragon", "shiba", "duck",
    "oiia", "bananacat", "bongocat", "popcat", "nyancat", "sus", "goose",
    "sharkpup", "chiikawa", "jellyfish",
];
static GAU_ICON: &[u8] = include_bytes!("../../packs/gau/icon.png");
static CAM_ICON: &[u8] = include_bytes!("../../packs/cam/icon.png");
static TOM_ICON: &[u8] = include_bytes!("../../packs/tom/icon.png");
static DRACO_ICON: &[u8] = include_bytes!("../../packs/draco/icon.png");
static CAPYBARA_ICON: &[u8] = include_bytes!("../../packs/capybara/icon.png");
static CORGI_ICON: &[u8] = include_bytes!("../../packs/corgi/icon.png");
static BUNNY_ICON: &[u8] = include_bytes!("../../packs/bunny/icon.png");
static REDPANDA_ICON: &[u8] = include_bytes!("../../packs/redpanda/icon.png");
static AXOLOTL_ICON: &[u8] = include_bytes!("../../packs/axolotl/icon.png");
static GOJO_ICON: &[u8] = include_bytes!("../../packs/gojo/icon.png");
static CINNA_ICON: &[u8] = include_bytes!("../../packs/cinna/icon.png");
static POMPOMPURIN_ICON: &[u8] = include_bytes!("../../packs/pompompurin/icon.png");
static KUROMI_ICON: &[u8] = include_bytes!("../../packs/kuromi/icon.png");
static HAMSTER_ICON: &[u8] = include_bytes!("../../packs/hamster/icon.png");
static FROG_ICON: &[u8] = include_bytes!("../../packs/frog/icon.png");
static OCTOPUS_ICON: &[u8] = include_bytes!("../../packs/octopus/icon.png");
static SEAL_ICON: &[u8] = include_bytes!("../../packs/seal/icon.png");
static DRAGON_ICON: &[u8] = include_bytes!("../../packs/dragon/icon.png");
static SHIBA_ICON: &[u8] = include_bytes!("../../packs/shiba/icon.png");
static DUCK_ICON: &[u8] = include_bytes!("../../packs/duck/icon.png");
static OIIA_ICON: &[u8] = include_bytes!("../../packs/oiia/icon.png");
static BANANACAT_ICON: &[u8] = include_bytes!("../../packs/bananacat/icon.png");
static BONGOCAT_ICON: &[u8] = include_bytes!("../../packs/bongocat/icon.png");
static POPCAT_ICON: &[u8] = include_bytes!("../../packs/popcat/icon.png");
static NYANCAT_ICON: &[u8] = include_bytes!("../../packs/nyancat/icon.png");
static SUS_ICON: &[u8] = include_bytes!("../../packs/sus/icon.png");
static GOOSE_ICON: &[u8] = include_bytes!("../../packs/goose/icon.png");
static SHARKPUP_ICON: &[u8] = include_bytes!("../../packs/sharkpup/icon.png");
static CHIIKAWA_ICON: &[u8] = include_bytes!("../../packs/chiikawa/icon.png");
static JELLYFISH_ICON: &[u8] = include_bytes!("../../packs/jellyfish/icon.png");
static MEOW_WAV: &[u8] = include_bytes!("../../packs/gau/meow.wav");
static HISS_WAV: &[u8] = include_bytes!("../../packs/gau/hiss.wav");
static PURR_WAV: &[u8] = include_bytes!("../../packs/gau/purr.wav");
static DRACO_DOOK_WAV: &[u8] = include_bytes!("../../packs/draco/dook.wav");
static DRACO_HISS_WAV: &[u8] = include_bytes!("../../packs/draco/hiss.wav");
static DRACO_CHUCKLE_WAV: &[u8] = include_bytes!("../../packs/draco/chuckle.wav");
const MAX_FILE: u64 = 64 << 20;

pub fn is_builtin(id: &str) -> bool { BUILTINS.contains(&id) }
pub fn builtin_icon(id: &str) -> Option<&'static [u8]> {
    match id {
        "gau" => Some(GAU_ICON), "cam" => Some(CAM_ICON), "tom" => Some(TOM_ICON), "draco" => Some(DRACO_ICON),
        "capybara" => Some(CAPYBARA_ICON), "corgi" => Some(CORGI_ICON), "bunny" => Some(BUNNY_ICON),
        "redpanda" => Some(REDPANDA_ICON), "axolotl" => Some(AXOLOTL_ICON), "gojo" => Some(GOJO_ICON), "cinna" => Some(CINNA_ICON),
        "pompompurin" => Some(POMPOMPURIN_ICON), "kuromi" => Some(KUROMI_ICON), "hamster" => Some(HAMSTER_ICON),
        "frog" => Some(FROG_ICON), "octopus" => Some(OCTOPUS_ICON), "seal" => Some(SEAL_ICON),
        "dragon" => Some(DRAGON_ICON), "shiba" => Some(SHIBA_ICON), "duck" => Some(DUCK_ICON),
        "oiia" => Some(OIIA_ICON), "bananacat" => Some(BANANACAT_ICON), "bongocat" => Some(BONGOCAT_ICON),
        "popcat" => Some(POPCAT_ICON), "nyancat" => Some(NYANCAT_ICON), "sus" => Some(SUS_ICON),
        "goose" => Some(GOOSE_ICON),
        "sharkpup" => Some(SHARKPUP_ICON), "chiikawa" => Some(CHIIKAWA_ICON), "jellyfish" => Some(JELLYFISH_ICON),
        _ => None,
    }
}
pub fn builtin_sound(model: &str, name: &str) -> Option<&'static [u8]> {
    if matches!(model, "draco" | "capybara" | "corgi" | "bunny" | "redpanda" | "axolotl" | "cinna" | "pompompurin" | "hamster" | "frog" | "octopus" | "seal" | "shiba" | "duck" | "sus" | "goose" | "sharkpup" | "chiikawa" | "jellyfish") {
        return match name { "meow" => Some(DRACO_DOOK_WAV), "rage" => Some(DRACO_HISS_WAV), "purr" => Some(DRACO_CHUCKLE_WAV), _ => None };
    }
    match name { "meow" => Some(MEOW_WAV), "rage" => Some(HISS_WAV), "purr" => Some(PURR_WAV), _ => None }
}

pub fn builtin_pack(id: &str) -> Option<Pack> {
    let name = match id {
        "gau" => "Gau", "cam" => "Orange Cat", "tom" => "Chinese Tom", "draco" => "Draco Ferret",
        "capybara" => "Capybara", "corgi" => "Corgi", "bunny" => "Lop Bunny",
        "redpanda" => "Red Panda", "axolotl" => "Axolotl", "gojo" => "Gojo Cat", "cinna" => "Cinnamoroll",
        "pompompurin" => "Pompompurin", "kuromi" => "Kuromi", "hamster" => "Mochi Hamster",
        "frog" => "Derpy Frog", "octopus" => "Plush Octopus", "seal" => "Harp Seal",
        "dragon" => "Night Fury", "shiba" => "Shiba Bonk", "duck" => "Chubby Duck",
        "oiia" => "OIIA Cat", "bananacat" => "Banana Cat", "bongocat" => "Bongo Cat",
        "popcat" => "Pop Cat", "nyancat" => "Nyan Cat", "sus" => "Among Us",
        "goose" => "Untitled Goose",
        "sharkpup" => "Wesley", "chiikawa" => "Chiikawa", "jellyfish" => "Jellyfish",
        _ => return None,
    };
    let clips = crate::rig::ALL_CLIPS.into_iter().map(|c| {
        let sp = crate::rig::clip_spec(c);
        (c.to_string(), Clip { sheet: format!("{c}.rt"), frames: 60, ms: sp.ms, looped: sp.looped })
    }).collect();
    let sounds = [("meow", "meow.wav"), ("rage", "hiss.wav"), ("purr", "purr.wav")].into_iter().map(|(k, v)| (k.into(), v.into())).collect();
    let gpu_skin = Some(id.to_string());
    Some(Pack { format: 1, id: id.into(), name: name.into(), author: String::new(), frame: 320, anchor: [160, 262], reach: [crate::rig::REACH_X, crate::rig::REACH_Y], directions: 8, gpu_skin, clips, sounds })
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Clip { pub sheet: String, pub frames: u32, pub ms: u64, #[serde(rename = "loop", default)] pub looped: bool }

#[derive(Serialize, Deserialize, Clone)]
pub struct Pack {
    pub format: u32,
    pub id: String,
    pub name: String,
    #[serde(default)] pub author: String,
    pub frame: u32,
    pub anchor: [i32; 2],
    #[serde(default)] pub reach: [f32; 2],
    #[serde(default = "one")] pub directions: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub gpu_skin: Option<String>,
    pub clips: BTreeMap<String, Clip>,
    #[serde(default)] pub sounds: BTreeMap<String, String>,
}
fn one() -> u32 { 1 }

impl Pack {
    /// Returns the 3D GPU skin ID (0..28) for real-time 3D models (built-in or custom packs declaring `gpu_skin`).
    pub fn gpu_skin_id(&self) -> Option<f32> {
        match self.gpu_skin.as_deref() {
            Some("gau") => Some(0.0),
            Some("cam") => Some(1.0),
            Some("tom") => Some(2.0),
            Some("draco") => Some(3.0),
            Some("kitsune") => Some(4.0),
            Some("manta") => Some(5.0),
            Some("capybara") => Some(6.0),
            Some("corgi") => Some(7.0),
            Some("bunny") => Some(8.0),
            Some("redpanda") => Some(9.0),
            Some("axolotl") => Some(10.0),
            Some("gojo") => Some(11.0),
            Some("cinna") => Some(12.0),
            Some("pompompurin") => Some(13.0),
            Some("kuromi") => Some(14.0),
            Some("hamster") => Some(15.0),
            Some("frog") => Some(16.0),
            Some("octopus") => Some(17.0),
            Some("seal") => Some(18.0),
            Some("dragon") => Some(19.0),
            Some("shiba") => Some(20.0),
            Some("duck") => Some(21.0),
            Some("oiia") => Some(22.0),
            Some("bananacat") => Some(23.0),
            Some("bongocat") => Some(24.0),
            Some("popcat") => Some(25.0),
            Some("nyancat") => Some(26.0),
            Some("sus") => Some(27.0),
            Some("goose") => Some(28.0),
            Some("sharkpup") => Some(29.0),
            Some("chiikawa") => Some(30.0),
            Some("jellyfish") => Some(31.0),
            _ => None,
        }
    }

    pub fn open(dir: &Path) -> Result<Pack, String> {
        let mut p: Pack = serde_json::from_slice(&fs::read(dir.join("pack.json")).map_err(|_| "Could not read pack.json")?).map_err(|e| format!("Invalid pack.json format: {e}"))?;
        if p.gpu_skin_id().is_some() {
            p.frame = 320;
            p.anchor = [160, 262];
            p.reach = [crate::rig::REACH_X, crate::rig::REACH_Y];
            p.directions = 8;
            p.clips = crate::rig::ALL_CLIPS.into_iter().map(|c| {
                let sp = crate::rig::clip_spec(c);
                (c.to_string(), Clip { sheet: format!("{c}.rt"), frames: 60, ms: sp.ms, looped: sp.looped })
            }).collect();
        }
        p.check()?;
        Ok(p)
    }

    fn check(&self) -> Result<(), String> {
        let bad = |m: &str| Err(m.to_string());
        if self.format != 1 { return bad("This pack targets a different Pawsor version (requires \"format\": 1)"); }
        if self.gpu_skin.is_some() && self.gpu_skin_id().is_none() { return bad("Unsupported gpu_skin"); }
        if !(16..=512).contains(&self.frame) || !matches!(self.directions, 1 | 8) { return bad("\"frame\" must be between 16 and 512, and \"directions\" must be 1 or 8"); }
        if self.anchor.iter().any(|a| !(0..=self.frame as i32).contains(a)) { return bad("\"anchor\" is outside the frame bounds"); }
        let f = self.frame as f32;
        if self.reach.iter().enumerate().any(|(i, &r)| !r.is_finite() || r < 0. || self.anchor[i] as f32 - r < 0. || self.anchor[i] as f32 + r > f) {
            return bad("\"reach\" extends outside the frame bounds");
        }
        if self.gpu_skin_id().is_none() && !self.clips.contains_key("idle") { return bad("Pack is missing the required \"idle\" clip"); }
        if self.clips.len() > 64 || self.sounds.len() > 16 { return bad("Pack contains too many files"); }
        for (n, c) in &self.clips {
            if !(1..=160).contains(&c.frames) || !(50..=20_000).contains(&c.ms) { return Err(format!("Clip \"{n}\": frame count must be 1..160 and duration 50..20000 ms")); }
        }
        if self.files().any(|f| !plain(f)) { return bad("Invalid file name inside pack"); }
        Ok(())
    }

    fn files(&self) -> impl Iterator<Item = &str> {
        let sheets: Vec<&str> = if self.gpu_skin_id().is_some() { Vec::new() } else { self.clips.values().map(|c| c.sheet.as_str()).collect() };
        sheets.into_iter().chain(self.sounds.values().map(String::as_str))
    }

    /// Closest available clip in this model.
    pub fn nearest(&self, clip: &str) -> &str {
        let mut c = clip;
        while !self.clips.contains_key(c) {
            c = match c {
                "sleep" => "lie", "lie" | "loading" | "purr" | "no" | "corner" => "sit", "run" | "drag" | "roll" => "walk", "file" | "right_drag" => "drag", "hroll" => "roll", "chase" | "skid" => "run",
                "double" => "both", "double_right" => "right", "both" | "right" | "hand" => "left", "rage" => "meow", "hold" => "sit", "play" | "nod" => "hop", _ => "idle",
            };
        }
        self.clips.get_key_value(c).unwrap().0
    }

    /// Slices a sprite sheet into frames scaled to `px`, ordered by direction then frame index.
    pub fn frames(&self, dir: &Path, clip: &str, px: u32) -> Result<Vec<Frame>, String> {
        let c = &self.clips[clip];
        let img = decode(&fs::read(dir.join(&c.sheet)).map_err(|_| format!("Missing file {}", c.sheet))?)?;
        let want = (self.frame * c.frames, self.frame * self.directions);
        if img.dimensions() != want { return Err(format!("{}: image must be exactly {}x{} px", c.sheet, want.0, want.1)); }
        Ok((0..self.directions).flat_map(|d| (0..c.frames).map(move |i| (i, d))).map(|(i, d)| Frame::cut(&img, i * self.frame, d * self.frame, self.frame, px)).collect())
    }
}

fn is_win_reserved(n: &str) -> bool {
    let stem = n.split('.').next().unwrap_or(n);
    matches!(
        stem.to_ascii_uppercase().as_str(),
        "CON" | "PRN" | "AUX" | "NUL"
            | "COM1" | "COM2" | "COM3" | "COM4" | "COM5" | "COM6" | "COM7" | "COM8" | "COM9"
            | "LPT1" | "LPT2" | "LPT3" | "LPT4" | "LPT5" | "LPT6" | "LPT7" | "LPT8" | "LPT9"
    )
}

/// Plain file name without path separators or Windows reserved device names: prevents malicious packs from writing outside the models directory.
pub fn plain(n: &str) -> bool {
    !n.is_empty()
        && n.len() < 100
        && !n.starts_with('.')
        && !n.ends_with('.')
        && !n.ends_with(' ')
        && !is_win_reserved(n)
        && n.chars().all(|c| c.is_alphanumeric() || "-_. ".contains(c))
}

fn fold_latin(c: char) -> char {
    match c as u32 {
        0x00E0..=0x00E5 | 0x0103 | 0x1EA0..=0x1EB7 => 'a',
        0x00E8..=0x00EB | 0x1EB8..=0x1EC7 => 'e',
        0x00EC..=0x00EF | 0x1EC8..=0x1ECB => 'i',
        0x00F2..=0x00F6 | 0x01A1 | 0x1ECC..=0x1EE3 => 'o',
        0x00F9..=0x00FC | 0x01B0 | 0x1EE4..=0x1EF1 => 'u',
        0x00FD | 0x00FF | 0x1EF2..=0x1EF9 => 'y',
        0x0111 => 'd',
        _ => c,
    }
}

fn slug(s: &str) -> String {
    let s: String = s.to_lowercase().chars().map(fold_latin).map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-").chars().take(40).collect()
}

fn decode(bytes: &[u8]) -> Result<RgbaImage, String> {
    let (w, h) = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format().map_err(|e| e.to_string())?
        .into_dimensions().map_err(|e| format!("Corrupted or unsupported image: {e}"))?;
    if w == 0 || h == 0 || w > 8192 || h > 8192 || (w as u64) * (h as u64) > 16_777_216 {
        return Err(format!("Image dimensions {w}x{h} exceed safety limit"));
    }
    Ok(ImageReader::new(Cursor::new(bytes)).with_guessed_format().map_err(|e| e.to_string())?.decode().map_err(|e| format!("Corrupted or unsupported image: {e}"))?.into_rgba8())
}

/// A single frame: cropped bounding box, premultiplied BGRA pixels, run-length encoded (`(len << 1) | is_raw`).
pub struct Frame { pub x: u32, pub y: u32, pub w: u32, data: Box<[u32]> }

impl Frame {
    fn cut(img: &RgbaImage, x0: u32, y0: u32, src: u32, px: u32) -> Frame {
        // separable horizontal then vertical area average: smooth downscaling with no aliasing
        let n = px as usize;
        let k = src as f32 / px as f32;
        let spans: Vec<Vec<(usize, f32)>> = (0..n).map(|i| {
            let (a, b) = (i as f32 * k, (i + 1) as f32 * k);
            (a as usize..(b.ceil() as usize).min(src as usize)).map(|s| (s, ((s + 1) as f32).min(b) - (s as f32).max(a))).filter(|s| s.1 > 0.).map(|(s, w)| (s, w / k)).collect()
        }).collect();
        let mut rows = vec![[0f32; 4]; n * src as usize];
        for y in 0..src as usize {
            for (x, span) in spans.iter().enumerate() {
                for &(s, w) in span {
                    let p = img.get_pixel(x0 + s as u32, y0 + y as u32).0;
                    if p[3] == 0 { continue; }
                    let a = p[3] as f32 * w;
                    let o = &mut rows[y * n + x];
                    for c in 0..3 { o[c] += p[2 - c] as f32 / 255. * a; }
                    o[3] += a;
                }
            }
        }
        let mut out = vec![0u32; n * n];
        for (y, span) in spans.iter().enumerate() {
            for x in 0..n {
                let mut o = [0f32; 4];
                for &(s, w) in span { for c in 0..4 { o[c] += rows[s * n + x][c] * w; } }
                out[y * n + x] = u32::from_le_bytes(o.map(|v| (v + 0.5) as u8));
            }
        }
        Self::pack(&out, n)
    }

    fn pack(px: &[u32], n: usize) -> Frame {
        let filled = |i: usize| px[i] != 0;
        let ys: Vec<usize> = (0..n).filter(|y| (0..n).any(|x| filled(y * n + x))).collect();
        let xs: Vec<usize> = (0..n).filter(|x| (0..n).any(|y| filled(y * n + x))).collect();
        let (Some(&x0), Some(&y0)) = (xs.first(), ys.first()) else { return Frame { x: 0, y: 0, w: 1, data: Box::new([]) } };
        let (x1, y1) = (xs[xs.len() - 1] + 1, ys[ys.len() - 1] + 1);
        let flat: Vec<u32> = (y0..y1).flat_map(|y| px[y * n + x0..y * n + x1].iter().copied()).collect();
        let run = |i: usize| flat[i..].iter().take_while(|p| **p == flat[i]).count();
        let (mut data, mut i) = (Vec::new(), 0);
        while i < flat.len() {
            let r = run(i);
            if r >= 3 { data.extend([(r as u32) << 1, flat[i]]); i += r; continue; }
            let from = i;
            while i < flat.len() && run(i) < 3 { i += 1; }
            data.push(((i - from) as u32) << 1 | 1);
            data.extend(&flat[from..i]);
        }
        Frame { x: x0 as u32, y: y0 as u32, w: (x1 - x0) as u32, data: data.into() }
    }

    /// Draws into a cleared `out` buffer of width `n`.
    pub fn draw(&self, out: &mut [u32], n: usize) { self.draw_at(out, n, 0, 0); }

    /// Draws into `out` (row width `stride`) at offset `(ox, oy)` using fast row-span fills.
    pub fn draw_at(&self, out: &mut [u32], stride: usize, ox: usize, oy: usize) {
        let w = self.w as usize;
        if w == 0 || stride == 0 || self.data.is_empty() { return; }
        let (mut at, mut i) = (0usize, 0usize);
        let base_x = ox + self.x as usize;
        let base_y = oy + self.y as usize;
        while i < self.data.len() {
            let hdr = self.data[i];
            let (len, raw) = ((hdr >> 1) as usize, hdr & 1 == 1);
            if raw {
                if i + 1 + len > self.data.len() { break; }
                let src = &self.data[i + 1..i + 1 + len];
                let mut rem = len;
                let mut src_off = 0;
                while rem > 0 {
                    let row = base_y + at / w;
                    let col = at % w;
                    let take = rem.min(w - col);
                    let dst = row * stride + base_x + col;
                    if dst + take <= out.len() {
                        out[dst..dst + take].copy_from_slice(&src[src_off..src_off + take]);
                    }
                    at += take;
                    src_off += take;
                    rem -= take;
                }
                i += len + 1;
            } else {
                if i + 1 >= self.data.len() { break; }
                let val = self.data[i + 1];
                if val != 0 {
                    let mut rem = len;
                    while rem > 0 {
                        let row = base_y + at / w;
                        let col = at % w;
                        let take = rem.min(w - col);
                        let dst = row * stride + base_x + col;
                        if dst + take <= out.len() {
                            out[dst..dst + take].fill(val);
                        }
                        at += take;
                        rem -= take;
                    }
                } else {
                    at += len;
                }
                i += 2;
            }
        }
    }
}

/// Built-in 3D models render in real time on the GPU, so no sprite sheets need to be unpacked to disk.
pub fn install_builtin(_models: &Path) -> Result<(), String> { Ok(()) }

pub fn list(models: &Path) -> Vec<Pack> {
    let mut v: Vec<Pack> = BUILTINS.into_iter().filter_map(builtin_pack).collect();
    let mut custom: Vec<Pack> = fs::read_dir(models).into_iter().flatten().flatten()
        .filter_map(|e| Pack::open(&e.path()).ok().filter(|p| !is_builtin(&p.id) && e.file_name() == p.id.as_str())).collect();
    custom.sort_by_key(|p| p.name.to_lowercase());
    v.extend(custom);
    v
}

/// Imports a user-selected file. Moves it into the models directory only after full validation succeeds.
pub fn import(name: &str, bytes: &[u8], models: &Path) -> Result<String, String> {
    let io = |e: std::io::Error| format!("Could not write file: {e}");
    let stem = Path::new(name).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = models.join(".import");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).map_err(io)?;
    let done = (|| {
        let mut p = if bytes.starts_with(b"PK") { unzip(bytes, &tmp)? } else { from_image(&stem, bytes, &tmp)? };
        let base_id = [&p.id, &p.name, &stem].iter().map(|s| slug(s)).find(|s| !s.is_empty());
        let fell_back = base_id.is_none();
        p.id = base_id.unwrap_or_else(|| "model".into());
        if is_builtin(&p.id) || is_win_reserved(&p.id) { p.id = format!("{}-2", p.id); }
        // Avoid silently overwriting unrelated non-Latin custom models that all fall back to "model"
        if fell_back {
            let mut n = 2u32;
            while models.join(&p.id).exists() {
                if Pack::open(&models.join(&p.id)).is_ok_and(|ex| ex.name == p.name) { break; }
                p.id = format!("model-{n}");
                n += 1;
            }
        }
        let pack_json = serde_json::to_vec_pretty(&p).map_err(|e| format!("Could not encode pack.json: {e}"))?;
        fs::write(tmp.join("pack.json"), pack_json).map_err(io)?;
        if p.gpu_skin_id().is_none() {
            for c in p.clips.keys() { p.frames(&tmp, c, 16)?; } // dry-run decode all clips
        }
        let to = models.join(&p.id);
        let bak = models.join(format!(".{}.old", p.id));
        let _ = fs::remove_dir_all(&bak);
        let had_old = to.exists();
        if had_old { fs::rename(&to, &bak).map_err(io)?; }
        if let Err(e) = fs::rename(&tmp, &to) {
            if had_old && !to.exists() { let _ = fs::rename(&bak, &to); }
            return Err(io(e));
        }
        if had_old { let _ = fs::remove_dir_all(&bak); }
        Ok(p.id)
    })();
    let _ = fs::remove_dir_all(&tmp);
    done
}

fn unzip(bytes: &[u8], to: &Path) -> Result<Pack, String> {
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "Corrupted zip file")?;
    let json = z.file_names()
        .find(|n| !n.starts_with("__MACOSX/") && !n.contains("/__MACOSX/") && (*n == "pack.json" || n.ends_with("/pack.json")))
        .ok_or("Missing pack.json inside zip")?.to_string();
    let root = json.trim_end_matches("pack.json").to_string();
    let mut read = |n: &str| -> Result<Vec<u8>, String> {
        let f = z.by_name(&format!("{root}{n}")).map_err(|_| format!("Pack is missing file {n}"))?;
        let mut v = Vec::new();
        f.take(MAX_FILE + 1).read_to_end(&mut v).map_err(|_| format!("File {n} is corrupted"))?;
        if v.len() as u64 > MAX_FILE { return Err(format!("File {n} is too large")); }
        Ok(v)
    };
    let p: Pack = serde_json::from_slice(&read("pack.json")?).map_err(|e| format!("Invalid pack.json format: {e}"))?;
    p.check()?;
    for f in p.files() {
        let data = read(f)?;
        if p.sounds.values().any(|sf| sf == f) && !crate::sound::is_valid_wav(&data) {
            return Err(format!("Sound file {f} is not a valid WAV audio file"));
        }
        fs::write(to.join(f), data).map_err(|e| e.to_string())?;
    }
    if let Ok(i) = read("icon.png") {
        fs::write(to.join("icon.png"), i).map_err(|e| e.to_string())?;
    } else if let Some(idle) = p.clips.get("idle") {
        // Automatically crop the first frame of the idle clip as icon.png if the zip has no icon
        if let Ok(img) = fs::read(to.join(&idle.sheet)).ok().and_then(|b| decode(&b).ok()).ok_or(()) {
            let f = p.frame.min(img.width()).min(img.height()).max(1);
            let _ = image::imageops::crop_imm(&img, 0, 0, f, f).to_image().save(to.join("icon.png"));
        }
    }
    Ok(p)
}

/// Converts a single static or animated image into an idle-only model anchored at its bottom edge.
fn from_image(stem: &str, bytes: &[u8], to: &Path) -> Result<Pack, String> {
    let broken = |e: image::ImageError| format!("Corrupted or unsupported image: {e}");
    let (iw, ih) = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format().map_err(|e| e.to_string())?
        .into_dimensions().map_err(broken)?;
    if iw == 0 || ih == 0 || iw > 4096 || ih > 4096 {
        return Err(format!("Image dimensions {iw}x{ih} exceed 4096x4096 limit"));
    }
    let (mut imgs, mut ms, mut total_px) = (vec![], 0u64, 0u64);
    let mut collect = |frames: image::Frames| -> Result<(), String> {
        for f in frames.take(128) {
            let f = f.map_err(broken)?;
            let (a, b) = f.delay().numer_denom_ms();
            ms += (a / b.max(1)).max(20) as u64;
            let buf = f.into_buffer();
            let (fw, fh) = buf.dimensions();
            total_px = total_px.saturating_add((fw as u64).saturating_mul(fh as u64));
            if total_px > 64_000_000 { return Err("Animated image exceeds maximum pixel budget".into()); }
            imgs.push(buf);
        }
        Ok(())
    };
    match image::guess_format(bytes).map_err(|_| "Only .zip, .png, .webp, or .gif files are supported")? {
        ImageFormat::Gif => collect(GifDecoder::new(Cursor::new(bytes)).map_err(broken)?.into_frames())?,
        ImageFormat::WebP => { let d = WebPDecoder::new(Cursor::new(bytes)).map_err(broken)?; if d.has_animation() { collect(d.into_frames())? } }
        _ => {}
    }
    if imgs.is_empty() { imgs.push(decode(bytes)?); ms = 1000; }
    let (w, h) = imgs[0].dimensions();
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for i in &imgs { for (x, y, p) in i.enumerate_pixels() { if p[3] > 8 { x0 = x0.min(x); y0 = y0.min(y); x1 = x1.max(x + 1); y1 = y1.max(y + 1); } } }
    if x1 <= x0 || y1 <= y0 { return Err("Image is completely transparent with nothing to display".into()); }
    const F: u32 = 320;
    let k = (240. / (y1 - y0) as f32).min(300. / (x1 - x0) as f32);
    let (tw, th) = ((((x1 - x0) as f32 * k) as u32).clamp(1, F), (((y1 - y0) as f32 * k) as u32).clamp(1, 262));
    let mut sheet = RgbaImage::new(F * imgs.len() as u32, F);
    for (i, im) in imgs.iter().enumerate() {
        let part = image::imageops::crop_imm(im, x0, y0, x1 - x0, y1 - y0).to_image();
        let small = image::imageops::resize(&part, tw, th, image::imageops::FilterType::Triangle);
        image::imageops::replace(&mut sheet, &small, (i as u32 * F + (F - tw) / 2) as i64, 262i64 - th as i64);
    }
    sheet.save(to.join("idle.png")).map_err(broken)?;
    image::imageops::crop_imm(&sheet, 0, 0, F, F).to_image().save(to.join("icon.png")).map_err(broken)?;
    let clip = Clip { sheet: "idle.png".into(), frames: imgs.len() as u32, ms: ms.clamp(50, 20_000), looped: true };
    Ok(Pack { format: 1, id: String::new(), name: if stem.is_empty() { "New Model".into() } else { stem.into() }, author: String::new(), frame: F, anchor: [160, 262], reach: [0., 0.], directions: 1, gpu_skin: None, clips: [("idle".into(), clip)].into(), sounds: BTreeMap::new() })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::{io::Write, path::PathBuf};

    pub fn tmp(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("gau-test-{}-{n}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d }
    fn png(w: u32, h: u32) -> Vec<u8> { let mut b = Cursor::new(vec![]); RgbaImage::from_pixel(w, h, image::Rgba([200, 30, 40, 255])).write_to(&mut b, ImageFormat::Png).unwrap(); b.into_inner() }
    fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
        for (n, b) in files { z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(b).unwrap(); }
        z.finish().unwrap().into_inner()
    }
    fn json(sheet: &str, frames: u32) -> Vec<u8> { format!(r#"{{"format":1,"id":"Orange Cat","name":"Orange Cat","frame":32,"anchor":[16,30],"clips":{{"idle":{{"sheet":"{sheet}","frames":{frames},"ms":500,"loop":true}}}}}}"#).into_bytes() }

    #[test] fn builtin_has_all_26_moves_in_8_directions_and_heals() {
        let p = builtin_pack("gau").unwrap();
        assert_eq!(p.name, "Gau");
        assert!(p.reach[0] > 0. && p.reach[1] > 0.);
        assert_eq!(builtin_pack("cam").unwrap().name, "Orange Cat");
        assert_eq!(builtin_pack("tom").unwrap().name, "Chinese Tom");
        assert_eq!(builtin_pack("draco").unwrap().name, "Draco Ferret");
        assert_eq!(builtin_pack("capybara").unwrap().name, "Capybara");
        assert_eq!(builtin_pack("corgi").unwrap().name, "Corgi");
        assert_eq!(builtin_pack("bunny").unwrap().name, "Lop Bunny");
        assert_eq!(builtin_pack("redpanda").unwrap().name, "Red Panda");
        assert_eq!(builtin_pack("axolotl").unwrap().name, "Axolotl");
        assert_eq!(builtin_pack("gojo").unwrap().name, "Gojo Cat");
        for m in BUILTINS {
            assert!(builtin_icon(m).is_some(), "missing icon for {m}");
            assert!(builtin_pack(m).and_then(|pk| pk.gpu_skin_id()).is_some(), "missing gpu_skin for {m}");
            assert!(builtin_sound(m, "meow").is_some() && builtin_sound(m, "rage").is_some() && builtin_sound(m, "purr").is_some());
        }
        for c in crate::rig::ALL_CLIPS { assert_eq!(p.nearest(c), c); }
        assert_eq!((p.clips.len(), p.directions), (crate::rig::ALL_CLIPS.len(), 8));
    }
    #[test] fn compressed_frame_draws_back_identically() {
        let (n, mut px) = (40, vec![0u32; 1600]);
        for y in 5..30 { for x in 8..33 { px[y * n + x] = if x % 7 == 0 { (x * y) as u32 } else { 0xff0c0c0e }; } }
        let mut out = vec![0; 1600]; Frame::pack(&px, n).draw(&mut out, n); assert_eq!(out, px);
        let mut out = vec![0; 1600]; Frame::pack(&vec![0; 1600], n).draw(&mut out, n); assert_eq!(out, vec![0; 1600]);
    }
    #[test] fn scaling_keeps_colour_and_edges() {
        let img = RgbaImage::from_pixel(320, 320, image::Rgba([10, 20, 30, 255]));
        for px in [80, 144, 201, 320] { let mut o = vec![0; (px * px) as usize]; Frame::cut(&img, 0, 0, 320, px).draw(&mut o, px as usize); assert!(o.iter().all(|p| *p == 0xff0a141e), "{px}"); }
    }
    #[test] fn imports_zip_flat_or_in_a_folder_and_updates_same_id() {
        let d = tmp("zip"); let s = png(64, 32);
        assert_eq!(import("a.zip", &zip_of(&[("pack.json", &json("i.png", 2)), ("i.png", &s)]), &d).unwrap(), "orange-cat");
        import("a.zip", &zip_of(&[("x/pack.json", &json("i.png", 2)), ("x/i.png", &s)]), &d).unwrap();
        let l = list(&d); assert_eq!(l.len(), BUILTINS.len() + 1); assert_eq!((l[BUILTINS.len()].name.as_str(), l[BUILTINS.len()].nearest("sleep")), ("Orange Cat", "idle"));
    }
    #[test] fn imports_single_image_and_gif() {
        let d = tmp("img");
        assert_eq!(import("Golden Cat.png", &png(50, 90), &d).unwrap(), "golden-cat");
        let mut g = vec![]; { let mut e = image::codecs::gif::GifEncoder::new(&mut g); for c in [0u8, 120, 250] { e.encode_frame(image::Frame::from_parts(RgbaImage::from_pixel(30, 20, image::Rgba([c, 9, 9, 255])), 0, 0, image::Delay::from_numer_denom_ms(100, 1))).unwrap(); } }
        let id = import("spin.gif", &g, &d).unwrap(); let p = Pack::open(&d.join(id)).unwrap();
        assert_eq!((p.clips["idle"].frames, p.clips["idle"].ms), (3, 300));
        assert_eq!(import("Gau.png", &png(9, 9), &d).unwrap(), "gau-2", "must not overwrite built-in Gau");
    }
    #[test] fn rejects_bad_packs_and_leaves_nothing_behind() {
        let d = tmp("bad"); let s = png(64, 32); let z = zip_of(&[("pack.json", &json("i.png", 2)), ("i.png", &s)]);
        let cases: Vec<(&str, Vec<u8>)> = vec![
            ("empty", vec![]), ("junk", b"hello world".to_vec()), ("truncated zip", z[..z.len() / 2].to_vec()), ("missing json", zip_of(&[("i.png", &s)])),
            ("broken json", zip_of(&[("pack.json", b"{")])), ("missing image", zip_of(&[("pack.json", &json("i.png", 2))])),
            ("wrong size", zip_of(&[("pack.json", &json("i.png", 3)), ("i.png", &s)])), ("broken image", zip_of(&[("pack.json", &json("i.png", 2)), ("i.png", b"PNG?")])),
            ("zero frames", zip_of(&[("pack.json", &json("i.png", 0)), ("i.png", &s)])),
            ("path traversal", zip_of(&[("pack.json", &json("../../x.png", 2)), ("../../x.png", &s)])), ("drive letter", zip_of(&[("pack.json", &json("C:x.png", 2)), ("C:x.png", &s)])),
            ("transparent", { let mut b = Cursor::new(vec![]); RgbaImage::new(8, 8).write_to(&mut b, ImageFormat::Png).unwrap(); b.into_inner() }),
        ];
        for (n, b) in cases { assert!(import("x.zip", &b, &d).is_err(), "{n}"); assert_eq!(fs::read_dir(&d).unwrap().count(), 0, "{n}"); }
    }
}
