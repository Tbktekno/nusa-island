use super::*;
use serde_json::Value;
use std::{f64::consts::TAU, process::Command, thread};
struct Hour {
    time: String,
    temp: i32,
    code: u8,
    day: bool,
}
pub struct Forecast {
    city: String,
    now: Hour,
    hours: Vec<Hour>,
}
#[derive(Default)]
pub struct Weather {
    data: Option<Forecast>,
    loading: bool,
    failed: bool,
    next: f64,
}
fn get(url: &str) -> Option<Value> {
    let out = Command::new("curl")
        .args([
            "-q",
            "-fsS",
            "--max-time",
            "9",
            "--max-filesize",
            "131072",
            url,
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    serde_json::from_slice(&out.stdout).ok()
}
fn location(v: &Value) -> Option<(String, f64, f64)> {
    let city = v["city"].as_str()?.trim();
    let (lat, lon) = v["loc"].as_str()?.split_once(',')?;
    let lat: f64 = lat.parse().ok()?;
    let lon: f64 = lon.parse().ok()?;
    if city.is_empty()
        || city.chars().any(char::is_control)
        || !(-90. ..=90.).contains(&lat)
        || !(-180. ..=180.).contains(&lon)
    {
        return None;
    }
    Some((city.to_owned(), lat, lon))
}
fn parse(city: String, v: &Value) -> Option<Forecast> {
    let sample = |section: &Value, index: Option<usize>| {
        let field = |key: &str| match index {
            Some(i) => &section[key][i],
            None => &section[key],
        };
        Some(Hour {
            time: field("time").as_str()?.get(11..16)?.to_owned(),
            temp: field("temperature_2m").as_f64()?.round() as i32,
            code: u8::try_from(field("weather_code").as_u64()?).ok()?,
            day: field("is_day").as_u64()? == 1,
        })
    };
    let now = sample(&v["current"], None)?;
    let hours = (1..=5)
        .map(|i| sample(&v["hourly"], Some(i)))
        .collect::<Option<Vec<_>>>()?;
    Some(Forecast { city, now, hours })
}
fn fetch() -> Option<Forecast> {
    let (city, lat, lon) = location(&get("https://ipinfo.io/json")?)?;
    let fields = "temperature_2m,weather_code,is_day";
    let url=format!("https://api.open-meteo.com/v1/forecast?latitude={lat:.2}&longitude={lon:.2}&current={fields}&hourly={fields}&forecast_hours=6&timezone=auto");
    parse(city, &get(&url)?)
}
pub fn start(a: &mut App) {
    if a.weather.loading || a.now() < a.weather.next {
        return;
    }
    a.weather.loading = true;
    let tx = a.tx.clone();
    thread::spawn(move || {
        let _ = tx.send(Event::Weather(fetch()));
    });
}
pub fn tick(a: &mut App) {
    if a.open && a.tab == 5 && a.weather.data.is_some() && !a.weather.failed {
        start(a)
    }
}
pub fn finish(a: &mut App, data: Option<Forecast>) {
    a.weather.loading = false;
    a.weather.failed = data.is_none();
    a.weather.next = a.now() + if data.is_some() { 900. } else { 2. };
    a.weather.data = data;
}
pub fn click(a: &mut App, x: f64, y: f64) {
    if a.weather.loading {
        return;
    }
    if a.weather.data.is_none() && (180. ..420.).contains(&x) && (112. ..162.).contains(&y) {
        start(a)
    } else if a.weather.data.is_some() && x < 219. && y >= 45. {
        a.weather = Weather::default()
    }
}
pub fn preview() -> Weather {
    let hours = [
        (17, 28, 2, true),
        (18, 27, 3, false),
        (19, 25, 61, false),
        (20, 24, 95, false),
        (21, 23, 80, false),
        (22, 23, 0, false),
    ]
    .into_iter()
    .map(|(h, temp, code, day)| Hour {
        time: format!("{h}:00"),
        temp,
        code,
        day,
    })
    .collect::<Vec<_>>();
    let mut it = hours.into_iter();
    Weather {
        data: Some(Forecast {
            city: "Bandung".into(),
            now: it.next().unwrap(),
            hours: it.collect(),
        }),
        ..Default::default()
    }
}
unsafe fn symbol(c: P, x: f64, y: f64, size: f64, h: &Hour) {
    cairo_save(c);
    cairo_translate(c, x, y);
    cairo_scale(c, size, size);
    cairo_set_line_cap(c, 1);
    let disk = |x: f64, y: f64, r: f64, color| pill(c, x - r, y - r, r * 2., r * 2., r, color, 1.);
    let line = |x, y, u, v, col| {
        cairo_new_path(c);
        ink(c, col, 1.);
        cairo_set_line_width(c, 2.1);
        cairo_move_to(c, x, y);
        cairo_line_to(c, u, v);
        cairo_stroke(c);
    };
    let gold = (1., 0.79, 0.27);
    let rain = (0.29, 0.77, 1.);
    if h.code <= 2 {
        cairo_save(c);
        if h.code != 0 {
            cairo_translate(c, -7., -6.);
            cairo_scale(c, 0.72, 0.72)
        }
        if h.day {
            disk(0., 0., 8., gold);
            for n in 0..8 {
                let (s, t) = (TAU * n as f64 / 8.).sin_cos();
                line(11. * s, 11. * t, 15. * s, 15. * t, gold);
            }
        } else {
            cairo_new_path(c);
            cairo_arc(c, 0., 0., 12., -0.25, 4.45);
            cairo_curve_to(
                c,
                -6.,
                0.,
                1.,
                6.,
                12. * (-0.25_f64).cos(),
                12. * (-0.25_f64).sin(),
            );
            ink(c, (0.83, 0.87, 1.), 1.);
            cairo_fill(c);
        }
        cairo_restore(c);
    }
    if h.code != 0 {
        let dy = if h.code <= 3 { 4. } else { -3. };
        let cloud = (0.81, 0.9, 1.);
        pill(c, -16., dy - 6., 32., 13., 6.5, cloud, 1.);
        disk(-3., dy - 3., 9., WHITE);
        disk(6., dy - 1., 7., cloud);
        pill(c, -12., dy - 2., 23., 9., 4., cloud, 1.);
        match h.code {
            45 | 48 => {
                line(-13., 8., 10., 8., MUTED);
                line(-7., 13., 14., 13., WHITE);
            }
            71..=77 | 85 | 86 => {
                for x in [-9., 0., 9.] {
                    disk(x, 10., 2., WHITE);
                }
            }
            95..=99 => {
                cairo_new_path(c);
                cairo_move_to(c, 0., 2.);
                for (x, y) in [
                    (6., 2.),
                    (2., 8.),
                    (7., 8.),
                    (-4., 18.),
                    (-1., 11.),
                    (-6., 11.),
                ] {
                    cairo_line_to(c, x, y);
                }
                ink(c, gold, 1.);
                cairo_fill(c);
            }
            51..=82 => {
                for x in [-8., 0., 8.] {
                    line(x, 8., x - 2., if x == 0. { 15. } else { 12. }, rain);
                }
            }
            _ => {}
        }
    }
    cairo_restore(c);
}
pub unsafe fn paint(c: P, a: &App, k: Color) {
    let w = &a.weather;
    let text = |x, y, width, s: &str, font: &str, col| label(c, x, y, width, s, font, col, true);
    let Some(f) = &w.data else {
        symbol(
            c,
            300.,
            63.,
            1.1,
            &Hour {
                time: String::new(),
                temp: 0,
                code: 2,
                day: true,
            },
        );
        let msg = if w.loading {
            "Memuat lokasi dan cuaca…"
        } else if w.failed {
            "Lokasi atau cuaca tidak tersedia"
        } else {
            "Kota dari IPinfo (IP) · Prakiraan Open-Meteo"
        };
        text(50., 86., 500, msg, "Sans 14px", WHITE);
        if !w.loading {
            pill(c, 201., 116., 198., 36., 18., k, 0.15);
            text(
                201.,
                124.,
                198,
                if w.failed {
                    "Coba lagi"
                } else {
                    "Aktifkan cuaca"
                },
                "Sans Semi-Bold 15px",
                k,
            );
        }
        return;
    };
    let pin = if w.loading { MUTED } else { k };
    cairo_new_path(c);
    cairo_arc(c, 63., 57., 7., 2.5, TAU + 0.64);
    cairo_line_to(c, 63., 69.);
    ink(c, pin, 1.);
    cairo_fill(c);
    pill(c, 60.5, 54.5, 5., 5., 2.5, DARK, 1.);
    label(
        c,
        79.,
        48.,
        139,
        &f.city,
        "Sans Semi-Bold 16px",
        WHITE,
        false,
    );
    symbol(c, 80., 103., 1.57, &f.now);
    text(
        109.,
        82.,
        107,
        &format!("{}°C", f.now.temp),
        "Sans Bold 30px",
        WHITE,
    );
    label(
        c,
        55.,
        137.,
        166,
        &format!("{}  ·  Open-Meteo", f.now.time),
        "Sans 12px",
        MUTED,
        false,
    );
    pill(c, 222., 48., 1., 104., 0., WHITE, 0.14);
    for (i, h) in f.hours.iter().enumerate() {
        let x = 264. + i as f64 * 63.;
        text(x - 31., 49., 62, &h.time, "Sans Medium 13px", MUTED);
        symbol(c, x, 96., 1., h);
        text(
            x - 31.,
            126.,
            62,
            &format!("{}°", h.temp),
            "Sans Semi-Bold 18px",
            WHITE,
        );
    }
}
#[test]
fn ip_coordinates() {
    assert!(location(&serde_json::json!({"city":"Bandung","loc":"-6.92,107.62"})).is_some());
    assert!(location(&serde_json::json!({"city":"A","loc":"91,3"})).is_none());
}
#[test]
fn forecast_hours() {
    let data = serde_json::json!({"current":{"time":"2026-01-01T23:15","temperature_2m":24.2,"weather_code":0,"is_day":0},"hourly":{"time":["2026-01-01T23:00","2026-01-02T00:00","2026-01-02T01:00","2026-01-02T02:00","2026-01-02T03:00","2026-01-02T04:00"],"temperature_2m":[24,23,22,21,20,19],"weather_code":[0,1,2,3,45,95],"is_day":[0,0,0,0,0,0]}});
    let f = parse("City".into(), &data).unwrap();
    assert_eq!(f.hours[0].time, "00:00");
    assert_eq!(f.hours[4].temp, 19);
    assert!(parse("City".into(), &Value::Null).is_none());
}
impl Weather {
    pub fn active(&self) -> bool {
        self.data.is_some()
    }
}
