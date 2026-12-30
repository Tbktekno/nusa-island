use crate::pages::{Pages, KEYS};
use serde_json::{json, Value};
use std::{
    env, fs,
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};
pub const DELAYS: [i64; 4] = [500, 1000, 2000, 0];
pub const TOASTS: [i64; 3] = [2, 4, 6];
const ALIGN: [&str; 3] = ["left", "center", "right"];
const SCALES: [&str; 3] = ["compact", "normal", "large"];
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Config {
    pub glass: bool,
    pub opacity: u8,
    pub hide: usize,
    pub toast: usize,
    pub align: usize,
    pub offset: i32,
    pub size: usize,
    pub pages: Pages,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            glass: false,
            opacity: 60,
            hide: 1,
            toast: 1,
            align: 1,
            offset: 0,
            size: 1,
            pages: Pages([true; 6]),
        }
    }
}
fn dir() -> io::Result<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .map(|p| p.join("nusa-island"))
        .ok_or_else(|| io::Error::other("No config directory"))
}
fn preset(v: &Value, choices: &[i64]) -> usize {
    let n = v.as_i64().unwrap_or(choices[1]).max(0);
    choices
        .iter()
        .enumerate()
        .min_by_key(|(_, x)| x.abs_diff(n))
        .unwrap()
        .0
}
impl Config {
    pub fn delay(self) -> f64 {
        DELAYS[self.hide] as f64 / 1000.
    }
    pub fn seconds(self) -> f64 {
        TOASTS[self.toast] as f64
    }
    pub fn load() -> Self {
        dir().map(|d| Self::read(&d)).unwrap_or_default()
    }
    fn read(d: &Path) -> Self {
        let mut c = Self::default();
        let legacy = |key: &str| fs::read_to_string(d.join(key)).unwrap_or_default();
        let v: Value = serde_json::from_str(&legacy("config.json")).unwrap_or_default();
        c.glass = v["theme"]
            .as_str()
            .map_or_else(|| legacy("theme").trim() == "glass", |t| t == "glass");
        c.opacity = v["opacity"]
            .as_i64()
            .or_else(|| legacy("opacity").trim().parse().ok())
            .unwrap_or(60)
            .clamp(10, 100) as u8;
        c.offset = v["offset_y"].as_i64().unwrap_or(0).clamp(0, 120) as i32;
        c.align = ALIGN.iter().position(|&x| v["alignment"] == x).unwrap_or(1);
        c.size = SCALES.iter().position(|&x| v["scale"] == x).unwrap_or(1);
        c.hide = preset(&v["auto_hide_ms"], &DELAYS);
        c.toast = preset(&v["toast_seconds"], &TOASTS);
        let pages = Pages(KEYS.map(|k| v["pages"][k].as_bool().unwrap_or(true)));
        if pages.len() > 0 {
            c.pages = pages
        }
        c
    }
    pub fn save(self) -> io::Result<()> {
        self.write(&dir()?)
    }
    fn write(self, d: &Path) -> io::Result<()> {
        fs::create_dir_all(d)?;
        let mut pages = json!({});
        for (i, key) in KEYS.iter().enumerate() {
            pages[*key] = json!(self.pages.0[i])
        }
        let v = json!({"theme":if self.glass{"glass"}else{"default"},"opacity":self.opacity,"auto_hide_ms":DELAYS[self.hide],"toast_seconds":TOASTS[self.toast],"alignment":ALIGN[self.align],"offset_y":self.offset,"scale":SCALES[self.size],"pages":pages});
        let tmp = d.join(format!(
            ".config-{}-{}.tmp",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp)?;
        let result = (|| {
            writeln!(f, "{v:#}")?;
            f.sync_all()?;
            fs::rename(&tmp, d.join("config.json"))?;
            fs::File::open(d)?.sync_all()
        })();
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result
    }
}
#[test]
fn migration() {
    let d = env::temp_dir().join(format!("nusa-config-test-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    fs::write(d.join("theme"), "glass\n").unwrap();
    fs::write(d.join("opacity"), "6").unwrap();
    let mut c = Config::read(&d);
    assert!(c.glass);
    assert_eq!(c.opacity, 10);
    c.pages.toggle(0);
    c.hide = 3;
    c.size = 2;
    c.write(&d).unwrap();
    assert_eq!(Config::read(&d), c);
    fs::write(d.join("config.json"),r#"{"offset_y":999,"opacity":200,"toast_seconds":-1,"pages":{"music":false,"notifications":false,"connections":false,"system":false,"quick_controls":false,"weather":false}}"#).unwrap();
    let v = Config::read(&d);
    assert_eq!(
        (v.offset, v.opacity, v.seconds(), v.pages.len()),
        (120, 100, 2., 6)
    );
    fs::write(d.join("config.json"), "{").unwrap();
    assert!(Config::read(&d).glass);
    Config::default().write(&d).unwrap();
    assert_eq!(Config::read(&d), Config::default());
    fs::remove_dir_all(d).unwrap();
}
