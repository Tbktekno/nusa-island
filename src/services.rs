use std::{
    io::{BufRead, BufReader},
    process::{Command, Stdio},
    sync::mpsc::Sender,
    thread,
    time::Duration,
};
#[derive(Default, Clone, PartialEq)]
pub struct Media {
    pub battery: Option<(u8, bool)>,
    pub id: String,
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub volume: String,
    pub clock: String,
    pub date: String,
}
pub enum Event {
    Weather(Option<crate::weather::Forecast>),
    Light(u64, Option<u8>, bool),
    Stats(usize, crate::controls::Stats),
    Status(Media),
    Notice(String, String),
    Offline,
    Error,
    SpotifyFailed,
}
fn get(bin: &str, args: &[&str]) -> String {
    Command::new(bin)
        .args(args)
        .env("LC_ALL", "C.UTF-8")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim_end().to_string())
        .unwrap_or_default()
}
pub fn action(tx: Sender<Event>, bin: &'static str, args: Vec<String>) {
    thread::spawn(move || {
        if !Command::new(bin)
            .args(args)
            .status()
            .is_ok_and(|s| s.success())
        {
            let _ = tx.send(Event::Error);
        }
    });
}
pub fn start(tx: Sender<Event>) -> Option<std::process::Child> {
    let out = tx.clone();
    thread::spawn(move || loop {
        let mut m = Media::default();
        m.battery = system_battery(std::path::Path::new("/sys/class/power_supply"));
        let time = get("date", &["+%H:%M %d %m %Y"]);
        let t: Vec<_> = time.split_whitespace().collect();
        if t.len() == 4 {
            m.clock = t[0].into();
            let month = t[2].parse::<usize>().unwrap_or(0);
            m.date = format!(
                "{} {} {}",
                t[1],
                [
                    "", "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt",
                    "Nov", "Des"
                ][month],
                t[3]
            );
        }
        for id in get("playerctl", &["-l"]).lines() {
            let status = get("playerctl", &["-p", id, "status"]);
            if status == "Playing" || m.id.is_empty() {
                m.id = id.into();
                m.playing = status == "Playing";
            }
            if m.playing {
                break;
            }
        }
        if !m.id.is_empty() {
            let info = get(
                "playerctl",
                &["-p", &m.id, "metadata", "--format", "{{title}}\t{{artist}}"],
            );
            let (a, b) = info.split_once('\t').unwrap_or((&info, ""));
            {
                m.title = a.replace('\n', " ");
                m.artist = b.replace('\n', " ");
            }
        }
        m.volume = if get("pactl", &["get-sink-mute", "@DEFAULT_SINK@"]).ends_with("yes") {
            "Senyap".into()
        } else {
            get("pactl", &["get-sink-volume", "@DEFAULT_SINK@"])
                .split_whitespace()
                .find(|s| s.ends_with('%'))
                .unwrap_or("—")
                .into()
        };
        if out.send(Event::Status(m)).is_err() {
            break;
        }
        thread::sleep(Duration::from_millis(950));
    });
    if let Ok(mut child) = Command::new("dbus-monitor")
        .args([
            "--session",
            "type='method_call',interface='org.freedesktop.Notifications',member='Notify'",
        ])
        .stdout(Stdio::piped())
        .spawn()
    {
        let mut fields = Vec::new();
        let mut reading = false;
        let stream = child.stdout.take().unwrap();
        thread::spawn(move || {
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                if !line.starts_with(' ') {
                    reading = line.starts_with("method call") && line.contains("member=Notify");
                    fields.clear();
                }
                if reading {
                    if let Some(s) = line.trim().strip_prefix("string ") {
                        fields.push(s.trim_matches('"').chars().take(140).collect::<String>());
                        if fields.len() == 3 {
                            reading = false;
                            if tx
                                .send(Event::Notice(fields[0].clone(), fields[2].clone()))
                                .is_err()
                            {
                                break;
                            }
                        }
                    }
                }
            }
            let _ = tx.send(Event::Offline);
        });
        Some(child)
    } else {
        let _ = tx.send(Event::Offline);
        None
    }
}

// Prefer the desktop entry so the desktop session can activate an existing window.
pub fn launch_spotify(tx: Sender<Event>) {
    thread::spawn(move || {
        for id in ["spotify", "com.spotify.Client", "spotify_spotify"] {
            if Command::new("gtk-launch")
                .arg(id)
                .status()
                .is_ok_and(|s| s.success())
            {
                return;
            }
        }
        for (exe, args) in [
            ("spotify", &[][..]),
            ("flatpak", &["run", "com.spotify.Client"][..]),
            ("snap", &["run", "spotify"][..]),
        ] {
            if Command::new(exe)
                .args(args)
                .status()
                .is_ok_and(|s| s.success())
            {
                return;
            }
        }
        let _ = tx.send(Event::SpotifyFailed);
    });
}

fn system_battery(root: &std::path::Path) -> Option<(u8, bool)> {
    let mut online = false;
    let mut batteries = Vec::new();
    for entry in std::fs::read_dir(root).ok()?.flatten() {
        let dir = entry.path();
        let read = |key: &str| std::fs::read_to_string(dir.join(key)).unwrap_or_default();
        if read("scope").trim() == "Device" {
            continue;
        }
        let kind = read("type");
        if kind.trim() != "Battery" {
            online |= !kind.trim().is_empty() && read("online").trim() == "1";
            continue;
        }
        if read("present").trim() == "0" {
            continue;
        }
        if let Ok(level @ 0..=100) = read("capacity").trim().parse::<u8>() {
            let charging = read("status").trim() == "Charging";
            batteries.push((dir, level, charging));
        }
    }
    batteries.sort();
    batteries
        .first()
        .map(|(_, level, charging)| (*level, online || *charging))
}

#[test]
fn battery_reading() {
    use std::fs;
    let root = std::env::temp_dir().join(format!("nusa-test-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    assert_eq!(system_battery(&root), None);
    let bat = root.join("BAT0");
    fs::create_dir(&bat).unwrap();
    fs::write(bat.join("type"), "Battery\n").unwrap();
    for (raw, expected) in [
        ("82\n", Some(82)),
        ("0", Some(0)),
        ("101", None),
        ("invalid", None),
    ] {
        fs::write(bat.join("capacity"), raw).unwrap();
        assert_eq!(system_battery(&root), expected.map(|v| (v, false)));
    }
    fs::write(bat.join("capacity"), "65").unwrap();
    fs::write(bat.join("status"), "Charging").unwrap();
    assert_eq!(system_battery(&root), Some((65, true)));
    let ac = root.join("AC");
    fs::create_dir(&ac).unwrap();
    fs::write(ac.join("type"), "Mains").unwrap();
    fs::write(bat.join("capacity"), "100").unwrap();
    fs::write(bat.join("status"), "Full").unwrap();
    for (value, connected) in [("1", true), ("0", false)] {
        fs::write(ac.join("online"), value).unwrap();
        assert_eq!(system_battery(&root), Some((100, connected)));
    }
    fs::write(bat.join("scope"), "Device").unwrap();
    assert_eq!(system_battery(&root), None);
    fs::remove_dir_all(root).unwrap();
}
