use super::controls::{percent, query};
use std::{fs, process::Command};

enum Display {
    Backlight(String, u64, u64),
    Monitor(String, u8),
}
fn monitor(output: &str) -> Option<Display> {
    let mut current = None;
    let mut first = None;
    for line in output.lines() {
        if !line.starts_with(char::is_whitespace) {
            let mut words = line.split_whitespace();
            let name = words.next();
            current = if words.next() == Some("connected") {
                name.map(|n| (n, words.next() == Some("primary")))
            } else {
                None
            };
        } else if let (Some((name, primary)), Some(value)) =
            (current, line.trim().strip_prefix("Brightness: "))
        {
            if let Ok(v) = value.parse::<f64>() {
                let d = Display::Monitor(name.into(), (v * 100.).round().clamp(0., 100.) as u8);
                if primary {
                    return Some(d);
                }
                first.get_or_insert(d);
            }
        }
    }
    first
}
fn detect() -> Option<Display> {
    let mut devices = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/class/backlight") {
        for e in entries.flatten() {
            let read = |file: &str| {
                fs::read_to_string(e.path().join(file))
                    .ok()?
                    .trim()
                    .parse::<u64>()
                    .ok()
            };
            if let (Some(n), Some(max)) = (read("brightness"), read("max_brightness")) {
                if max > 0 {
                    devices.push((max, e.file_name().to_string_lossy().into_owned(), n))
                }
            }
        }
    }
    if let Some((max, name, n)) = devices.into_iter().max() {
        return Some(Display::Backlight(name, n, max));
    }
    monitor(&query(&["xrandr", "--verbose"]))
}
pub fn get() -> Option<u8> {
    match detect()? {
        Display::Backlight(_, n, max) => percent(n, max),
        Display::Monitor(_, v) => Some(v),
    }
}
fn apply(display: Display, v: u8, run: impl Fn(&[&str]) -> bool) -> bool {
    let v = v.clamp(10, 100);
    match display {
        Display::Monitor(name, _) => run(&[
            "xrandr",
            "--output",
            &name,
            "--brightness",
            &format!("{:.2}", v as f64 / 100.),
        ]),
        Display::Backlight(name, _, max) => {
            let raw = ((max * v as u64 + 50) / 100).max(1).to_string();
            run(&["brightnessctl", "-d", &name, "set", &raw])
                || run(&[
                    "busctl",
                    "--system",
                    "call",
                    "org.freedesktop.login1",
                    "/org/freedesktop/login1/session/auto",
                    "org.freedesktop.login1.Session",
                    "SetBrightness",
                    "ssu",
                    "backlight",
                    &name,
                    &raw,
                ])
        }
    }
}
pub fn set(v: u8) -> bool {
    detect().is_some_and(|d| {
        apply(d, v, |args| {
            Command::new("timeout")
                .arg("3")
                .args(args)
                .output()
                .is_ok_and(|o| o.status.success())
        })
    })
}
#[test]
fn primary_monitor() {
    let d =
        monitor("HDMI-1 connected\n Brightness: 1.0\nDP-1 connected primary\n Brightness: 0.63")
            .unwrap();
    assert!(matches!(&d, Display::Monitor(_, 63)));
    assert!(apply(d, 50, |args| args
        == ["xrandr", "--output", "DP-1", "--brightness", "0.50"]));
    assert!(monitor("DP-1 disconnected").is_none());
}
#[test]
fn fallback() {
    let d = Display::Backlight("intel_backlight".into(), 100, 255);
    assert!(apply(d, 50, |args| args[0] == "busctl"
        && args.ends_with(&["backlight", "intel_backlight", "128"])));
}

// Serialize reads and writes so an earlier request cannot finish after a later write.
pub fn worker(tx: super::Sender<super::Event>) -> super::Sender<(u64, Option<u8>)> {
    let (send, rx) = super::channel::<(u64, Option<u8>)>();
    std::thread::spawn(move || {
        for (id, target) in rx {
            let ok = target.is_none_or(set);
            let result = if ok { target.or_else(get) } else { get() };
            if tx.send(super::Event::Light(id, result, ok)).is_err() {
                break;
            }
        }
    });
    send
}

#[derive(Default)]
pub struct Slider {
    id: u64,
    pending: bool,
    pub target: Option<u8>,
    pub shown: Option<f64>,
}
impl Slider {
    pub fn request(&mut self, target: Option<u8>) -> u64 {
        self.id += 1;
        self.pending = true;
        if let Some(v) = target {
            self.target = Some(v)
        }
        self.id
    }
    pub fn polling_allowed(&self) -> bool {
        !self.pending
    }
    pub fn receive(&mut self, id: u64, value: Option<u8>) -> bool {
        if self.id != id {
            return false;
        }
        self.pending = false;
        self.target = value;
        true
    }
    pub fn animate(&mut self, dt: f64) -> bool {
        let next = self.target.map(|v| {
            let end = f64::from(v);
            let old = self.shown.unwrap_or(end);
            let diff = end - old;
            if diff.abs() < 0.1 {
                end
            } else {
                old + diff * (1. - (-32. * dt).exp())
            }
        });
        let changed = next != self.shown;
        self.shown = next;
        changed
    }
}
#[test]
fn release_keeps_latest_level() {
    let mut slider = Slider::default();
    let old = slider.request(None);
    slider.target = Some(50);
    slider.animate(0.016);
    slider.shown = Some(100.);
    let first = slider.request(Some(100));
    assert!(!slider.receive(old, Some(50)));
    assert!(!slider.polling_allowed());
    slider.animate(0.016);
    assert_eq!(slider.shown, Some(100.));
    let last = slider.request(Some(75));
    assert!(!slider.receive(first, Some(100)));
    assert_eq!(slider.target, Some(75));
    assert!(slider.receive(last, Some(75)));
    assert!(slider.polling_allowed());
}
#[test]
fn smooth_correction_after_failed_write() {
    let mut s = Slider::default();
    s.shown = Some(100.);
    let id = s.request(Some(100));
    s.receive(id, Some(50));
    for _ in 0..30 {
        let previous = s.shown.unwrap();
        s.animate(0.016);
        assert!((50. ..=previous).contains(&s.shown.unwrap()));
    }
    assert_eq!(s.shown, Some(50.));
}
