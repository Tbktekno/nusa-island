mod native;
mod services;
use native::*;
use services::*;
use std::{
    ffi::CString,
    ptr::null_mut,
    sync::mpsc::{channel, Receiver, Sender},
    time::Instant,
};
type Color = (f64, f64, f64);
const WHITE: Color = (0.97, 0.98, 1.);
const MUTED: Color = (0.69, 0.72, 0.78);
const DARK: Color = (0.045, 0.052, 0.072);
fn accent(name: &str) -> Color {
    let s = name.to_lowercase();
    for (key, color) in [
        ("spotify", (0.27, 0.93, 0.54)),
        ("firefox", (1., 0.56, 0.29)),
        ("vlc", (1., 0.69, 0.31)),
        ("telegram", (0.31, 0.76, 1.)),
        ("discord", (0.58, 0.59, 1.)),
        ("chrome", (1., 0.83, 0.34)),
        ("youtube", (1., 0.4, 0.45)),
    ] {
        if s.contains(key) {
            return color;
        }
    }
    (0.47, 0.91, 0.84)
}
struct App {
    w: P,
    tx: Sender<Event>,
    rx: Receiver<Event>,
    m: Media,
    notes: Vec<(String, String)>,
    open: bool,
    quiet: bool,
    offline: bool,
    page: usize,
    progress: f64,
    color: Color,
    start: Instant,
    last: Instant,
    toast: f64,
    error: f64,
    spotify_error: f64,
    launch_until: f64,
    shape: i32,
    region: P,
    origin: (i32, i32),
    shown: f64,
    hide_at: f64,
    buttons: P,

    tab: usize,
    slide: f64,
    drag: Option<(f64, f64, f64)>,
    scroll: f64,
    until: f64,
}
impl App {
    fn now(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }
    fn ease(&self) -> f64 {
        let p = self.progress;
        p * p * (3. - 2. * p)
    }
    fn bounds(&self) -> (f64, f64) {
        (244. + 246. * self.ease(), 48. + 120. * self.ease())
    }
    fn notice(&self) -> bool {
        self.now() < self.toast && !self.notes.is_empty() && !self.quiet
    }
}
unsafe fn ink(c: P, k: Color, a: f64) {
    cairo_set_source_rgba(c, k.0, k.1, k.2, a)
}
unsafe fn path(c: P, x: f64, y: f64, w: f64, h: f64, r: f64) {
    cairo_new_path(c);
    let q = std::f64::consts::FRAC_PI_2;
    for (i, (a, b)) in [
        (x + w - r, y + r),
        (x + w - r, y + h - r),
        (x + r, y + h - r),
        (x + r, y + r),
    ]
    .into_iter()
    .enumerate()
    {
        cairo_arc(c, a, b, r, (i as f64 - 1.) * q, i as f64 * q)
    }
    cairo_close_path(c)
}
unsafe fn pill(c: P, x: f64, y: f64, w: f64, h: f64, r: f64, k: Color, a: f64) {
    ink(c, k, a);
    path(c, x, y, w, h, r);
    cairo_fill(c)
}
unsafe fn label(c: P, x: f64, y: f64, width: i32, s: &str, font: &str, k: Color, center: bool) {
    let l = pango_cairo_create_layout(c);
    let f = pango_font_description_from_string(CString::new(font).unwrap().as_ptr());
    pango_layout_set_font_description(l, f);
    pango_layout_set_text(l, s.as_ptr().cast(), s.len() as i32);
    pango_layout_set_width(l, width * 1024);
    pango_layout_set_ellipsize(l, 3);
    pango_layout_set_alignment(l, center as i32);
    ink(c, k, 1.);
    cairo_move_to(c, x, y);
    pango_cairo_show_layout(c, l);
    pango_font_description_free(f);
    g_object_unref(l)
}
unsafe fn wave(c: P, a: &App, x: f64, y: f64, scale: f64, k: Color) {
    for i in 0..7 {
        let t = i as f64;
        let h = scale
            * (5.
                + (if a.m.playing {
                    (a.now() * 6. + t * 1.3).sin().abs()
                } else {
                    [0.1, 0.5, 0.9, 0.35, 0.75, 0.4, 0.1][i]
                }) * 18.);
        pill(
            c,
            x + t * 4. * scale,
            y - h / 2.,
            2.4 * scale,
            h,
            1.2 * scale,
            k,
            1.,
        )
    }
}
fn mix(a: Color, b: Color, t: f64) -> Color {
    let u = 1. - t;
    (a.0 * u + b.0 * t, a.1 * u + b.1 * t, a.2 * u + b.2 * t)
}
fn theme(media: Color, t: f64) -> (Color, Color) {
    (
        mix(mix(DARK, media, 0.115), (0.14, 0.14, 0.14), t),
        mix(media, (0.83, 0.83, 0.83), t),
    )
}
unsafe extern "C" fn draw(_: P, c: P, data: P) -> i32 {
    let a = &*(data as *const App);
    let (background, k) = theme(a.color, a.slide * a.ease() + default_tab(a.m.playing, a.notice()) as f64 * (1. - a.ease()));
    let m = &a.m;
    cairo_save(c);
    cairo_set_operator(c, 0);
    cairo_paint(c);
    cairo_set_operator(c, 2);

    cairo_translate(c, 0., offset(a));
    outline(c, a);
    cairo_clip(c);
    ink(c, background, 1.);
    cairo_paint(c);
    macro_rules! txt {
        ($x:expr,$y:expr,$w:expr,$s:expr,$font:expr,$color:expr) => {
            label(
                c,
                $x as f64,
                $y as f64,
                $w,
                $s,
                concat!("Sans ", $font, "px"),
                $color,
                false,
            )
        };
    }
    macro_rules! btn {
        ($x:expr,$y:expr,$w:expr,$s:expr,$color:expr) => {
            label(
                c,
                $x as f64,
                $y as f64,
                $w,
                $s,
                "Sans Bold 14px",
                $color,
                true,
            )
        };
    }
    if a.progress < 1. {
        cairo_push_group(c);

        cairo_save(c);
        cairo_translate(c, 65., 0.);

        if a.notice() {
            txt!(98, 15, 144, &a.notes[0].1, "Bold 13", WHITE);
        } else if m.playing {
            wave(c, a, 95., 24., 0.85, k);
            let title = if m.title.is_empty() { "Memutar" } else { &m.title };
            txt!(129, 15, 109, title, "Bold 13", WHITE);
        } else if let Some(level) = m.battery {
            pill(c, 101., 17., 27., 14., 4., WHITE, 0.9);
            pill(c, 102.5, 18.5, 24., 11., 2.5, background, 1.);
            pill(c, 129., 21., 2., 6., 1., WHITE, 0.8);
            let width = 21. * f64::from(level) / 100.;
            if width > 0. {
                let color = if level <= 20 { (1., 0.45, 0.4) } else { WHITE };
                pill(c, 104., 20., width, 8., width.min(4.) / 2., color, 1.);
            }
            txt!(140, 15, 72, &format!("{level}%"), "Bold 13", WHITE);
        } else {
            txt!(98, 15, 140, &format!("{} notifikasi", a.notes.len()), "Bold 13", WHITE);
        }
        if !a.notes.is_empty() {
            pill(c, 243., 21., 6., 6., 3., k, 1.)
        }
        btn!(254, 15, 56, &m.clock, (1., 1., 1.));

        cairo_restore(c);
        cairo_pop_group_to_source(c);
        cairo_paint_with_alpha(c, (1. - a.ease() * 2.).max(0.))
    }
    if a.progress > 0. {
        cairo_push_group(c);
        cairo_save(c);
        cairo_translate(c, 265. - 300. * SCALE, 0.);
        cairo_scale(c, SCALE, SCALE);

        txt!(46, 10, 76, &m.clock, "Bold 20", WHITE);
        txt!(125, 15, 132, &m.date, "13", MUTED);
        btn!(466, 13, 42, "⌃", WHITE);
        btn!(512, 13, 42, "×", MUTED);
        cairo_save(c);
        cairo_translate(c, -560. * a.slide, 0.);
        pill(c, 40., 44., 520., 67., 20., k, 0.105);
        pill(c, 50., 53., 49., 49., 14., k, 1.);
        wave(c, a, 59., 77., 1.16, DARK);
        let name = m.id.split('.').next().unwrap_or("");
        txt!(
            112,
            53,
            420,
            if m.title.is_empty() {
                "Belum ada lagu"
            } else {
                &m.title
            },
            "Bold 18",
            WHITE
        );
        let sub = if a.spotify_error > a.now() {
            "Spotify gagal dibuka. Periksa instalasinya.".into()
        } else if a.launch_until > a.now() && !m.playing {
            "Membuka Spotify…".into()
        } else if a.error > a.now() {
            "Periksa pemutar atau audio".into()
        } else if !m.playing {
            if m.artist.is_empty() {
                "Klik untuk membuka Spotify".into()
            } else {
                format!("{}  ·  Klik untuk membuka Spotify", m.artist)
            }
        } else if m.artist.is_empty() {
            name.to_uppercase()
        } else {
            format!("{}   ·   {}", name.to_uppercase(), m.artist)
        };
        txt!(112, 82, 420, &sub, "Medium 13", k);
        cairo_save(c);
        cairo_translate(c, 53., -28.);
        pill(c, 14., 146., 176., 46., 23., WHITE, 0.06);
        pill(c, 79., 146., 46., 46., 23., k, 1.);
        for (x, dir, col) in [(46., -1., WHITE), (102., 1., DARK), (158., 1., WHITE)] {
            if x == 102. && m.playing {
                for dx in [-6., 2.] {
                    pill(c, x + dx, 161., 4., 16., 1., col, 1.)
                }
            } else {
                let mid = if x == 102. { x + 1. } else { x - dir * 2. };
                ink(c, col, 1.);
                cairo_move_to(c, mid - 6. * dir, 161.);
                cairo_line_to(c, mid + 7. * dir, 169.);
                cairo_line_to(c, mid - 6. * dir, 177.);
                cairo_fill(c);
                if x != 102. {
                    pill(c, x + dir * 7. - 1.5, 161., 3., 16., 1., col, 1.)
                }
            }
        }

        cairo_restore(c);
        cairo_save(c);
        cairo_translate(c, 137., -28.);
        pill(c, 203., 146., 183., 46., 23., WHITE, 0.055);
        btn!(205, 160, 47, "−", WHITE);
        btn!(252, 160, 85, &m.volume, k);
        btn!(337, 160, 47, "+", WHITE);

        cairo_restore(c);
        cairo_translate(c, 560., 0.);
        pill(c, 40., 44., 520., 67., 20., k, 0.105);
        if let Some((app, msg)) = a.notes.get(a.page) {
            txt!(58, 53, 368, app, "Medium 13", k);
            txt!(58, 75, 444, msg, "Bold 16", WHITE);
            btn!(504, 67, 44, "›", k);
        } else {
            txt!(
                58,
                67,
                480,
                if a.offline {
                    "Akses D-Bus tidak tersedia"
                } else if a.quiet {
                    "Penerimaan dijeda"
                } else {
                    "Belum ada notifikasi baru"
                },
                "14",
                MUTED
            )
        }
        txt!(
            48,
            132,
            192,
            &format!("Notifikasi  ·  {}", a.notes.len()),
            "Bold 14",
            WHITE
        );
        for (x, t) in [
            (245., if a.quiet { "Lanjut" } else { "Jeda" }),
            (341., "Hapus"),
            (437., "Semua"),
        ] {
            pill(c, x, 122., 90., 38., 19., WHITE, 0.065);
            btn!(x, 132, 90, t, if x == 245. { k } else { WHITE });
        }
        cairo_restore(c);
        for i in 0..2 {
            let f = 1. - (a.slide - i as f64).abs();
            let width = 6. + 12. * f;
            pill(
                c,
                286. + 28. * i as f64 - width / 2.,
                174.,
                width,
                6.,
                3.,
                if f > 0.5 { k } else { MUTED },
                0.45 + 0.55 * f,
            );
        }
        cairo_restore(c);
        cairo_pop_group_to_source(c);
        cairo_paint_with_alpha(c, a.ease())
    }
    cairo_restore(c);
    1
}

unsafe extern "C" fn press(_: P, e: P, d: P) -> i32 {
    let a = &mut *(d as *mut App);
    let (mut x, mut y, mut b) = (0., 0., 0);
    gdk_event_get_coords(e, &mut x, &mut y);
    gdk_event_get_button(e, &mut b);
    if b == 1 {
        a.drag = Some((x, y, a.slide));
    }
    1
}
unsafe extern "C" fn motion(_: P, e: P, d: P) -> i32 {
    let a = &mut *(d as *mut App);
    if let Some((sx, _, base)) = a.drag {
        let (mut x, mut y) = (0., 0.);
        gdk_event_get_coords(e, &mut x, &mut y);
        if a.open {
            a.slide = (base + (sx - x) / (560. * SCALE)).clamp(0., 1.);
            gtk_widget_queue_draw(a.w);
        }
    }
    1
}
unsafe extern "C" fn scroll(_: P, e: P, d: P) -> i32 {
    let a = &mut *(d as *mut App);
    if !a.open || a.now() < a.until {
        return 0;
    }
    let (mut dx, mut dy, mut dir) = (0., 0., 0);
    if gdk_event_get_scroll_deltas(e, &mut dx, &mut dy) != 0 {
        a.scroll += if dx.abs() > dy.abs() { dx } else { dy };
    } else if gdk_event_get_scroll_direction(e, &mut dir) != 0 {
        a.scroll = if dir == 1 || dir == 3 { 1. } else { -1. };
    }
    if a.scroll.abs() >= 0.55 {
        a.tab = (a.scroll > 0.) as usize;
        a.scroll = 0.;
        a.until = a.now() + 0.32;
    }
    1
}
const SCALE: f64 = 0.875;
fn layout_point(open: bool, x: f64, y: f64) -> (f64, f64) {
    if open {
        (300. + (x - 265.) / SCALE, y / SCALE)
    } else {
        (x + 35., y)
    }
}
fn default_tab(playing: bool, notice: bool) -> usize {
    (!playing || notice) as usize
}
fn spotify_hit(open: bool, playing: bool, _notice: bool, tab: usize, x: f64, y: f64) -> bool {
    open && !playing && tab == 0 && (40. ..560.).contains(&x) && (44. ..111.).contains(&y)
}
unsafe extern "C" fn click(_: P, e: P, d: P) -> i32 {
    let a = &mut *(d as *mut App);
    let (mut x, mut y, mut b) = (0., 0., 0);
    gdk_event_get_coords(e, &mut x, &mut y);
    gdk_event_get_button(e, &mut b);
    if b != 1 {
        return 0;
    }

    let Some((sx, sy, _)) = a.drag.take() else {
        return 0;
    };
    if a.open && (sx - x).abs() > 40. {
        a.tab = (sx > x) as usize;
        return 1;
    }
    if (sy - y).abs() > 10. || (sx - x).abs() > 10. {
        return 1;
    }
    let (x, y) = layout_point(a.open, x, y);
    if spotify_hit(a.open, a.m.playing, a.notice(), a.tab, x, y) && (!a.open || a.slide < 0.02) {
        if a.now() >= a.launch_until {
            a.launch_until = a.now() + 2.;
            a.spotify_error = 0.;
            launch_spotify(a.tx.clone());
            gtk_widget_queue_draw(a.w);
        }
        return 1;
    }
    if !a.open {
        a.open = true;
        a.buttons = watch_buttons();

        a.tab = default_tab(a.m.playing, a.notice());
        a.slide = a.tab as f64;
        a.toast = 0.;
        return 1;
    }

    if y < 43. {
        if x > 510. {
            gtk_main_quit()
        } else {
            collapse(a)
        }
    } else if y >= 165. {
        if (261. ..339.).contains(&x) {
            a.tab = (x >= 300.) as usize;
        }
    } else if a.tab == 0
        && (118. ..164.).contains(&y)
        && ((67. ..243.).contains(&x) || (340. ..523.).contains(&x))
    {
        let x = if x < 250. { x - 53. } else { x - 137. };
        if x < 190. {
            if a.m.id.is_empty() {
                a.error = a.now() + 3.
            } else {
                action(
                    a.tx.clone(),
                    "playerctl",
                    vec![
                        "-p".into(),
                        a.m.id.clone(),
                        if x < 76. {
                            "previous"
                        } else if x < 129. {
                            "play-pause"
                        } else {
                            "next"
                        }
                        .into(),
                    ],
                )
            }
        } else if x >= 203. {
            let (cmd, val) = if x < 252. {
                ("volume", "-5%")
            } else if x < 337. {
                ("mute", "toggle")
            } else {
                ("volume", "+5%")
            };
            action(
                a.tx.clone(),
                "pactl",
                vec![
                    format!("set-sink-{cmd}"),
                    "@DEFAULT_SINK@".into(),
                    val.into(),
                ],
            );
        }
    } else if a.tab == 1 && (122. ..160.).contains(&y) {
        if (437. ..527.).contains(&x) {
            a.notes.clear();
            a.page = 0
        } else if (341. ..431.).contains(&x) && !a.notes.is_empty() {
            a.notes.remove(a.page);
            a.page = 0
        } else if (245. ..335.).contains(&x) {
            a.quiet = !a.quiet
        }
    } else if a.tab == 1 && (44. ..111.).contains(&y) && !a.notes.is_empty() {
        a.page = (a.page + 1) % a.notes.len()
    }
    gtk_widget_queue_draw(a.w);
    1
}

// Only subscribe to XI_RawButtonPress while expanded. No pointer grab.
unsafe fn watch_buttons() -> P {
    let d = XOpenDisplay(null_mut());
    if d.is_null() {
        return d;
    }
    let (mut major, mut minor) = (2, 1);
    let mut bits = [0u8, 128, 0]; // event 15
    let mut mask = Mask {
        device: 1,
        len: 3,
        bits: bits.as_mut_ptr(),
    };
    if XIQueryVersion(d, &mut major, &mut minor) != 0
        || XISelectEvents(d, XDefaultRootWindow(d), &mut mask, 1) != 0
    {
        XCloseDisplay(d);
        return null_mut();
    }
    XFlush(d);
    d
}
unsafe fn collapse(a: &mut App) {
    a.open = false;
    a.drag = None;
    if !a.buttons.is_null() {
        XCloseDisplay(a.buttons);
        a.buttons = null_mut();
    }
}
unsafe fn outside(a: &App) -> bool {
    let mut event = [0usize; 24];
    while !a.buttons.is_null() && XPending(a.buttons) > 0 {
        XNextEvent(a.buttons, event.as_mut_ptr());
        if event[0] as i32 == 35 {
            let seat = gdk_display_get_default_seat(gdk_display_get_default());
            let under = gdk_device_get_window_at_position(
                gdk_seat_get_pointer(seat),
                null_mut(),
                null_mut(),
            );
            if under != gtk_widget_get_window(a.w) {
                return true;
            }
        }
    }
    false
}
unsafe fn outline(c: P, a: &App) {
    let (w, h) = a.bounds();
    let x = 265. - w / 2.;
    let r = 24. + 4. * a.ease();
    let q = std::f64::consts::FRAC_PI_2;
    cairo_new_path(c);
    cairo_move_to(c, x - 20., 0.);
    cairo_line_to(c, x + w + 20., 0.);
    cairo_arc_negative(c, x + w + 20., 20., 20., -q, -2. * q);
    cairo_arc(c, x + w - r, h - r, r, 0., q);
    cairo_arc(c, x + r, h - r, r, q, 2. * q);
    cairo_arc_negative(c, x - 20., 20., 20., 0., -q);
    cairo_close_path(c);
}

const AUTO_HIDE_DELAY: f64 = 1.0;
fn offset(a: &App) -> f64 {
    let t = a.shown;
    -a.bounds().1 * (1. - t * t * (3. - 2. * t))
}
fn hot(x: i32, y: i32) -> bool {
    (123..407).contains(&x) && (0..3).contains(&y)
}
unsafe fn update_visibility(a: &mut App, dt: f64) -> bool {
    let seat = gdk_display_get_default_seat(gdk_display_get_default());
    let (mut x, mut y) = (0, 0);
    gdk_device_get_position(gdk_seat_get_pointer(seat), null_mut(), &mut x, &mut y);
    x -= a.origin.0;
    y -= a.origin.1;
    let now = a.now();
    if hot(x, y) || a.drag.is_some() || cairo_region_contains_point(a.region, x, y) != 0 {
        a.hide_at = now + AUTO_HIDE_DELAY;
    }
    let visible = now < a.hide_at || a.notice();
    if !visible && a.open {
        collapse(a);
    }
    let old = a.shown;
    a.shown = (old + if visible { dt / 0.30 } else { -dt / 0.30 }).clamp(0., 1.);
    old != a.shown
}
unsafe fn shape(a: &mut App) {
    let s = cairo_image_surface_create(0, 530, 168);
    let c = cairo_create(s);
    cairo_translate(c, 0., offset(a));
    outline(c, a);
    cairo_fill(c);
    let region = gdk_cairo_region_create_from_surface(s);
    cairo_destroy(c);
    cairo_surface_destroy(s);
    gtk_widget_input_shape_combine_region(a.w, region);
    if gdk_screen_is_composited(gtk_widget_get_screen(a.w)) == 0 {
        gtk_widget_shape_combine_region(a.w, region)
    }
    if !a.region.is_null() {
        cairo_region_destroy(a.region)
    }
    a.region = region;
}
unsafe extern "C" fn tick(d: P) -> i32 {
    let a = &mut *(d as *mut App);
    let dt = a.last.elapsed().as_secs_f64();
    a.last = Instant::now();
    if a.open && outside(a) {
        collapse(a);
    }
    let mut dirty = a.m.playing && a.shown > 0.;

    if a.drag.is_none() && a.slide != a.tab as f64 {
        let delta = a.tab as f64 - a.slide;
        a.slide += if delta.abs() < 0.001 {
            delta
        } else {
            delta * (1. - (-19. * dt).exp())
        };
        dirty = true;
    }
    while let Ok(ev) = a.rx.try_recv() {
        dirty = true;
        match ev {
            Event::Status(m) => {
                if a.open && m.playing != a.m.playing && a.drag.is_none() {
                    a.tab = default_tab(m.playing, a.notice());
                }
                a.m = m;
            }
            Event::Offline => a.offline = true,
            Event::SpotifyFailed => {
                a.launch_until = 0.;
                a.spotify_error = a.now() + 4.;
            }
            Event::Error => a.error = a.now() + 3.,
            Event::Notice(app, s) => {
                if !a.quiet {
                    a.notes.insert(0, (app, s));
                    a.notes.truncate(20);
                    a.page = 0;
                    a.toast = a.now() + 4.
                }
            }
        }
    }
    let moving = update_visibility(a, dt);
    let target = accent(if !a.open && a.notice() {
        &a.notes[0].0
    } else {
        &a.m.id
    });
    let blend = |v: f64, t: f64| v + (t - v) * (dt * 10.).min(1.);
    let k = a.color;
    a.color = (
        blend(k.0, target.0),
        blend(k.1, target.1),
        blend(k.2, target.2),
    );
    dirty |= (k.0 - target.0).abs() + (k.1 - target.1).abs() + (k.2 - target.2).abs() > 0.002;
    a.progress = (a.progress + if a.open { dt / 0.32 } else { -dt / 0.26 }).clamp(0., 1.);
    let p = (a.progress * 1000.) as i32;
    if moving || p != a.shape {
        shape(a);
        a.shape = p;
        dirty = true
    }
    if dirty {
        gtk_widget_queue_draw(a.w)
    }
    1
}
fn main() {
    unsafe {
        let (tx, rx) = channel();
        let now = Instant::now();
        let mut app = Box::new(App {
            w: null_mut(),
            tx,
            rx,
            m: Media::default(),
            notes: vec![],
            open: false,
            quiet: false,
            offline: false,
            page: 0,
            progress: 0.,
            color: accent(""),
            start: now,
            last: now,
            toast: 0.,
            error: 0.,
            spotify_error: 0.,
            launch_until: 0.,
            shape: -1,
            region: null_mut(),
            origin: (0, 0),
            shown: 1.,
            hide_at: AUTO_HIDE_DELAY,
            buttons: null_mut(),

            tab: 0,
            slide: 0.,
            drag: None,
            scroll: 0.,
            until: 0.,
        });
        let d = (&mut *app as *mut App).cast();
        if std::env::args().any(|s| s == "--preview") {
            app.m = Media {
                battery: Some(82),
                id: "spotify".into(),
                title: "Langit Senja".into(),
                artist: "Aruna".into(),
                playing: false,
                volume: "65%".into(),
                clock: "17:42".into(),
                date: "12 Mei 2026".into(),
            };
            app.notes
                .push(("Telegram".into(), "Rapat dimulai 10 menit lagi".into()));
            app.color = accent("spotify");

            for (p, file) in [(0., "mini.png"), (1., "panel.png"), (1., "notifikasi.png")] {
                app.slide = if file == "notifikasi.png" { 1. } else { 0. };
                app.progress = p;
                let s = cairo_image_surface_create(0, 530, app.bounds().1 as i32);
                let c = cairo_create(s);
                draw(null_mut(), c, d);
                assert_eq!(
                    cairo_surface_write_to_png(s, CString::new(file).unwrap().as_ptr()),
                    0
                );
                cairo_destroy(c);
                cairo_surface_destroy(s)
            }
            return;
        }
        std::env::set_var("GDK_BACKEND", "x11");
        gtk_init(null_mut(), null_mut());
        let w = gtk_window_new(0);
        app.w = w;
        let screen = gtk_widget_get_screen(w);
        let visual = gdk_screen_get_rgba_visual(screen);
        if !visual.is_null() {
            gtk_widget_set_visual(w, visual)
        }
        gtk_window_set_decorated(w, 0);
        gtk_window_set_keep_above(w, 1);
        gtk_window_set_skip_taskbar_hint(w, 1);
        gtk_window_set_skip_pager_hint(w, 1);
        gtk_window_set_accept_focus(w, 0);
        gtk_window_stick(w);
        gtk_widget_set_app_paintable(w, 1);
        gtk_widget_set_size_request(w, 530, 168);
        let mut area = Rect::default();
        gdk_screen_get_monitor_geometry(
            screen,
            gdk_screen_get_primary_monitor(screen).max(0),
            &mut area,
        );
        app.origin = (area.x + area.w / 2 - 265, area.y);
        gtk_window_move(w, area.x + area.w / 2 - 265, area.y);

        gtk_widget_add_events(w, (1 << 8) | (1 << 9) | (1 << 2) | (1 << 21) | (1 << 23));
        for (name, cb) in [
            (c"button-press-event", press as P),
            (c"motion-notify-event", motion as P),
            (c"scroll-event", scroll as P),
        ] {
            g_signal_connect_data(w, name.as_ptr(), cb, d, null_mut(), 0);
        }
        g_signal_connect_data(w, c"draw".as_ptr(), draw as P, d, null_mut(), 0);
        g_signal_connect_data(
            w,
            c"button-release-event".as_ptr(),
            click as P,
            d,
            null_mut(),
            0,
        );
        g_signal_connect_data(
            w,
            c"destroy".as_ptr(),
            gtk_main_quit as P,
            null_mut(),
            null_mut(),
            0,
        );
        let monitor = start(app.tx.clone());
        gtk_widget_show(w);
        shape(&mut app);
        g_timeout_add(16, tick, d);
        gtk_main();
        cairo_region_destroy(app.region);
        collapse(&mut app);
        if let Some(mut child) = monitor {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn player_colors() {
        assert_eq!(accent("Spotify.instance"), accent("spotify"));
        assert_ne!(accent("spotify"), accent("vlc"))
    }
    #[test]
    fn fallback() {
        assert_eq!(accent(""), accent("unknown"))
    }
}
#[test]
fn swipe_palette() {
    let green = accent("spotify");
    let (music, _) = theme(green, 0.);
    let (notes, _) = theme(green, 1.);
    assert!(music.1 > music.2 && notes.2 == notes.1 && notes.1 == notes.0);
    assert_eq!(theme(green, 0.5).0, mix(music, notes, 0.5));
    assert_eq!(theme(green, 1.), theme(accent("vlc"), 1.));
}

#[test]
fn only_island_top_wakes_panel() {
    assert!(hot(300, 0) && hot(123, 2));
    assert!(!hot(122, 0) && !hot(407, 0) && !hot(300, 3) && !hot(300, -1));
}

#[test]
fn spotify_click_targets() {
    assert!(!spotify_hit(false, false, false, 0, 280., 24.));
    assert!(spotify_hit(true, false, false, 0, 270., 75.));
    assert!(!spotify_hit(true, true, false, 0, 270., 75.));
    assert!(!spotify_hit(false, false, true, 0, 280., 24.));
    assert!(!spotify_hit(true, false, false, 1, 270., 75.));
    assert!(!spotify_hit(true, false, false, 0, 155., 142.));
}
#[test]
fn scaled_targets() {
    assert_eq!(layout_point(true, 265., 84.), (300., 96.));
    assert_eq!(layout_point(false, 265., 24.), (300., 24.));
    let (x, y) = layout_point(true, 190., 65.);
    assert!(spotify_hit(true, false, false, 0, x, y));
}

#[test]
fn idle_opens_notifications() {
    assert_eq!(default_tab(false, false), 1);
    assert_eq!(default_tab(true, false), 0);
    assert_eq!(default_tab(true, true), 1);
}
