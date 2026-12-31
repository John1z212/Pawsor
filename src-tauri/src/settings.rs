//! Settings are saved atomically on every change so sudden power loss never corrupts them.
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Settings {
    pub enabled: bool,
    pub model: String,
    pub size: u32,
    pub sound: bool,
    pub volume: u32,
    pub dot: bool,
    pub pointer: String,
    pub pointer_size: u32,
    pub chase: bool,
    pub chase_speed: u32,
    pub eye_left: String,
    pub eye_right: String,
    pub rim_color: String,
    pub pet_name: String,
    pub keep_shapes: bool,
    pub pause_fullscreen: bool,
    pub autostart: bool,
    pub lang: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            enabled: false, model: "gau".into(), size: 144, sound: true, volume: 40, dot: true,
            pointer: "cat".into(), pointer_size: 80, chase: false, chase_speed: 2,
            eye_left: "default".into(), eye_right: "default".into(), rim_color: "white".into(), pet_name: String::new(),
            keep_shapes: true, pause_fullscreen: false, autostart: true, lang: "en".into(),
        }
    }
}

impl Settings {
    pub fn clean(mut self) -> Self {
        self.size = self.size.clamp(80, 288);
        self.volume = self.volume.min(100);
        self.pointer_size = self.pointer_size.clamp(50, 150);
        if !matches!(self.pointer.as_str(), "off" | "cat" | "laser" | "star" | "paw" | "cross" | "ring" | "dot" | "custom") {
            self.pointer = if self.dot { "cat".into() } else { "off".into() };
        }
        self.dot = self.pointer != "off";
        self.chase_speed = self.chase_speed.clamp(1, 3);
        let ok_eye = |s: &str| matches!(s, "default" | "green" | "amber" | "blue" | "violet" | "pink" | "ruby");
        if !ok_eye(&self.eye_left) { self.eye_left = "default".into(); }
        if !ok_eye(&self.eye_right) { self.eye_right = "default".into(); }
        if !matches!(self.rim_color.as_str(), "white" | "cream" | "pink" | "mint" | "dark" | "off") {
            self.rim_color = "white".into();
        }
        self.pet_name = self.pet_name.trim().chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '!')).take(14).collect();
        self.lang = "en".into();
        self
    }
}

pub fn eye_rgb(name: &str) -> [f32; 3] {
    match name {
        "green" => [0.65, 0.92, 0.48],
        "amber" => [0.98, 0.80, 0.28],
        "blue" => [0.38, 0.78, 0.98],
        "violet" => [0.76, 0.52, 0.98],
        "pink" => [0.98, 0.56, 0.74],
        "ruby" => [0.95, 0.30, 0.34],
        _ => [-1.0, -1.0, -1.0],
    }
}

pub fn rim_rgb(name: &str) -> ([f32; 3], bool) {
    match name {
        "cream" => ([0.99, 0.95, 0.85], true),
        "pink" => ([1.0, 0.84, 0.88], true),
        "mint" => ([0.82, 0.97, 0.86], true),
        "dark" => ([0.14, 0.15, 0.18], true),
        "off" => ([1.0, 1.0, 1.0], false),
        _ => ([1.0, 1.0, 1.0], true),
    }
}

/// Must be a JSON object: serde otherwise accepts `[]` and treats it as all defaults.
/// Legacy configs with `{"dot": false}` and no `"pointer"` field migrate cleanly to `pointer = "off"`.
fn parse(b: &[u8]) -> Option<Settings> {
    let m = serde_json::from_slice::<serde_json::Map<String, serde_json::Value>>(b).ok()?;
    let has_pointer = m.contains_key("pointer");
    let mut s: Settings = serde_json::from_value(m.into()).ok()?;
    if !has_pointer {
        s.pointer.clear();
    }
    Some(s)
}

pub fn load(dir: &Path) -> Settings {
    ["settings.json", "settings.bak"].iter()
        .find_map(|f| parse(&fs::read(dir.join(f)).ok()?))
        .unwrap_or_default().clean()
}

pub fn save(dir: &Path, s: &Settings) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let pid = std::process::id();
    let file = dir.join("settings.json");
    let tmp = dir.join(format!("settings.{pid}.tmp"));
    let mut f = fs::File::create(&tmp)?;
    io::Write::write_all(&mut f, &serde_json::to_vec_pretty(s)?)?;
    f.sync_all()?; // keep the previous file intact if power is lost mid-write
    drop(f);
    if let Ok(prev) = fs::read(&file) {
        if parse(&prev).is_some() {
            let bak_tmp = dir.join(format!("settings.{pid}.bak.tmp"));
            if fs::write(&bak_tmp, &prev).is_ok() {
                let _ = fs::rename(&bak_tmp, dir.join("settings.bak"));
                let _ = fs::remove_file(&bak_tmp);
            }
        }
    }
    // Retry briefly if Windows Defender or the daemon has settings.json open for reading
    let mut last_err = None;
    for attempt in 0..4 {
        match fs::rename(&tmp, &file) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last_err = Some(e);
                if attempt < 3 { std::thread::sleep(std::time::Duration::from_millis(15)); }
            }
        }
    }
    let _ = fs::remove_file(&tmp);
    Err(last_err.unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::tests::tmp;

    #[test] fn round_trip_and_first_run() {
        let d = tmp("set1");
        assert_eq!(load(&d), Settings::default());
        let s = Settings { enabled: true, size: 200, model: "orange-cat".into(), ..Default::default() };
        save(&d, &s).unwrap(); assert_eq!(load(&d), s);
    }
    #[test] fn broken_file_falls_back_to_backup_then_default() {
        let d = tmp("set2"); let on = Settings { enabled: true, ..Default::default() };
        save(&d, &on).unwrap(); save(&d, &on).unwrap();
        for junk in ["", "{", "[]", "{\"size\":\"big\"}"] { fs::write(d.join("settings.json"), junk).unwrap(); assert_eq!(load(&d), on, "{junk}"); }
        save(&d, &on).unwrap(); // corrupted file must not overwrite the backup
        fs::write(d.join("settings.json"), "").unwrap(); assert_eq!(load(&d), on);
        fs::write(d.join("settings.bak"), "").unwrap(); assert_eq!(load(&d), Settings::default());
    }
    #[test] fn old_or_silly_values_are_tolerated() {
        let d = tmp("set3");
        fs::write(d.join("settings.json"), r#"{"enabled":true,"size":99999,"volume":500,"unknown":1}"#).unwrap();
        let s = load(&d); assert!(s.enabled && s.dot); assert_eq!((s.size, s.volume), (288, 100));
        let c = Settings { pointer: "custom".into(), ..Default::default() }.clean();
        assert_eq!(c.pointer, "custom");
        assert!(c.dot);
        let bad = Settings { pointer: "unknown-style".into(), dot: true, ..Default::default() }.clean();
        assert_eq!(bad.pointer, "cat");
        // Legacy {"dot": false} without "pointer" must migrate cleanly to pointer = "off"
        fs::write(d.join("settings.json"), r#"{"dot":false}"#).unwrap();
        let leg = load(&d);
        assert_eq!(leg.pointer, "off");
        assert!(!leg.dot);
    }
}
