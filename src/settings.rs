use super::*;
use std::{env, fs, path::PathBuf};

fn config() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
        .map(|p| p.join("nusa-island/theme"))
}
pub fn load() -> bool {
    config()
        .and_then(|p| fs::read_to_string(p).ok())
        .is_some_and(|s| s.trim() == "glass")
}
pub fn opacity() -> u8 {
    config()
        .and_then(|p| fs::read_to_string(p.with_file_name("opacity")).ok())
        .and_then(|s| s.trim().parse::<u8>().ok())
        .unwrap_or(60)
        .clamp(10, 100)
}
fn save(glass: bool, opacity: u8) -> std::io::Result<()> {
    let path = config().ok_or_else(|| std::io::Error::other("No config directory"))?;
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(path.with_file_name("opacity"), opacity.to_string())?;
    fs::write(path, if glass { "glass\n" } else { "default\n" })
}
extern "C" {
    fn gtk_window_set_title(w: P, s: S);
    fn gtk_window_set_position(w: P, position: i32);
    fn gtk_window_set_resizable(w: P, v: i32);
    fn gtk_window_present(w: P);
    fn gtk_widget_hide(w: P);
    fn gdk_event_get_keyval(e: P, key: *mut u32) -> i32;
    fn cairo_pattern_create_linear(x: f64, y: f64, x2: f64, y2: f64) -> P;
    fn cairo_pattern_add_color_stop_rgba(p: P, t: f64, r: f64, g: f64, b: f64, a: f64);
}
unsafe fn gradient(c: P, w: f64, h: f64, stops: &[(f64, Color, f64)]) {
    let p = cairo_pattern_create_linear(0., 0., w, h);
    for &(t, (r, g, b), a) in stops {
        cairo_pattern_add_color_stop_rgba(p, t, r, g, b, a);
    }
    cairo_set_source(c, p);
    cairo_pattern_destroy(p);
}
pub unsafe fn surface(c: P, a: &App, bg: Color, k: Color) {
    let t = a.glass_amount;
    let (w, h) = a.bounds();
    if a.style.glass > 0. {
        blur::paint(c, a)
    }
    let alpha = 1. - (1. - visual::tint(a.opacity, a.style.light)) * t * a.style.glass;
    let base = mix(bg, visual::GLASS, 0.65 * t);
    ink(c, mix(base, k, 0.046 * visual::solid(a)), alpha);
    cairo_paint(c);
    if t == 0. {
        return;
    }
    cairo_save(c);
    let blue = (0.38, 0.76, 1.);
    gradient(
        c,
        530.,
        h,
        &[
            (0., blue, 0.22 * t),
            (0.37, WHITE, 0.025 * t),
            (0.7, k, 0.09 * t),
            (1., (0.65, 0.51, 1.), 0.25 * t),
        ],
    );
    cairo_paint(c);
    gradient(
        c,
        0.,
        h,
        &[
            (0., WHITE, 0.17 * t),
            (0.17, WHITE, 0.035 * t),
            (0.72, WHITE, 0.),
            (1., blue, 0.11 * t),
        ],
    );
    cairo_paint(c);
    outline(c, a);
    cairo_set_line_width(c, 2. * visual::DIVIDER);
    gradient(
        c,
        530.,
        0.,
        &[
            (0., WHITE, 0.64 * t),
            (0.32, blue, 0.24 * t),
            (0.58, WHITE, 0.22 * t),
            (0.91, WHITE, 0.58 * t),
            (1., k, 0.4 * t),
        ],
    );
    cairo_stroke(c);
    cairo_translate(c, 265., h);
    cairo_scale(c, w / 2., h);
    cairo_arc(
        c,
        0.12,
        0.99,
        1.05,
        std::f64::consts::PI,
        std::f64::consts::TAU,
    );
    ink(c, WHITE, 0.035 * t);
    cairo_fill(c);
    cairo_restore(c);
}
pub unsafe fn gear(c: P, x: f64, y: f64) {
    cairo_save(c);
    ink(c, WHITE, 0.9);
    cairo_set_line_width(c, 1.6);
    cairo_set_line_join(c, 1);
    cairo_new_path(c);
    for i in 0..32 {
        let angle = (i as f64 - 0.5) * std::f64::consts::TAU / 32.;
        let r = if i % 4 < 2 { 9. } else { 6.8 };
        cairo_line_to(c, x + r * angle.cos(), y + r * angle.sin());
    }
    cairo_close_path(c);
    cairo_stroke(c);
    cairo_arc(c, x, y, 3., 0., std::f64::consts::TAU);
    cairo_stroke(c);
    cairo_restore(c);
}
pub unsafe extern "C" fn draw_settings(_: P, c: P, d: P) -> i32 {
    let a = &*(d as *const App);
    let mint = (0.44, 0.93, 0.78);
    ink(c, DARK, 1.);
    cairo_paint(c);
    label(c, 26., 19., 360, "Tema", "Sans Bold 21px", WHITE, false);
    label(
        c,
        26.,
        51.,
        400,
        "Pilih tampilan Nusa Island.",
        visual::BODY,
        MUTED,
        false,
    );
    for (i, title) in ["Default", "Liquid Glass"].iter().enumerate() {
        let x = 26. + i as f64 * 204.;
        let selected = a.glass == (i == 1);
        cairo_save(c);
        cairo_translate(c, x, 84.);
        path(c, 0., 0., 188., 94., 14.);
        cairo_clip(c);
        gradient(
            c,
            188.,
            69.,
            &[
                (0., (0.1, 0.2, 0.58), 1.),
                (0.5, (0.48, 0.32, 0.85), 1.),
                (1., (0.93, 0.53, 0.56), 1.),
            ],
        );
        cairo_paint(c);
        cairo_arc(c, 40., 120., 86., 0., std::f64::consts::TAU);
        ink(c, (0.15, 0.8, 0.93), 0.62);
        cairo_fill(c);
        cairo_save(c);
        cairo_scale(c, 0.61, 0.74);
        cairo_translate(c, 94. / 0.61 - 265., 0.);
        path(c, 143., -24., 244., 72., 24.);
        cairo_clip(c);
        ink(
            c,
            (0.05, 0.06, 0.08),
            if i == 0 || !a.transparent {
                1.
            } else {
                visual::tint(a.opacity, 0.53)
            },
        );
        cairo_paint(c);
        if i == 1 {
            gradient(
                c,
                0.,
                48.,
                &[(0., WHITE, 0.25), (0.6, WHITE, 0.02), (1., WHITE, 0.2)],
            );
            cairo_paint(c);
            path(c, 143., -24., 244., 72., 24.);
            ink(c, WHITE, 0.55);
            cairo_set_line_width(c, 2. * visual::DIVIDER);
            cairo_stroke(c);
        }
        cairo_restore(c);
        for (j, h) in [6., 14., 10., 16., 8.].into_iter().enumerate() {
            pill(c, 37. + j as f64 * 4., 18. - h / 2., 2.4, h, 1.2, mint, 1.);
        }
        label(c, 112., 10., 55, "17:42", "Sans Bold 12px", WHITE, false);
        cairo_restore(c);
        label(
            c,
            x,
            191.,
            155,
            title,
            visual::TITLE,
            if selected { mint } else { WHITE },
            false,
        );
        cairo_new_path(c);
        cairo_arc(c, x + 177., 201., 8., 0., std::f64::consts::TAU);
        ink(c, if selected { mint } else { MUTED }, 1.);
        cairo_set_line_width(c, 1.5);
        cairo_stroke(c);
        if selected {
            pill(c, x + 173., 197., 8., 8., 4., mint, 1.);
        }
    }
    let tone = if a.glass { mint } else { MUTED };
    label(
        c,
        26.,
        235.,
        290,
        "Opasitas Liquid Glass",
        visual::MEDIUM,
        WHITE,
        false,
    );
    label(
        c,
        370.,
        235.,
        55,
        &format!("{}%", a.opacity),
        "Sans Bold 14px",
        tone,
        true,
    );
    let length = (a.opacity - 10) as f64 / 90. * 376.;
    pill(c, 34., 274., 376., 5., 2.5, WHITE, 0.18);
    if length > 0. {
        pill(c, 34., 274., length, 5., 2.5, tone, 1.);
    }
    pill(c, 26. + length, 268.5, 16., 16., 8., tone, 1.);
    let note = if a.save_failed {
        "Tema aktif, tetapi gagal disimpan."
    } else if a.glass && !a.transparent {
        "Transparansi memerlukan compositor X11."
    } else if a.glass && a.opacity < 100 && !a.backdrop.valid {
        "Blur tidak tersedia. Latar solid aktif."
    } else {
        "Perubahan langsung tersimpan."
    };
    label(c, 26., 301., 400, note, visual::CAPTION, MUTED, false);
    1
}
unsafe fn select(a: &mut App, glass: bool) {
    interaction::wake(a);
    a.glass = glass;
    a.save_failed = save(glass, a.opacity).is_err();
    gtk_widget_queue_draw(a.settings);
    gtk_widget_queue_draw(a.w);
}
fn hit(x: f64, y: f64) -> Option<bool> {
    if !(84. ..220.).contains(&y) {
        return None;
    }
    if (26. ..214.).contains(&x) {
        Some(false)
    } else if (230. ..418.).contains(&x) {
        Some(true)
    } else {
        None
    }
}
unsafe extern "C" fn choose(_: P, e: P, d: P) -> i32 {
    let (mut x, mut y, mut b) = (0., 0., 0);
    gdk_event_get_coords(e, &mut x, &mut y);
    gdk_event_get_button(e, &mut b);
    if b == 1 {
        if (22. ..422.).contains(&x) && (258. ..296.).contains(&y) {
            let a = &mut *(d as *mut App);
            a.opacity_drag = true;
            change(a, x);
        } else if let Some(glass) = hit(x, y) {
            select(&mut *(d as *mut App), glass)
        }
    }
    1
}
fn level(x: f64) -> u8 {
    (10. + 90. * (x - 34.) / 376.).round().clamp(10., 100.) as u8
}
unsafe fn change(a: &mut App, x: f64) {
    interaction::wake(a);
    a.opacity = level(x);
    a.glass = true;
    gtk_widget_queue_draw(a.settings);
    gtk_widget_queue_draw(a.w);
}
unsafe extern "C" fn drag(_: P, e: P, d: P) -> i32 {
    let a = &mut *(d as *mut App);
    if a.opacity_drag {
        let (mut x, mut y) = (0., 0.);
        gdk_event_get_coords(e, &mut x, &mut y);
        change(a, x);
    }
    1
}
unsafe extern "C" fn release(w: P, e: P, d: P) -> i32 {
    drag(w, e, d);
    let a = &mut *(d as *mut App);
    if a.opacity_drag {
        a.opacity_drag = false;
        select(a, true);
    }
    1
}
#[test]
fn opacity_range() {
    assert_eq!(level(-100.), 10);
    assert_eq!(level(243.), 60);
    assert_eq!(level(500.), 100);
}
unsafe extern "C" fn close(w: P, _: P, d: P) -> i32 {
    let a = &mut *(d as *mut App);
    if a.opacity_drag {
        a.opacity_drag = false;
        select(a, true);
    }
    a.settings_open = false;
    a.hide_at = a.now() + AUTO_HIDE_DELAY;
    gtk_widget_hide(w);
    if a.open {
        interaction::take_focus(a);
    }
    interaction::wake(a);
    1
}
unsafe extern "C" fn key(w: P, e: P, d: P) -> i32 {
    let mut k = 0;
    gdk_event_get_keyval(e, &mut k);
    match k {
        0xff52 | 0xff54 => {
            let a = &mut *(d as *mut App);
            a.opacity = (a.opacity as i32 + if k == 0xff52 { 5 } else { -5 }).clamp(10, 100) as u8;
            select(a, true);
        }
        0xff51 | 0xff53 => select(&mut *(d as *mut App), k == 0xff53),
        0xff1b | 0xff0d => return close(w, e, d),
        _ => return 0,
    }
    1
}
pub unsafe fn show(a: &mut App, d: P) {
    a.motion.focus = Some(1);
    if a.settings.is_null() {
        let w = gtk_window_new(0);
        a.settings = w;
        gtk_window_set_title(w, c"Pengaturan Nusa Island".as_ptr());
        gtk_window_set_position(w, 1);
        gtk_window_set_resizable(w, 0);
        gtk_widget_set_size_request(w, 444, 340);
        gtk_widget_set_app_paintable(w, 1);
        gtk_widget_add_events(w, (1 << 8) | (1 << 9) | (1 << 2));
        for (name, cb) in [
            (c"draw", draw_settings as P),
            (c"button-press-event", choose as P),
            (c"button-release-event", release as P),
            (c"motion-notify-event", drag as P),
            (c"key-press-event", key as P),
            (c"delete-event", close as P),
        ] {
            g_signal_connect_data(w, name.as_ptr(), cb, d, null_mut(), 0);
        }
    }
    a.settings_open = true;
    gtk_widget_show(a.settings);
    gtk_window_present(a.settings);
}
#[test]
fn theme_choices() {
    assert_eq!(hit(90., 120.), Some(false));
    assert_eq!(hit(315., 200.), Some(true));
    assert_eq!(hit(220., 120.), None);
}
