use super::*;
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
    let alpha = 1. - (1. - visual::tint(a.cfg.opacity, a.style.light)) * t * a.style.glass;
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
#[derive(Default)]
pub struct Menu {
    tab: usize,
    row: usize,
}
impl Menu {
    fn end(&self) -> usize {
        [4, 3, 3, 7][self.tab]
    }
    fn bounds(&self, r: usize) -> (f64, f64) {
        if r == 0 {
            return (8., 64.);
        }
        if r == self.end() {
            return (398., 36.);
        }
        match self.tab {
            0 => [(80., 142.), (227., 65.), (300., 65.)][r - 1],
            3 => (79. + (r - 1) as f64 * 47., 45.),
            _ => (92. + (r - 1) as f64 * 122., 81.),
        }
    }
}
const MINT: Color = (0.44, 0.93, 0.78);
unsafe fn choices(c: P, y: f64, title: &str, items: &[&str], selected: usize) {
    label(c, 26., y, 390, title, visual::MEDIUM, WHITE, false);
    let step = 392. / items.len() as f64;
    for (i, t) in items.iter().enumerate() {
        let x = 26. + i as f64 * step;
        if i == selected {
            pill(c, x, y + 26., step - 2., 33., 11., MINT, 0.15)
        }
        label(
            c,
            x,
            y + 34.,
            step as i32 - 2,
            t,
            visual::CAPTION,
            if i == selected { MINT } else { MUTED },
            true,
        );
    }
}
pub unsafe extern "C" fn draw_settings(_: P, c: P, d: P) -> i32 {
    let a = &*(d as *const App);
    let mint = (0.44, 0.93, 0.78);
    ink(c, DARK, 1.);
    cairo_paint(c);
    let m = &a.menu;
    let cfg = a.cfg;
    for (i, t) in ["Tampilan", "Perilaku", "Posisi", "Halaman"]
        .iter()
        .enumerate()
    {
        let x = 22. + 100. * i as f64;
        let k = if m.tab == i { mint } else { MUTED };
        match i {
            0 => icon(c, Glyph::Sun, x + 50., 24., k),
            1 => controls::symbol(c, x + 50., 24., k, 1),
            2 => {
                path(c, x + 39., 16., 22., 15., 3.);
                ink(c, k, 1.);
                cairo_set_line_width(c, 1.6);
                cairo_stroke(c);
                pill(c, x + 45., 19., 10., 3., 1.5, k, 1.);
                pill(c, x + 44., 34., 12., 1.5, 0.75, k, 1.)
            }
            _ => {
                for n in 0..3 {
                    pill(c, x + 39., 15. + n as f64 * 7., 4., 4., 2., k, 1.);
                    pill(c, x + 46., 16. + n as f64 * 7., 14., 2., 1., k, 1.)
                }
            }
        }
        label(c, x, 41., 100, t, visual::CAPTION, k, true);
        if i == m.tab {
            pill(c, x + 23., 64., 54., 2., 1., mint, 1.)
        }
    }
    match m.tab {
        0 => {
            for (i, title) in ["Default", "Liquid Glass"].iter().enumerate() {
                let x = 26. + i as f64 * 204.;
                let selected = a.cfg.glass == (i == 1);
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
                        visual::tint(a.cfg.opacity, 0.53)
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
            let tone = if a.cfg.glass { mint } else { MUTED };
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
                &format!("{}%", a.cfg.opacity),
                "Sans Bold 14px",
                tone,
                true,
            );
            let length = (a.cfg.opacity - 10) as f64 / 90. * 376.;
            pill(c, 34., 274., 376., 5., 2.5, WHITE, 0.18);
            if length > 0. {
                pill(c, 34., 274., length, 5., 2.5, tone, 1.);
            }
            pill(c, 26. + length, 268.5, 16., 16., 8., tone, 1.);
            choices(
                c,
                302.,
                "Ukuran panel",
                &["Compact", "Normal", "Large"],
                cfg.size,
            );
        }
        1 => {
            choices(
                c,
                100.,
                "Sembunyikan otomatis",
                &["500 ms", "1.000 ms", "2.000 ms", "Nonaktif"],
                cfg.hide,
            );
            choices(
                c,
                222.,
                "Durasi notifikasi",
                &["2 detik", "4 detik", "6 detik"],
                cfg.toast,
            );
            label(
                c,
                26.,
                315.,
                395,
                "Pin di Kontrol cepat dapat menahan panel sementara.",
                visual::CAPTION,
                MUTED,
                false,
            );
        }
        2 => {
            choices(
                c,
                100.,
                "Perataan horizontal",
                &["Kiri", "Tengah", "Kanan"],
                cfg.align,
            );
            label(
                c,
                26.,
                220.,
                291,
                "Jarak dari tepi atas",
                visual::MEDIUM,
                WHITE,
                false,
            );
            label(
                c,
                340.,
                220.,
                78,
                &format!("{} px", cfg.offset),
                visual::BUTTON,
                mint,
                true,
            );
            let len = cfg.offset as f64 / 120. * 376.;
            pill(c, 34., 269., 376., 5., 2.5, WHITE, 0.18);
            if len > 0. {
                pill(c, 34., 269., len, 5., 2.5, mint, 1.)
            }
            pill(c, 26. + len, 263.5, 16., 16., 8., mint, 1.);
            label(
                c,
                26.,
                315.,
                390,
                "Arahkan kursor ke posisi baru untuk membuka panel.",
                visual::CAPTION,
                MUTED,
                false,
            );
        }
        _ => {
            for (i, name) in pages::NAMES.iter().enumerate() {
                let y = m.bounds(i + 1).0;
                let on = cfg.pages.0[i];
                label(
                    c,
                    30.,
                    y + 13.,
                    300,
                    name,
                    visual::MEDIUM,
                    if on { WHITE } else { MUTED },
                    false,
                );
                pill(
                    c,
                    371.,
                    y + 11.,
                    42.,
                    22.,
                    11.,
                    if on { mint } else { MUTED },
                    if on { 1. } else { 0.24 },
                );
                pill(
                    c,
                    if on { 394. } else { 374. },
                    y + 14.,
                    16.,
                    16.,
                    8.,
                    if on { DARK } else { WHITE },
                    1.,
                );
            }
        }
    }
    let note = if a.save_failed {
        "Gagal menyimpan perubahan."
    } else if m.tab == 3 {
        "Minimal satu halaman harus aktif."
    } else if m.tab == 0 && cfg.glass && (!a.transparent || cfg.opacity < 100 && !a.backdrop.valid)
    {
        "Blur tidak tersedia. Latar solid aktif."
    } else {
        "Perubahan tersimpan otomatis."
    };
    label(c, 26., 372., 398, note, visual::CAPTION, MUTED, false);
    label(
        c,
        22.,
        407.,
        400,
        "Reset ke Default",
        visual::BUTTON,
        mint,
        true,
    );
    let (y, h) = m.bounds(m.row);
    path(c, 16., y, 412., h, visual::CONTROL_RADIUS);
    ink(c, mint, 0.38);
    cairo_set_line_width(c, 1.3);
    cairo_stroke(c);
    1
}
unsafe fn apply(a: &mut App, old: config::Config, save: bool) {
    let c = a.cfg;
    if (old.align, old.size, old.offset) != (c.align, c.size, c.offset) {
        layout::apply(a)
    }
    if c.pages != old.pages {
        a.tab = c.pages.resolve(a.tab);
        a.slide = c.pages.pos(a.tab);
        a.motion.focus = Some(1);
        a.refresh = 0.;
        a.motion.pause_switch = false;
    }
    if old.toast != c.toast && a.notice() {
        a.toast += c.seconds() - old.seconds()
    }
    if save {
        a.save_failed = c.save().is_err()
    }
    interaction::wake(a);
    gtk_widget_queue_draw(a.settings);
    gtk_widget_queue_draw(a.w)
}
fn option(x: f64, n: usize) -> usize {
    (((x - 26.) * n as f64 / 392.) as usize).min(n - 1)
}
fn offset_level(x: f64) -> i32 {
    ((x - 34.) * 120. / 376.).round().clamp(0., 120.) as i32
}
unsafe fn edit(a: &mut App, dir: i32, click: Option<f64>) {
    let old = a.cfg;
    let m = &a.menu;
    let select = |v: usize, n: usize| {
        click.map_or_else(
            || (v as i32 + dir).rem_euclid(n as i32) as usize,
            |x| option(x, n),
        )
    };
    if m.row == m.end() {
        if dir != 0 {
            return;
        }
        a.cfg = Default::default();
        a.pinned = false
    } else {
        match (m.tab, m.row) {
            (_, 0) => {
                a.menu.tab = click.map_or_else(
                    || (m.tab as i32 + dir).rem_euclid(4) as usize,
                    |x| ((x - 22.) / 100.).clamp(0., 3.) as usize,
                );
                gtk_widget_queue_draw(a.settings);
                return;
            }
            (0, 1) => a.cfg.glass = select(old.glass as usize, 2) == 1,
            (0, 2) => {
                a.cfg.opacity = click.map_or_else(
                    || (old.opacity as i32 + 5 * dir).clamp(10, 100) as u8,
                    level,
                );
                a.cfg.glass = true
            }
            (0, 3) => a.cfg.size = select(old.size, 3),
            (1, 1) => a.cfg.hide = select(old.hide, 4),
            (1, 2) => a.cfg.toast = select(old.toast, 3),
            (2, 1) => a.cfg.align = select(old.align, 3),
            (2, 2) => {
                a.cfg.offset = click.map_or_else(|| (old.offset + dir).clamp(0, 120), offset_level)
            }
            (3, r) => {
                let enabled = old.pages.0[r - 1];
                if dir == 0 || (dir > 0) != enabled {
                    a.cfg.pages.toggle(r - 1)
                }
            }
            _ => return,
        }
    }
    apply(a, old, !a.setting_drag)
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
    if b == 1 && (16. ..428.).contains(&x) {
        let a = &mut *(d as *mut App);
        for r in 0..=a.menu.end() {
            let (top, h) = a.menu.bounds(r);
            if (top..top + h).contains(&y) {
                if a.menu.tab == 0 && r == 1 && hit(x, y).is_none() {
                    break;
                }
                a.menu.row = r;
                a.setting_drag = matches!((a.menu.tab, r), (0, 2) | (2, 2));
                edit(a, 0, Some(x));
                break;
            }
        }
    }
    1
}
fn level(x: f64) -> u8 {
    (10. + 90. * (x - 34.) / 376.).round().clamp(10., 100.) as u8
}
unsafe extern "C" fn drag(_: P, e: P, d: P) -> i32 {
    let a = &mut *(d as *mut App);
    if a.setting_drag {
        let (mut x, mut y) = (0., 0.);
        gdk_event_get_coords(e, &mut x, &mut y);
        edit(a, 0, Some(x));
    }
    1
}
unsafe extern "C" fn release(w: P, e: P, d: P) -> i32 {
    drag(w, e, d);
    let a = &mut *(d as *mut App);
    if a.setting_drag {
        a.setting_drag = false;
        apply(a, a.cfg, true);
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
    if a.setting_drag {
        a.setting_drag = false;
        apply(a, a.cfg, true);
    }
    a.settings_open = false;
    a.motion.focus = None;
    a.hide_at = a.now() + a.cfg.delay();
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
    let a = &mut *(d as *mut App);
    if k == 0xff1b {
        return close(w, e, d);
    }
    if a.setting_drag {
        return 1;
    }
    match k {
        0xff52 | 0xff54 | 0xff09 | 0xfe20 => {
            let n = a.menu.end() + 1;
            a.menu.row = (a.menu.row
                + if matches!(k, 0xff52 | 0xfe20) {
                    n - 1
                } else {
                    1
                })
                % n;
            gtk_widget_queue_draw(w)
        }
        0xff51 | 0xff53 => edit(a, if k == 0xff53 { 1 } else { -1 }, None),
        0xff0d | 0x20 => {
            if a.menu.row == 0 {
                a.menu.row = 1;
                gtk_widget_queue_draw(w)
            } else if a.menu.row == a.menu.end() || a.menu.tab == 3 {
                edit(a, 0, None)
            } else {
                edit(a, 1, None)
            }
        }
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
        gtk_widget_set_size_request(w, 444, 444);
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
    a.menu.row = 0;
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
