use super::*;
use std::{fs, process::Command, thread};
#[derive(Default)]
pub struct Stats {
    pub airplane: Option<bool>,
    pub wifi: Option<bool>,
    pub network: String,
    pub signal: Option<u8>,
    pub device: String,
    pub charge: Option<u8>,
    pub bt: Option<bool>,
    pub mic: Option<bool>,

    pub cpu: Option<u8>,
    pub cores: Vec<Option<u64>>,
    pub ram: Option<u8>,
    pub temp: Option<i32>,
}
fn read(path: impl AsRef<std::path::Path>) -> String {
    fs::read_to_string(path).unwrap_or_default()
}
pub(crate) fn query(args: &[&str]) -> String {
    Command::new("timeout")
        .arg("2")
        .args(args)
        .env("LC_ALL", "C.UTF-8")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}
pub(crate) fn percent(n: u64, d: u64) -> Option<u8> {
    if d == 0 {
        return None;
    }
    Some((n as f64 * 100. / d as f64).round().min(100.) as u8)
}
fn cpu_time() -> Option<(u64, u64)> {
    let data = read("/proc/stat");
    let v: Vec<u64> = data
        .lines()
        .next()?
        .split_whitespace()
        .skip(1)
        .take(8)
        .filter_map(|s| s.parse().ok())
        .collect();
    Some((v.iter().sum(), v.get(3)? + v.get(4)?))
}
fn memory(data: &str) -> Option<u8> {
    let field = |key: &str| -> Option<u64> {
        data.lines()
            .find(|l| l.starts_with(key))?
            .split_whitespace()
            .nth(1)?
            .parse()
            .ok()
    };
    let total = field("MemTotal:")?;
    percent(total.checked_sub(field("MemAvailable:")?)?, total)
}
fn temperature() -> Option<i32> {
    let mut values = vec![];
    for (dir, thermal) in [("/sys/class/hwmon", false), ("/sys/class/thermal", true)] {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = entry.path();
            let name = read(p.join(if thermal { "type" } else { "name" }));
            if !matches!(
                name.trim(),
                "coretemp"
                    | "k10temp"
                    | "zenpower"
                    | "cpu_thermal"
                    | "x86_pkg_temp"
                    | "cpu-thermal"
                    | "soc_thermal"
            ) {
                continue;
            }
            for f in fs::read_dir(&p).into_iter().flatten().flatten() {
                let key = f.file_name();
                let key = key.to_string_lossy();
                if key == "temp" || (key.starts_with("temp") && key.ends_with("_input")) {
                    if let Ok(n) = read(f.path()).trim().parse::<i32>() {
                        if (1000..=130000).contains(&n) {
                            values.push((n + 500) / 1000)
                        }
                    }
                }
            }
        }
    }
    values.into_iter().max()
}
fn state(s: &str) -> Option<bool> {
    match s {
        "enabled" | "yes" => Some(true),
        "disabled" | "no" => Some(false),
        _ => None,
    }
}
pub fn sample(previous: &mut Option<(u64, u64)>) -> [Option<u8>; 2] {
    let now = cpu_time();
    let cpu = previous.zip(now).and_then(|(old, new)| {
        let total = new.0.saturating_sub(old.0);
        percent(total.saturating_sub(new.1.saturating_sub(old.1)), total)
    });
    *previous = now;
    [cpu, memory(&read("/proc/meminfo"))]
}
fn signal(s: &str) -> Option<(&str, u8)> {
    s.lines().find_map(|line| {
        let (ssid, value) = line.strip_prefix("*:")?.rsplit_once(':')?;
        Some((ssid, value.parse::<u8>().ok().filter(|v| *v <= 100)?))
    })
}
fn bluetooth(data: &mut Stats) {
    let list = query(&["bluetoothctl", "devices", "Connected"]);
    let Some((addr, name)) = list
        .lines()
        .find_map(|l| l.strip_prefix("Device ")?.split_once(' '))
    else {
        return;
    };
    if addr.len() != 17 || !addr.chars().all(|c| c == ':' || c.is_ascii_hexdigit()) {
        return;
    }
    data.device = name.into();
    let info = query(&["bluetoothctl", "info", addr]);
    data.charge = info
        .lines()
        .find_map(|s| {
            s.trim()
                .strip_prefix("Battery Percentage: ")?
                .rsplit_once('(')?
                .1
                .trim_end_matches(')')
                .parse::<u8>()
                .ok()
        })
        .filter(|v| *v <= 100);
    if data.charge.is_none() {
        let address = addr.replace(':', "_");
        let paths = query(&["upower", "-e"]);
        if let Some(path) = paths.lines().find(|p| p.contains(&address)) {
            data.charge = query(&["upower", "-i", path])
                .lines()
                .find_map(|s| {
                    s.trim()
                        .strip_prefix("percentage:")?
                        .trim()
                        .trim_end_matches('%')
                        .parse::<u8>()
                        .ok()
                })
                .filter(|v| *v <= 100)
        }
    }
}
#[test]
fn wifi_signal() {
    assert_eq!(signal(":Guest:22\n*:Office:5G:85"), Some(("Office:5G", 85)));
    assert_eq!(signal("*:Bad:101"), None)
}
pub fn worker(tx: Sender<Event>) -> Sender<usize> {
    let (send, rx) = channel();
    thread::spawn(move || {
        for page in rx {
            let mut data = Stats::default();
            if matches!(page, 2 | 4) {
                data.wifi = state(&query(&["nmcli", "-t", "radio", "wifi"]));
                data.bt = query(&["bluetoothctl", "show"])
                    .lines()
                    .find_map(|l| l.trim().strip_prefix("Powered: ").and_then(state));
                let radios = query(&["rfkill", "--raw", "--noheadings", "--output", "SOFT"]);
                data.airplane = airplane(&radios);
            }
            match page {
                2 => {
                    let devices = query(&[
                        "nmcli",
                        "-t",
                        "-e",
                        "no",
                        "-f",
                        "TYPE,CONNECTION",
                        "device",
                        "status",
                    ]);
                    data.network = devices
                        .lines()
                        .find_map(|l| {
                            l.strip_prefix("wifi:")
                                .filter(|s| !s.is_empty() && *s != "--")
                        })
                        .unwrap_or("")
                        .into();
                    if data.wifi == Some(true) {
                        let scan = query(&[
                            "nmcli",
                            "-t",
                            "-e",
                            "no",
                            "-f",
                            "IN-USE,SSID,SIGNAL",
                            "device",
                            "wifi",
                            "list",
                            "--rescan",
                            "no",
                        ]);
                        if let Some((name, power)) = signal(&scan) {
                            if !name.is_empty() {
                                data.network = name.into()
                            }
                            data.signal = Some(power)
                        }
                    }
                    if data.bt == Some(true) {
                        bluetooth(&mut data)
                    }
                }
                3 => {
                    data.cores = frequencies(
                        &read("/proc/cpuinfo"),
                        std::path::Path::new("/sys/devices/system/cpu"),
                    );
                    data.temp = temperature();
                }
                4 => {
                    data.mic = query(&["pactl", "get-source-mute", "@DEFAULT_SOURCE@"])
                        .strip_prefix("Mute: ")
                        .and_then(state);
                }
                _ => continue,
            }
            if tx.send(Event::Stats(page, data)).is_err() {
                break;
            }
        }
    });
    send
}
pub fn next(i: usize, right: bool, count: usize) -> usize {
    if right {
        (i + 1).min(count.saturating_sub(1))
    } else {
        i.saturating_sub(1)
    }
}
pub fn click_panel(a: &mut App, x: f64, y: f64) {
    if !(40. ..560.).contains(&x) || !(44. ..161.).contains(&y) {
        return;
    }
    let s = &a.stats;
    if a.tab == 3 {
        a.core_page = core_nav(a.core_page, s.cores.len(), x, y);
        return;
    }
    let target = if a.tab == 4 {
        if !(48. ..348.).contains(&x) || !(44. ..160.).contains(&y) {
            return;
        }
        match (((x - 48.) / 100.) as usize, y >= 102.) {
            (0, false) => (2, false, false),
            (1, false) => (2, false, true),
            (2, false) => (4, false, true),
            (0, true) => (4, false, false),
            (1, true) => (4, true, false),
            _ => (4, true, true),
        }
    } else {
        if (295. ..305.).contains(&x) || (111. ..119.).contains(&y) {
            return;
        }
        (a.tab, y >= 119., x >= 305.)
    };
    let cmd: &[&str] = match target {
        (2, false, _) if s.airplane == Some(true) => return,
        (2, false, false) => match s.wifi {
            Some(true) => &["nmcli", "radio", "wifi", "off"],
            Some(false) => &["nmcli", "radio", "wifi", "on"],
            None => return,
        },
        (2, false, true) => match s.bt {
            Some(true) => &["bluetoothctl", "power", "off"],
            Some(false) => &["bluetoothctl", "power", "on"],
            None => return,
        },
        (2, true, false) => &["cinnamon-settings", "network"],
        (2, true, true) => &["blueman-manager"],
        (4, false, false) if s.mic.is_some() => {
            &["pactl", "set-source-mute", "@DEFAULT_SOURCE@", "toggle"]
        }
        (4, false, true) => match s.airplane {
            Some(true) => &["rfkill", "unblock", "all"],
            Some(false) => &["rfkill", "block", "all"],
            None => return,
        },
        (4, true, false) => &["cinnamon-settings", "sound"],
        (4, true, true) => {
            a.pinned = !a.pinned;
            return;
        }
        _ => return,
    };
    if a.now() < a.control_until {
        return;
    }
    if !target.1 {
        let rect = if a.tab == 4 {
            (
                52. + 100. * ((x - 48.) / 100.).floor(),
                if y >= 102. { 102. } else { 44. },
                92.,
                56.,
            )
        } else {
            (if target.2 { 310. } else { 45. }, 45., 244., 62.)
        };
        visual::press(a, rect)
    }
    a.control_until = a.now() + 0.5;
    a.refresh = a.now() + 0.4;
    action(
        a.tx.clone(),
        cmd[0],
        cmd[1..].iter().map(|x| x.to_string()).collect(),
    );
}
#[test]
fn metrics() {
    assert_eq!(memory("MemTotal: 800 kB\nMemAvailable: 200 kB"), Some(75));
    assert_eq!(percent(20, 0), None);
    assert_eq!(state("unknown"), None);
}
#[test]
fn limits() {
    assert_eq!(next(4, true, 6), 5);
    assert_eq!(next(0, false, 6), 0);
    assert_eq!(next(1, true, 6), 2);
}

pub unsafe fn paint(c: P, a: &App, page: usize, k: Color) {
    let s = &a.stats;
    let text = |x: f64, y: f64, w: i32, t: &str, f: &str, color: Color| {
        label(c, x, y, w, t, f, color, false)
    };
    let link = |x: f64, t: &str| {
        text(x, 130., 204, t, "Sans Medium 15px", WHITE);
        text(x + 212., 126., 20, "↗", "Sans 18px", MUTED);
    };
    let toggle =
        |x: f64, g: Glyph, name: &str, desc: &str, active: Option<bool>, percent: Option<u8>| {
            let on = active == Some(true);
            icon(c, g, x + 12., 77., if on { k } else { MUTED });
            text(x + 40., 54., 136, name, "Sans Semi-Bold 17px", WHITE);
            text(
                x + 40.,
                80.,
                if percent.is_some() { 130 } else { 178 },
                if active.is_none() {
                    "Tidak tersedia"
                } else {
                    desc
                },
                visual::BODY,
                MUTED,
            );
            if let Some(v) = percent {
                text(
                    x + 181.,
                    84.,
                    56,
                    &format!("{v}%"),
                    "Sans Semi-Bold 13px",
                    k,
                )
            }
            if active.is_some() {
                pill(
                    c,
                    x + 188.,
                    54.,
                    40.,
                    22.,
                    11.,
                    if on { k } else { MUTED },
                    if on {
                        1.
                    } else {
                        0.32 + 0.10 * visual::contrast(a)
                    },
                );
                pill(
                    c,
                    x + if on { 209. } else { 191. },
                    57.,
                    16.,
                    16.,
                    8.,
                    if on { DARK } else { WHITE },
                    1.,
                );
            }
        };
    if page == 4 {
        quick(c, a, k);
        return;
    }
    visual::separator(c, a);
    if page != 3 {
        visual::rule(c, a, 300., 56., visual::DIVIDER, 40.);
    }
    match page {
        2 => {
            toggle(
                52.,
                Glyph::Wifi,
                "Wi-Fi",
                if s.wifi != Some(true) {
                    "Nonaktif"
                } else if s.network.is_empty() {
                    "Belum terhubung"
                } else {
                    &s.network
                },
                s.wifi,
                s.signal,
            );
            toggle(
                320.,
                Glyph::Bluetooth,
                "Bluetooth",
                if s.bt == Some(true) {
                    if s.device.is_empty() {
                        "Belum terhubung"
                    } else {
                        &s.device
                    }
                } else {
                    "Nonaktif"
                },
                s.bt,
                s.charge,
            );
            link(52., "Pengaturan jaringan");
            link(320., "Kelola perangkat");
        }
        3 => {
            for (i, (g, name, value, unit)) in [
                (Glyph::Heat, "Suhu CPU", s.temp, "°C"),
                (Glyph::Chip, "CPU", s.cpu.map(i32::from), "%"),
                (Glyph::Memory, "RAM", s.ram.map(i32::from), "%"),
            ]
            .into_iter()
            .enumerate()
            {
                let x = visual::EDGE + i as f64 * 172.;
                if i > 0 {
                    a.history.draw(c, x + 55., i - 1, k)
                }
                gauge(c, g, x + 23., 76., a.gauges.0[i]);
                text(x + 60., 50., 112, name, "Sans Medium 13px", MUTED);
                let val = value
                    .map(|v| format!("{v}{unit}"))
                    .unwrap_or_else(|| "—".into());
                let fade = value.is_some() && a.style.metrics[i] < 1.;
                if fade {
                    cairo_push_group(c)
                }
                text(
                    x + 60.,
                    66.,
                    112,
                    &val,
                    "Sans Semi-Bold 22px",
                    if value.is_some_and(|v| v >= 90) {
                        (1., 0.48, 0.39)
                    } else {
                        WHITE
                    },
                );
                if fade {
                    cairo_pop_group_to_source(c);
                    cairo_paint_with_alpha(c, smooth(a.style.metrics[i]))
                }
            }
            core_row(c, a, k);
        }
        _ => {}
    }
}

fn airplane(raw: &str) -> Option<bool> {
    if raw.is_empty() || raw.lines().any(|l| !matches!(l, "blocked" | "unblocked")) {
        return None;
    }
    Some(raw.lines().all(|l| l == "blocked"))
}
pub fn slider(x: f64, y: f64) -> Option<bool> {
    if !(44. ..=161.).contains(&y) {
        return None;
    }
    if (383. ..449.).contains(&x) {
        Some(false)
    } else if (464. ..530.).contains(&x) {
        Some(true)
    } else {
        None
    }
}
fn level(sound: bool, y: f64) -> u8 {
    ((157. - y) * 100. / 110.)
        .round()
        .clamp(if sound { 0. } else { 10. }, 100.) as u8
}
fn volume(a: &App) -> Option<u8> {
    if a.m.volume == "Senyap" {
        Some(0)
    } else {
        a.m.volume.trim_end_matches('%').parse().ok()
    }
}
pub fn adjust(a: &mut App, sound: bool, y: f64, commit: bool) {
    let v = level(sound, y);
    if !sound && a.light.shown.is_some() {
        a.light.shown = Some(f64::from(v));
    }
    a.adjusting = Some((sound, v));
    if !commit {
        return;
    }
    a.adjusting = None;
    let value = format!("{v}%");
    if sound && volume(a).is_some() {
        let muted = a.m.volume == "Senyap";
        let tx = a.tx.clone();
        a.m.volume = value.clone();
        thread::spawn(move || {
            let run = |cmd: &str, arg: &str| {
                Command::new("pactl")
                    .args([cmd, "@DEFAULT_SINK@", arg])
                    .status()
                    .is_ok_and(|s| s.success())
            };
            if !run("set-sink-volume", &value) || (muted && v > 0 && !run("set-sink-mute", "0")) {
                let _ = tx.send(Event::Error);
            }
        });
    } else if !sound {
        let id = a.light.request(Some(v));
        if a.light_worker.send((id, Some(v))).is_err() {
            a.light.receive(id, None);
            a.error = a.now() + 3.;
        }
        a.refresh = a.now() + 0.4;
    }
}
unsafe fn quick(c: P, a: &App, k: Color) {
    let s = &a.stats;
    let radio = |v| if s.airplane == Some(true) { None } else { v };
    for (i, (name, on)) in [
        ("Wi-Fi", radio(s.wifi)),
        ("Bluetooth", radio(s.bt)),
        ("Pesawat", s.airplane),
        ("Mikrofon", s.mic.map(|v| !v)),
        ("Audio", Some(false)),
        ("Tetap tampil", Some(a.pinned)),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 98. + 100. * (i % 3) as f64;
        let y = 61. + 58. * (i / 3) as f64;
        let color = match on {
            Some(true) => k,
            Some(false) => MUTED,
            None => mix(DARK, MUTED, 0.45),
        };
        match i {
            0 => icon(c, Glyph::Wifi, x, y, color),
            1 => icon(c, Glyph::Bluetooth, x, y, color),
            3 => icon(c, Glyph::Mic, x, y, color),
            2 => symbol(c, x, y, color, 0),
            4 => symbol(c, x, y, color, 1),
            _ => symbol(c, x, y, color, 2),
        }
        label(
            c,
            x - 49.,
            y + 14.,
            98,
            name,
            visual::MEDIUM,
            if i == 4 { WHITE } else { color },
            true,
        );
    }
    visual::rule(c, a, 359., 52., visual::DIVIDER, 100.);
    for (sound, x, mut val) in [
        (false, 416., a.light.shown.map(|v| v.round() as u8)),
        (true, 497., volume(a)),
    ] {
        if let Some((which, v)) = a.adjusting {
            if which == sound && val.is_some() {
                val = Some(v)
            }
        }
        let h = if sound {
            val.unwrap_or(0).min(100) as f64
        } else {
            a.light.shown.unwrap_or(0.)
        } * 1.1;
        cairo_save(c);
        path(c, x - 30., 47., 60., 110., 26.);
        cairo_clip(c);
        pill(c, x - 30., 47., 60., 110., 0., WHITE, visual::track(a));
        let content = |color| {
            if sound {
                symbol(c, x, 76., color, 3)
            } else {
                icon(c, Glyph::Sun, x, 76., color)
            }
            label(
                c,
                x - 30.,
                121.,
                60,
                &val.map(|v| format!("{v}%")).unwrap_or("—".into()),
                if a.adjusting.is_some_and(|(which, _)| which == sound) {
                    "Sans Bold 18px"
                } else {
                    visual::TITLE
                },
                color,
                true,
            );
        };
        content(WHITE);
        if h > 0. {
            path(c, x - 30., 157. - h, 60., h, 0.);
            cairo_clip(c);
            pill(
                c,
                x - 30.,
                47.,
                60.,
                110.,
                0.,
                if sound { k } else { WHITE },
                1.,
            );
            content(DARK);
        }
        cairo_restore(c);
    }
}
pub(super) unsafe fn symbol(c: P, x: f64, y: f64, color: Color, id: u8) {
    cairo_save(c);
    cairo_translate(c, x, y);
    ink(c, color, 1.);
    cairo_set_line_width(c, 1.8);
    cairo_set_line_cap(c, 1);
    cairo_set_line_join(c, 1);
    let line = |points: &[(f64, f64)]| {
        cairo_move_to(c, points[0].0, points[0].1);
        for &(x, y) in &points[1..] {
            cairo_line_to(c, x, y)
        }
        cairo_stroke(c);
    };
    match id {
        0 => line(&[
            (0., -10.),
            (1.5, -8.),
            (2., -3.),
            (10., 2.),
            (10., 4.),
            (2., 2.),
            (1.5, 7.),
            (4., 9.),
            (4., 10.),
            (0., 9.),
            (-4., 10.),
            (-4., 9.),
            (-1.5, 7.),
            (-2., 2.),
            (-10., 4.),
            (-10., 2.),
            (-2., -3.),
            (-1.5, -8.),
            (0., -10.),
        ]),
        1 => {
            for (x, y) in [(-7., 3.), (0., -4.), (7., 1.)] {
                line(&[(x, -9.), (x, 9.)]);
                pill(c, x - 2.5, y - 2.5, 5., 5., 2.5, color, 1.);
            }
        }
        2 => {
            line(&[
                (-6., -9.),
                (6., -9.),
                (4., -7.),
                (4., -2.),
                (8., 3.),
                (-8., 3.),
                (-4., -2.),
                (-4., -7.),
                (-6., -9.),
            ]);
            line(&[(0., 3.), (0., 10.)]);
        }
        _ => {
            line(&[
                (-10., -3.),
                (-6., -3.),
                (-1., -8.),
                (-1., 8.),
                (-6., 3.),
                (-10., 3.),
                (-10., -3.),
            ]);
            for r in [5., 9.] {
                cairo_arc(c, 0., 0., r, -0.8, 0.8);
                cairo_stroke(c);
            }
        }
    }
    cairo_restore(c);
}
#[test]
fn quick_controls() {
    assert_eq!(slider(416., 55.), Some(false));
    assert_eq!(slider(497., 152.), Some(true));
    assert_eq!(slider(456., 80.), None);
    assert_eq!(level(false, 170.), 10);
    assert_eq!(level(true, 157.), 0);
    assert_eq!(level(true, 102.), 50);
    assert_eq!(level(false, 0.), 100);
    assert_eq!(airplane("blocked\nunblocked"), Some(false));
    assert_eq!(airplane("blocked"), Some(true));
    assert_eq!(airplane(""), None);
}

const GREEN: Color = (0.24, 0.91, 0.52);
const YELLOW: Color = (1., 0.85, 0.21);
const RED: Color = (1., 0.29, 0.28);

fn gauge_color(v: f64) -> Color {
    if v <= 60. {
        mix(GREEN, YELLOW, ((v - 30.) / 30.).clamp(0., 1.))
    } else {
        mix(YELLOW, RED, ((v - 60.) / 30.).min(1.))
    }
}

#[derive(Default)]
pub struct Gauges(pub(super) [Option<f64>; 3]);
impl Gauges {
    pub fn update(&mut self, s: &Stats, dt: f64) -> bool {
        let mut changed = false;
        for (shown, raw) in
            self.0
                .iter_mut()
                .zip([s.temp, s.cpu.map(i32::from), s.ram.map(i32::from)])
        {
            let next = raw.map(|v| {
                let target = f64::from(v.clamp(0, 100));
                let old = shown.unwrap_or(target);
                if (target - old).abs() < 0.05 {
                    target
                } else {
                    old + (target - old) * (1. - (-14. * dt).exp())
                }
            });
            changed |= *shown != next;
            *shown = next;
        }
        changed
    }
}

unsafe fn gauge(c: P, g: Glyph, x: f64, y: f64, value: Option<f64>) {
    use std::f64::consts::{FRAC_PI_2, TAU};
    cairo_save(c);
    cairo_new_path(c);
    cairo_set_line_width(c, 3.);
    ink(c, WHITE, 0.13);
    cairo_arc(c, x, y, 21., 0., TAU);
    cairo_stroke(c);
    let color = value.map(gauge_color).unwrap_or(MUTED);
    if let Some(level) = value.filter(|v| *v > 0.) {
        cairo_set_line_cap(c, 1);
        ink(c, color, 1.);
        cairo_arc(c, x, y, 21., -FRAC_PI_2, TAU * level / 100. - FRAC_PI_2);
        cairo_stroke(c);
    }
    icon(c, g, x, y, color);
    cairo_restore(c);
}

#[test]
fn gauge_limits_and_motion() {
    let mut s = Stats {
        temp: Some(106),
        cpu: Some(0),
        ram: None,
        ..Default::default()
    };
    let mut g = Gauges::default();
    g.update(&s, 0.);
    assert_eq!(g.0, [Some(100.), Some(0.), None]);
    s.cpu = Some(100);
    s.temp = None;
    g.update(&s, 0.016);
    assert!(matches!(g.0[1],Some(v) if v>0. && v<100.));
    assert_eq!(g.0[0], None);
    for _ in 0..60 {
        g.update(&s, 0.016);
    }
    assert_eq!(g.0[1], Some(100.));
    assert_eq!(gauge_color(15.), GREEN);
    assert_eq!(gauge_color(60.), YELLOW);
    assert_eq!(gauge_color(97.), RED);
}

fn frequencies(info: &str, root: &std::path::Path) -> Vec<Option<u64>> {
    let mut cores = std::collections::BTreeMap::new();
    for block in info.split("\n\n") {
        let field = |key: &str| {
            block
                .lines()
                .filter_map(|l| l.split_once(':'))
                .find(|(k, _)| k.trim() == key)
                .map(|(_, v)| v.trim())
        };
        let Some(cpu) = field("processor").and_then(|v| v.parse::<u32>().ok()) else {
            continue;
        };
        let dir = root.join(format!("cpu{cpu}"));
        let topology = |name: &str, key: &str| {
            field(key)
                .and_then(|v| v.parse::<u32>().ok())
                .or_else(|| read(dir.join("topology").join(name)).trim().parse().ok())
        };
        let socket = topology("physical_package_id", "physical id").unwrap_or(0);
        let core = topology("core_id", "core id");
        let khz = ["cpuinfo_cur_freq", "scaling_cur_freq"]
            .into_iter()
            .find_map(|file| {
                read(dir.join("cpufreq").join(file))
                    .trim()
                    .parse::<u64>()
                    .ok()
                    .filter(|n| *n > 0)
            })
            .or_else(|| {
                field("cpu MHz")?
                    .parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite() && *v > 0.)
                    .map(|v| (v * 1000.).round() as u64)
            });
        let entry = cores
            .entry((socket, core.is_none(), core.unwrap_or(cpu)))
            .or_insert(None);
        *entry = (*entry).max(khz);
    }
    cores.into_values().collect()
}
pub const PER_PAGE: usize = 4;
fn core_nav(page: usize, count: usize, x: f64, y: f64) -> usize {
    let last = count.saturating_sub(1) / PER_PAGE;
    if y < 113. {
        page.min(last)
    } else if x < 86. {
        page.saturating_sub(1).min(last)
    } else if x >= 514. {
        (page + 1).min(last)
    } else {
        page.min(last)
    }
}
unsafe fn core_row(c: P, a: &App, k: Color) {
    let cores = &a.stats.cores;
    if cores.is_empty() {
        label(
            c,
            52.,
            130.,
            496,
            "Frekuensi core belum tersedia",
            visual::BODY,
            MUTED,
            true,
        );
        return;
    }
    let start = a.core_page * PER_PAGE;
    if cores.len() > PER_PAGE {
        for (x, dir, active) in [
            (62., -1., start > 0),
            (538., 1., start + PER_PAGE < cores.len()),
        ] {
            cairo_save(c);
            ink(c, k, if active { 1. } else { 0.28 });
            cairo_set_line_cap(c, 1);
            cairo_set_line_join(c, 1);
            cairo_set_line_width(c, 2.);
            cairo_new_path(c);
            cairo_move_to(c, x - dir * 3., 132.);
            cairo_line_to(c, x + dir * 3., 138.);
            cairo_line_to(c, x - dir * 3., 144.);
            cairo_stroke(c);
            cairo_restore(c);
        }
    }
    let count = (cores.len() - start).min(PER_PAGE);
    for (i, v) in cores.iter().skip(start).take(PER_PAGE).enumerate() {
        let x = 300. + (i as f64 - count as f64 / 2.) * 106. + 15.;
        let id = start + i;
        let peak = v.is_some() && v.as_ref() == cores.iter().flatten().max();
        if peak {
            pill(c, x - 18., 120., 101., 36., visual::CONTROL_RADIUS, k, 0.15)
        }
        cairo_save(c);
        cairo_translate(c, x, 138.);
        ink(c, k, 1.);
        cairo_set_line_width(c, 1.5);
        cairo_set_line_cap(c, 1);
        path(c, -10., -10., 20., 20., 4.);
        cairo_stroke(c);
        for side in [-1., 1.] {
            for pin in [-5., 0., 5.] {
                cairo_move_to(c, pin, side * 10.);
                cairo_line_to(c, pin, side * 13.);
                cairo_move_to(c, side * 10., pin);
                cairo_line_to(c, side * 13., pin);
            }
        }
        cairo_stroke(c);
        label(
            c,
            -10.,
            -8.,
            20,
            &id.to_string(),
            if id < 100 {
                "Sans Bold 12px"
            } else {
                "Sans Bold 10px"
            },
            k,
            true,
        );
        cairo_restore(c);
        let speed = v
            .map(|n| format!("{:.1} GHz", n as f64 / 1_000_000.))
            .unwrap_or_else(|| "—".into());
        label(c, x + 21., 128., 72, &speed, visual::TITLE, WHITE, false);
    }
}
#[test]
fn core_navigation() {
    assert_eq!(core_nav(0, 4, 536., 134.), 0);
    assert_eq!(core_nav(0, 5, 536., 134.), 1);
    assert_eq!(core_nav(1, 5, 62., 134.), 0);
    assert_eq!(core_nav(0, 8, 536., 66.), 0);
}
#[test]
fn core_frequencies() {
    let info="processor: 0\ncore id: 0\ncpu MHz: 400.0\n\nprocessor: 1\ncore id: 1\ncpu MHz: 2040.1\n\nprocessor: 2\ncore id: 1\ncpu MHz: 2200\n\nprocessor: 3\nphysical id: 1\ncore id: 0";
    assert_eq!(
        frequencies(info, std::path::Path::new("/dev/null")),
        vec![Some(400000), Some(2200000), None]
    );
}

pub fn keyboard_level(a: &mut App, sound: bool, up: bool) {
    let value = if sound { volume(a) } else { a.light.target };
    if let Some(v) = value {
        let next = (v as i32 + if up { 5 } else { -5 }).clamp(if sound { 0 } else { 10 }, 100);
        adjust(a, sound, 157. - 1.1 * next as f64, true);
    }
}
pub unsafe fn pin(c: P, x: f64, y: f64, k: Color) {
    cairo_save(c);
    cairo_translate(c, x, y);
    cairo_scale(c, 0.55, 0.55);
    symbol(c, 0., 0., k, 2);
    cairo_restore(c)
}
