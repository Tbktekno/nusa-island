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
