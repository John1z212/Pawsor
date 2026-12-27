//! Cài đặt lưu ngay khi đổi, nên tắt máy đột ngột cũng không mất.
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
    pub keep_shapes: bool,
    pub pause_fullscreen: bool,
    pub autostart: bool,
    pub lang: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { enabled: false, model: "gau".into(), size: 144, sound: true, volume: 40, dot: true, pointer: "cat".into(), pointer_size: 80, keep_shapes: true, pause_fullscreen: false, autostart: true, lang: "en".into() }
    }
}

impl Settings {
    pub fn clean(mut self) -> Self {
        self.size = self.size.clamp(80, 288);
        self.volume = self.volume.min(100);
        self.pointer_size = self.pointer_size.clamp(50, 150);
        if !matches!(self.pointer.as_str(), "off" | "cat" | "star" | "paw" | "cross" | "ring" | "dot" | "custom") {
            self.pointer = if self.dot { "cat".into() } else { "off".into() };
        }
        self.dot = self.pointer != "off";
        self.lang = if self.lang == "vi" { "vi".into() } else { "en".into() };
        self
    }
}

/// Phải là một object: serde vốn nhận cả `[]` và coi như toàn giá trị mặc định.
fn parse(b: &[u8]) -> Option<Settings> { serde_json::from_slice::<serde_json::Map<_, _>>(b).ok().and_then(|m| serde_json::from_value(m.into()).ok()) }

pub fn load(dir: &Path) -> Settings {
    ["settings.json", "settings.bak"].iter()
        .find_map(|f| parse(&fs::read(dir.join(f)).ok()?))
        .unwrap_or_default().clean()
}

pub fn save(dir: &Path, s: &Settings) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let (file, tmp) = (dir.join("settings.json"), dir.join("settings.tmp"));
    let mut f = fs::File::create(&tmp)?;
    io::Write::write_all(&mut f, &serde_json::to_vec_pretty(s)?)?;
    f.sync_all()?; // mất điện giữa chừng vẫn còn file cũ nguyên vẹn
    drop(f);
    if fs::read(&file).is_ok_and(|b| parse(&b).is_some()) { fs::copy(&file, dir.join("settings.bak"))?; }
    fs::rename(tmp, file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::tests::tmp;

    #[test] fn round_trip_and_first_run() {
        let d = tmp("set1");
        assert_eq!(load(&d), Settings::default());
        let s = Settings { enabled: true, size: 200, model: "meo-cam".into(), ..Default::default() };
        save(&d, &s).unwrap(); assert_eq!(load(&d), s);
    }
    #[test] fn broken_file_falls_back_to_backup_then_default() {
        let d = tmp("set2"); let on = Settings { enabled: true, ..Default::default() };
        save(&d, &on).unwrap(); save(&d, &on).unwrap();
        for junk in ["", "{", "[]", "{\"size\":\"to\"}"] { fs::write(d.join("settings.json"), junk).unwrap(); assert_eq!(load(&d), on, "{junk}"); }
        save(&d, &on).unwrap(); // file hỏng không được đè lên bản dự phòng
        fs::write(d.join("settings.json"), "").unwrap(); assert_eq!(load(&d), on);
        fs::write(d.join("settings.bak"), "").unwrap(); assert_eq!(load(&d), Settings::default());
    }
    #[test] fn old_or_silly_values_are_tolerated() {
        let d = tmp("set3");
        fs::write(d.join("settings.json"), r#"{"enabled":true,"size":99999,"volume":500,"la":1}"#).unwrap();
        let s = load(&d); assert!(s.enabled && s.dot); assert_eq!((s.size, s.volume), (288, 100));
        let c = Settings { pointer: "custom".into(), ..Default::default() }.clean();
        assert_eq!(c.pointer, "custom");
        assert!(c.dot);
        let bad = Settings { pointer: "unknown-style".into(), dot: true, ..Default::default() }.clean();
        assert_eq!(bad.pointer, "cat");
    }
}
