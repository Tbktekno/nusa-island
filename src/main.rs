mod blur;
mod brightness;
mod config;
mod history;
mod icons;
mod interaction;
mod layout;
mod media;
mod notifications;
mod pages;
mod settings;
mod weather;
use icons::{icon, Glyph};
mod controls;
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
#[path = "theme.rs"]
mod visual;
use visual::{DARK, MUTED, WHITE};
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
    weather: weather::Weather,
    settings: P,
    settings_open: bool,
    cfg: config::Config,
    size: layout::Size,
    menu: settings::Menu,
    setting_drag: bool,
    style: visual::Style,
    backdrop: blur::Backdrop,

    glass_amount: f64,
    transparent: bool,
    save_failed: bool,
    stats: controls::Stats,
    core_page: usize,
    gauges: controls::Gauges,
    worker: Sender<usize>,
    light_worker: Sender<(u64, Option<u8>)>,
    light: brightness::Slider,
    busy: bool,
    refresh: f64,
    control_until: f64,
    pinned: bool,
    w: P,
    tx: Sender<Event>,
    rx: Receiver<Event>,
    m: Media,
    notes: Vec<notifications::Note>,
    inbox: notifications::Inbox,
    cover: Option<media::Cover>,
    select: Sender<String>,
    seeking: Option<f64>,
    history: history::History,
    open: bool,
    quiet: bool,
    offline: bool,
    page: usize,
    progress: f64,
    color: Color,
    start: Instant,
    angle: f64,
    motion: interaction::Motion,
    pipe: std::os::unix::net::UnixStream,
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
    adjusting: Option<(bool, u8)>,
    drag: Option<(f64, f64, f64)>,
}
impl App {
    fn now(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }
    fn ease(&self) -> f64 {
        let p = self.progress;
        p * p * (3. - 2. * p)
    }
    // Anchor the capsule and its outer curves to the same edge as the expanded panel.
    fn shift(&self) -> f64 {
        (self.cfg.align as f64 - 1.) * (490. - self.bounds().0) / 2.
    }
    fn bounds(&self) -> (f64, f64) {
        {
            let pulse = self.motion.pulse * (1. - self.ease());
            (
                244. + 246. * self.ease() + 32. * pulse,
                48. + 120. * self.ease() + 6. * pulse,
            )
        }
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
    let k = if s == "—" {
        mix(DARK, MUTED, 0.78)
    } else {
        k
    };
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
    let palettes = [
        (mix(DARK, media, 0.055), media),
        ((0.1, 0.1, 0.1), (0.83, 0.83, 0.83)),
        ((0.068, 0.087, 0.11), (0.38, 0.76, 1.)),
        ((0.104, 0.091, 0.078), (1., 0.69, 0.38)),
        ((0.083, 0.077, 0.105), (0.77, 0.67, 1.)),
        ((0.048, 0.095, 0.15), (0.38, 0.81, 1.)),
    ];
    let i = (t as usize).min(4);
    let f = (t - i as f64).clamp(0., 1.);
    (
        mix(palettes[i].0, palettes[i + 1].0, f),
        mix(palettes[i].1, palettes[i + 1].1, f),
    )
}
unsafe extern "C" fn draw(_: P, c: P, data: P) -> i32 {
    let a = &*(data as *const App);
    let compact = theme(a.color, default_tab(a.m.playing, a.notice()) as f64);
    let pages = a.cfg.pages;
    let expanded = pages.palette(a.color, a.slide);
    let (background, k) = (
        mix(compact.0, expanded.0, a.ease()),
        mix(compact.1, expanded.1, a.ease()),
    );
    let k = mix(k, WHITE, 0.16 * visual::contrast(a));
    let m = &a.m;
    cairo_save(c);
    cairo_set_operator(c, 0);
    cairo_paint(c);
    cairo_set_operator(c, 2);

    cairo_scale(c, a.size.x(), a.size.y());
    cairo_translate(c, a.shift(), offset(a));
    outline(c, a);
    cairo_clip(c);
    cairo_push_group(c);
    settings::surface(c, a, background, k);
    if a.motion.hover > 0. {
        outline(c, a);
        ink(c, k, 0.5 * a.motion.hover);
        cairo_set_line_width(c, 3.);
        cairo_stroke(c);
    }
    let shadow = a.glass_amount * a.style.glass * visual::low(a.cfg.opacity);
    if shadow > 0. {
        cairo_push_group(c)
    }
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
                visual::BUTTON,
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
            cairo_push_group(c);
            txt!(98, 15, 144, &a.notes[0].title, "Semi-Bold 13", WHITE);
            cairo_pop_group_to_source(c);
            cairo_paint_with_alpha(c, toast_alpha(a));
        } else if m.playing {
            wave(c, a, 95., 24., 0.85, k);
            let title = if m.title.is_empty() {
                "Memutar"
            } else {
                &m.title
            };
            txt!(129, 15, 109, title, "Semi-Bold 13", WHITE);
        } else if let Some((level, plugged)) = m.battery {
            if plugged {
                let green = (0.22, 0.92, 0.49);
                cairo_save(c);
                cairo_set_line_width(c, 2.5);
                cairo_set_line_cap(c, 1);
                for (fraction, opacity) in [(1., 0.18), (level as f64 / 100., 1.)] {
                    if fraction == 0. {
                        continue;
                    }
                    let start = -std::f64::consts::FRAC_PI_2;
                    ink(c, green, opacity);
                    cairo_new_path(c);
                    cairo_arc(
                        c,
                        111.,
                        24.,
                        17.,
                        start,
                        start + std::f64::consts::TAU * fraction,
                    );
                    cairo_stroke(c);
                }
                pill(c, 105., 15., 12., 19., 3., green, 1.);
                pill(c, 108.5, 12., 5., 2., 1., green, 1.);
                ink(c, background, 1.);
                cairo_move_to(c, 112.8, 17.);
                for (x, y) in [
                    (106.8, 25.5),
                    (110.5, 25.5),
                    (109.2, 32.),
                    (115.2, 23.),
                    (111.6, 23.),
                ] {
                    cairo_line_to(c, x, y);
                }
                cairo_fill(c);
                cairo_restore(c);
            } else {
                pill(c, 104., 14., 14., 22., 3.5, WHITE, 0.9);
                pill(c, 105.5, 15.5, 11., 19., 2., background, 1.);
                pill(c, 108., 11., 6., 2., 1., WHITE, 0.8);
                let height = 16. * f64::from(level) / 100.;
                if height > 0. {
                    let color = if level <= 20 { (1., 0.45, 0.4) } else { WHITE };
                    pill(
                        c,
                        107.,
                        33. - height,
                        8.,
                        height,
                        height.min(3.) / 2.,
                        color,
                        1.,
                    );
                }
            }
            txt!(
                if plugged { 135 } else { 127 },
                15,
                72,
                &format!("{level}%"),
                "Semi-Bold 13",
                WHITE
            );
        } else {
            txt!(
                98,
                15,
                140,
                &format!("{} notifikasi", a.notes.len()),
                "Semi-Bold 13",
                WHITE
            );
        }
        if !a.notes.is_empty() {
            pill(c, 243., 21., 6., 6., 3., k, 1.)
        }
        if a.pinned {
            controls::pin(c, 310., 10., k)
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

        txt!(46, 10, 76, &m.clock, "Semi-Bold 20", WHITE);
        txt!(125, 15, 132, &m.date, "13", MUTED);
        let heading = if a.error > a.now() && a.tab >= 2 {
            "Aksi gagal"
        } else {
            pages::NAMES[a.tab]
        };
        if a.tab == 0 && m.players.len() > 1 {
            pill(c, 231., 8., 138., 30., 15., k, 0.13);
            label(
                c,
                240.,
                14.,
                107,
                m.id.split('.').next().unwrap_or(""),
                visual::BUTTON,
                k,
                true,
            );
            btn!(345, 14, 18, "›", k);
        } else {
            label(c, 212., 14., 176, heading, visual::BUTTON, k, true);
        }
        settings::gear(c, 487., 23.);
        btn!(512, 13, 42, "×", MUTED);
        if pages.0[0] && a.slide < 1. {
            cairo_save(c);
            cairo_translate(c, -560. * a.slide, 0.);
            wave(c, a, 56., 77., 1.45, k);
            vinyl(c, a.angle, k);
            if let Some(art) = &a.cover {
                media::cover(c, art)
            }
            media::bar(c, a, k);
            let name = m.id.split('.').next().unwrap_or("");
            txt!(
                112,
                46,
                337,
                if m.title.is_empty() {
                    "Belum ada lagu"
                } else {
                    &m.title
                },
                "Semi-Bold 18",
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
                    "Buka Spotify".into()
                } else {
                    format!("{}  ·  Buka Spotify", m.artist)
                }
            } else if m.artist.is_empty() {
                name.to_string()
            } else {
                format!("{}   ·   {}", name.to_string(), m.artist)
            };
            txt!(112, 73, 337, &sub, "Medium 13", k);
            cairo_save(c);
            cairo_translate(c, 198., -28.);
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
            cairo_restore(c);
        }
        if pages.0[1] && (pages.pos(1) - a.slide).abs() < 1. {
            cairo_save(c);
            cairo_translate(c, 560. * (pages.pos(1) - a.slide), 0.);
            let entrance = if a.notice() {
                smooth((a.cfg.seconds() + a.now() - a.toast) / 0.22)
            } else {
                1.
            };
            cairo_save(c);
            let scale = 0.96 + 0.04 * entrance;
            cairo_translate(c, 300. * (1. - scale), 76. * (1. - scale));
            cairo_scale(c, scale, scale);
            cairo_push_group(c);
            notifications::draw(c, a, k);
            cairo_pop_group_to_source(c);
            cairo_paint_with_alpha(c, entrance);
            cairo_restore(c);
            cairo_restore(c);
        }
        for page in pages.ids().filter(|&id| id >= 2) {
            if (pages.pos(page) - a.slide).abs() < 1. {
                cairo_save(c);
                cairo_translate(c, 560. * (pages.pos(page) - a.slide), 0.);
                if page == 5 {
                    weather::paint(c, a, k)
                } else {
                    controls::paint(c, a, page, k);
                }
                cairo_restore(c);
            }
        }
        for i in 0..pages.len() {
            let f = 1. - (a.slide - i as f64).abs().min(1.);
            let width = 6. + 12. * f;
            pill(
                c,
                pages.left() + 14. + 28. * i as f64 - width / 2.,
                174.,
                width,
                6.,
                3.,
                if f > 0.5 { k } else { MUTED },
                0.45 + 0.55 * f,
            );
        }
        visual::feedback(c, a, k);
        interaction::ring(c, a, k);
        cairo_restore(c);
        cairo_pop_group_to_source(c);
        cairo_paint_with_alpha(c, a.ease())
    }
    if a.motion.countdown > 0. {
        let (w, h) = a.bounds();
        let len = (w - 60.) * a.motion.countdown;
        pill(
            c,
            265. - len / 2.,
            h - 3.,
            len,
            2.,
            1f64.min(len / 2.),
            k,
            0.85,
        );
    }
    if shadow > 0. {
        visual::paint_shadow(c, shadow)
    }
    cairo_pop_group_to_source(c);
    cairo_paint_with_alpha(c, smooth(a.shown));
    cairo_restore(c);
    1
}

unsafe extern "C" fn press(_: P, e: P, d: P) -> i32 {
    let a = &mut *(d as *mut App);
    let (mut x, mut y, mut b) = (0., 0., 0);
    gdk_event_get_coords(e, &mut x, &mut y);
    x /= a.size.x();
    y /= a.size.y();
    gdk_event_get_button(e, &mut b);
    if b == 1 {
        a.motion.focus = None;
        interaction::wake(a);
        gtk_widget_queue_draw(a.w);
        a.drag = Some((x, y, a.slide));
        if a.open && a.tab == 0 && a.slide < 0.03 && a.m.timing.is_some() {
            let (u, v) = layout_point(true, x, y);
            if (45. ..345.).contains(&u) && (96. ..118.).contains(&v) {
                a.seeking = Some(media::fraction(u));
            }
        }
        if a.open && a.tab == 4 && (a.slide - a.cfg.pages.pos(4)).abs() < 0.03 {
            let (x, y) = layout_point(true, x, y);
            if let Some(sound) = controls::slider(x, y) {
                controls::adjust(a, sound, y, false);
                gtk_widget_queue_draw(a.w);
            }
        }
    }
    1
}
unsafe extern "C" fn motion(_: P, e: P, d: P) -> i32 {
    let a = &mut *(d as *mut App);
    if let Some((sx, _, base)) = a.drag {
        let (mut x, mut y) = (0., 0.);
        gdk_event_get_coords(e, &mut x, &mut y);
        x /= a.size.x();
        y /= a.size.y();
        if a.open {
            if a.seeking.is_some() {
                a.seeking = Some(media::fraction(layout_point(true, x, y).0));
                gtk_widget_queue_draw(a.w);
                return 1;
            }
            if let Some((sound, _)) = a.adjusting {
                controls::adjust(a, sound, y / SCALE, false);
                gtk_widget_queue_draw(a.w);
                return 1;
            }
            a.slide = (base + (sx - x) / (560. * SCALE)).clamp(0., (a.cfg.pages.len() - 1) as f64);
            gtk_widget_queue_draw(a.w);
        }
    }
    1
}
unsafe extern "C" fn scroll(_: P, e: P, d: P) -> i32 {
    let a = &mut *(d as *mut App);
    if !a.open || a.drag.is_some() {
        return 0;
    }
    let (mut dx, mut dy, mut dir) = (0., 0., 0);
    let right = if gdk_event_get_scroll_deltas(e, &mut dx, &mut dy) != 0 {
        let now = a.now();
        a.motion
            .gesture
            .push(if dx.abs() > dy.abs() { dx } else { dy }, now)
    } else if gdk_event_get_scroll_direction(e, &mut dir) != 0 {
        Some(dir == 1 || dir == 3)
    } else {
        None
    };
    if let Some(right) = right {
        interaction::step(a, right);
        interaction::wake(a);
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
    x /= a.size.x();
    y /= a.size.y();
    gdk_event_get_button(e, &mut b);
    if b != 1 {
        return 0;
    }

    interaction::wake(a);
    let Some((sx, sy, _)) = a.drag.take() else {
        return 0;
    };
    if a.seeking.take().is_some() {
        media::seek(a, media::fraction(layout_point(true, x, y).0));
        gtk_widget_queue_draw(a.w);
        return 1;
    }
    if let Some((sound, _)) = a.adjusting {
        controls::adjust(a, sound, y / SCALE, true);
        gtk_widget_queue_draw(a.w);
        return 1;
    }
    if a.open && (sx - x).abs() > 40. && (sx - x).abs() > (sy - y).abs() {
        a.tab = a.cfg.pages.next(a.tab, sx > x);
        a.refresh = 0.;
        return 1;
    }
    if (sy - y).abs() > 10. || (sx - x).abs() > 10. {
        return 1;
    }
    let (x, y) = layout_point(a.open, x, y);
    activate(a, d, x, y)
}
unsafe fn activate(a: &mut App, d: P, x: f64, y: f64) -> i32 {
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
        interaction::take_focus(a);
        interaction::watch(a);

        a.tab = a.cfg.pages.resolve(default_tab(a.m.playing, a.notice()));
        a.slide = a.cfg.pages.pos(a.tab);
        a.toast = 0.;
        a.motion.pulse = 0.;
        return 1;
    }

    if y < 43. {
        if a.tab == 0 && a.m.players.len() > 1 && (231. ..369.).contains(&x) {
            media::cycle(a)
        } else if x > 510. {
            gtk_main_quit()
        } else if (464. ..510.).contains(&x) {
            settings::show(a, d);
        } else if (46. ..122.).contains(&x) {
            collapse(a)
        }
    } else if y >= 165. {
        let p = a.cfg.pages;
        if (p.left()..600. - p.left()).contains(&x) {
            a.tab = p.at(((x - p.left()) / 28.) as usize);
            a.refresh = 0.;
        }
    } else if (a.cfg.pages.pos(a.tab) - a.slide).abs() > 0.03 {
        return 1;
    } else if a.tab == 5 {
        weather::click(a, x, y);
    } else if a.tab >= 2 {
        controls::click_panel(a, x, y);
    } else if a.tab == 0 && (118. ..164.).contains(&y) && (212. ..388.).contains(&x) {
        let x = x - 198.;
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
    } else if a.tab == 1 {
        notifications::click(a, x, y)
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
    if a.open {
        gtk_window_set_accept_focus(a.w, 0);
    }
    a.motion.focus = None;
    a.motion.gesture = Default::default();
    a.core_page = 0;
    a.open = false;
    a.motion.pause_switch = false;
    a.seeking = None;
    a.drag = None;
    a.adjusting = None;
    interaction::unwatch(a);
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
    let r = visual::RADIUS + 4. * a.ease();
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
    let inside = hot(
        (x as f64 / a.size.x() - a.shift()).floor() as i32,
        (y as f64 / a.size.y()).floor() as i32,
    ) || a.drag.is_some()
        || cairo_region_contains_point(a.region, x, y) != 0;
    if a.motion.inside && !inside {
        if !a.settings_open {
            a.motion.focus = None;
        }
        a.hide_at = now + a.cfg.delay();
    }
    a.motion.inside = inside;
    let old_hover = a.motion.hover;
    let old_count = a.motion.countdown;
    let hover = inside && !a.open;
    a.motion.hover = (old_hover + if hover { dt * 8. } else { -dt * 8. }).clamp(0., 1.);
    let held = a.cfg.delay() == 0.
        || a.settings_open
        || a.pinned
        || a.motion.focus.is_some()
        || a.notice();
    if inside || held {
        a.hide_at = now + a.cfg.delay();
    }
    a.motion.countdown = if !inside && !held && a.shown >= 1. {
        ((a.hide_at - now) / a.cfg.delay()).clamp(0., 1.)
    } else {
        0.
    };
    let visible = inside || held || now < a.hide_at;
    if !visible && a.open {
        collapse(a);
    }
    let old = a.shown;
    a.shown = (old + if visible { dt / 0.30 } else { -dt / 0.30 }).clamp(0., 1.);
    old != a.shown || old_hover != a.motion.hover || old_count != a.motion.countdown
}
unsafe fn shape(a: &mut App) {
    let s = cairo_image_surface_create(0, a.size.w, a.size.h);
    let c = cairo_create(s);
    cairo_scale(c, a.size.x(), a.size.y());
    cairo_translate(c, a.shift(), offset(a));
    outline(c, a);
    cairo_fill(c);
    let region = gdk_cairo_region_create_from_surface(s);
    cairo_destroy(c);
    cairo_surface_destroy(s);

    interaction::trigger(region, a.size, a.shift());
    if gdk_screen_is_composited(gtk_widget_get_screen(a.w)) == 0 {
        gtk_widget_shape_combine_region(a.w, region)
    }
    gtk_widget_input_shape_combine_region(a.w, region);
    if !a.region.is_null() {
        cairo_region_destroy(a.region)
    }
    a.region = region;
}
fn smooth(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn toast_alpha(a: &App) -> f64 {
    if !a.notice() {
        return 1.;
    }
    smooth((a.cfg.seconds() - (a.toast - a.now())) / 0.22) * smooth((a.toast - a.now()) / 0.18)
}
fn receive(a: &mut App) {
    while let Ok(ev) = a.rx.try_recv() {
        // History samples alone do not change a stationary capsule.
        a.motion.redraw |= match &ev {
            Event::Status(m) if !a.open => {
                m.clock != a.m.clock
                    || m.battery != a.m.battery
                    || m.id != a.m.id
                    || m.playing != a.m.playing
                    || m.title != a.m.title
            }
            _ => true,
        };
        match ev {
            Event::Light(id, value, ok) => {
                if a.light.receive(id, value) && !ok {
                    a.error = a.now() + 3.;
                }
            }
            Event::Stats(page, data) => {
                a.busy = false;
                if page == a.tab {
                    if page == 2 || page == 4 {
                        a.stats.airplane = data.airplane;
                        a.stats.wifi = data.wifi;
                        a.stats.bt = data.bt;
                    }
                    match page {
                        2 => {
                            a.stats.wifi = data.wifi;
                            a.stats.bt = data.bt;
                            a.stats.device = data.device;
                            a.stats.charge = data.charge;
                            a.stats.signal = data.signal;
                            a.stats.network = data.network
                        }
                        3 => {
                            a.stats.temp = data.temp;

                            a.stats.cores = data.cores;
                            a.core_page = a
                                .core_page
                                .min(a.stats.cores.len().saturating_sub(1) / controls::PER_PAGE);
                        }
                        _ => {
                            a.stats.mic = data.mic;
                        }
                    }
                } else {
                    a.refresh = 0.;
                }
            }
            Event::Weather(data) => weather::finish(a, data),
            Event::Art(cover) => a.cover = cover,
            Event::Status(m) => {
                a.history.push(a.now(), m.sample);
                [a.stats.cpu, a.stats.ram] = m.sample;
                if a.seeking.is_some()
                    && (m.id != a.m.id
                        || m.track != a.m.track
                        || m.title != a.m.title
                        || m.timing.is_none())
                {
                    a.drag = None;
                    a.seeking = None
                }
                if a.open
                    && a.tab < 2
                    && m.playing != a.m.playing
                    && !(a.tab == 0 && m.id != a.m.id && m.players.len() > 1)
                    && a.drag.is_none()
                    && a.motion.focus.is_none()
                {
                    if !m.playing && a.tab == 0 && a.motion.speed > 0. {
                        a.motion.pause_switch = true;
                    } else {
                        a.tab = a.cfg.pages.resolve(default_tab(m.playing, a.notice()));
                    }
                }
                a.m = m;
            }
            Event::Offline => a.offline = true,
            Event::SpotifyFailed => {
                a.launch_until = 0.;
                a.spotify_error = a.now() + 4.;
            }
            Event::Error => a.error = a.now() + 3.,
            Event::Notice(note) => {
                if !a.quiet {
                    a.notes.insert(0, note);
                    a.notes.truncate(20);
                    a.page = 0;
                    notifications::reset(a);
                    a.toast = a.now() + a.cfg.seconds()
                }
            }
        }
    }
}
unsafe fn advance(a: &mut App, dt: f64) -> bool {
    let now = a.now();
    let remaining = a.toast - now;
    let prev = a.motion.pulse;
    a.motion.pulse = if a.notice() {
        smooth((a.cfg.seconds() - remaining) / 0.24) * smooth(remaining / 0.25)
    } else {
        0.
    };
    let pulse_changed = prev != a.motion.pulse;
    if a.motion.pause_switch
        && (!a.open || a.tab != 0 || a.m.playing || a.motion.focus.is_some() || a.drag.is_some())
    {
        a.motion.pause_switch = false;
    }
    if a.motion.pause_switch && a.motion.speed == 0. {
        a.motion.pause_switch = false;
        a.tab = a.cfg.pages.resolve(1);
    }
    let old_speed = a.motion.speed;
    (a.angle, a.motion.speed) = spin(a.angle, old_speed, a.m.playing, dt);
    if a.open && !a.settings_open && outside(a) {
        collapse(a);
    }
    let mut dirty = pulse_changed
        || a.motion.pause_switch
        || ((a.m.playing || old_speed > 0.)
            && a.shown > 0.
            && ((a.progress < 1. && !a.notice())
                || (a.progress > 0. && a.cfg.pages.0[0] && a.slide < 1.)));

    if a.drag.is_none() && a.slide != a.cfg.pages.pos(a.tab) {
        let delta = a.cfg.pages.pos(a.tab) - a.slide;
        a.slide += if delta.abs() < 0.001 {
            delta
        } else {
            delta * (1. - (-19. * dt).exp())
        };
        dirty = true;
    }
    weather::tick(a);
    if a.open && (2..=4).contains(&a.tab) && !a.busy && a.now() >= a.refresh {
        if a.tab == 4 && a.light.polling_allowed() {
            let id = a.light.request(None);
            if a.light_worker.send((id, None)).is_err() {
                a.light.receive(id, None);
            }
        }
        a.busy = a.worker.send(a.tab).is_ok();
        a.refresh = a.now() + if a.tab == 3 { 1. } else { 1.5 };
    }
    if !matches!(a.adjusting, Some((false, _))) {
        dirty |= a.light.animate(dt);
    }
    if a.open && a.tab == 3 {
        dirty |= a.gauges.update(&a.stats, dt);
    } else {
        a.gauges.0 = [
            a.stats.temp.map(|v| f64::from(v.clamp(0, 100))),
            a.stats.cpu.map(f64::from),
            a.stats.ram.map(f64::from),
        ];
    }
    let old = a.glass_amount;
    a.glass_amount = (old
        + if a.cfg.glass {
            dt / visual::SWITCH
        } else {
            -dt / visual::SWITCH
        })
    .clamp(0., 1.);
    dirty |= old != a.glass_amount;
    let previous_shown = a.shown;
    let moving = update_visibility(a, dt);
    let valid = a.backdrop.valid;
    let blur_changed = blur::refresh(a);
    if valid != a.backdrop.valid && a.settings_open {
        gtk_widget_queue_draw(a.settings)
    }
    dirty |= visual::tick(a, dt);
    let target = accent(if !a.open && a.notice() {
        &a.notes[0].app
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
    if pulse_changed || p != a.shape || previous_shown != a.shown {
        shape(a);
        a.shape = p;
        dirty = true
    }
    let requested = std::mem::take(&mut a.motion.redraw);
    if dirty || moving || blur_changed || requested {
        gtk_widget_queue_draw(a.w)
    }
    (a.shown > 0. || moving) && (dirty || moving || a.motion.countdown > 0.)
}
unsafe extern "C" fn composited(screen: P, data: P) {
    let a = &mut *(data as *mut App);
    a.transparent =
        !gdk_screen_get_rgba_visual(screen).is_null() && gdk_screen_is_composited(screen) != 0;
    if a.transparent {
        gtk_widget_shape_combine_region(a.w, null_mut())
    }
    a.shape = -1;
    a.motion.redraw = true;
    if a.settings_open {
        gtk_widget_queue_draw(a.settings)
    }
    interaction::wake(a)
}
fn main() {
    unsafe {
        let (tx, rx, pipe) = interaction::events();
        let now = Instant::now();
        let (select, selection) = channel();
        let mut app = Box::new(App {
            weather: Default::default(),
            settings: null_mut(),
            settings_open: false,
            cfg: Default::default(),
            size: Default::default(),
            menu: Default::default(),
            setting_drag: false,
            style: Default::default(),
            backdrop: Default::default(),

            glass_amount: 0.,
            transparent: true,
            save_failed: false,
            stats: Default::default(),
            core_page: 0,
            gauges: Default::default(),
            worker: controls::worker(tx.clone()),
            light_worker: brightness::worker(tx.clone()),
            light: Default::default(),
            busy: false,
            refresh: 0.,
            control_until: 0.,
            pinned: false,
            w: null_mut(),
            tx,
            rx,
            m: Media::default(),
            notes: vec![],
            inbox: Default::default(),
            cover: None,
            select,
            seeking: None,
            history: Default::default(),
            open: false,
            quiet: false,
            offline: false,
            page: 0,
            progress: 0.,
            color: accent(""),
            start: now,
            angle: 0.,
            motion: Default::default(),
            pipe,
            toast: 0.,
            error: 0.,
            spotify_error: 0.,
            launch_until: 0.,
            shape: -1,
            region: null_mut(),
            origin: (0, 0),
            shown: 1.,
            hide_at: 0.,
            buttons: null_mut(),

            tab: 0,
            slide: 0.,
            adjusting: None,
            drag: None,
        });
        let d = (&mut *app as *mut App).cast();
        if std::env::args().any(|s| s == "--preview") {
            app.m = Media {
                battery: Some((82, false)),
                id: "spotify".into(),
                title: "Langit Senja".into(),
                artist: "Aruna".into(),
                playing: false,
                volume: "65%".into(),
                clock: "17:42".into(),
                date: "12 Mei 2026".into(),
                timing: Some((82., 215.)),
                players: vec!["spotify".into(), "browser".into()],
                ..Default::default()
            };
            app.notes.push(notifications::Note::new(
                "Telegram",
                "",
                "Rapat dimulai 10 menit lagi",
                "",
            ));
            app.color = accent("spotify");

            app.stats = controls::Stats {
                airplane: Some(false),
                wifi: Some(true),
                network: "Rumah 5G".into(),
                bt: Some(true),
                device: "Headphones".into(),
                signal: Some(87),
                charge: Some(64),
                temp: Some(60),
                cpu: Some(24),
                cores: [400, 3200, 1800, 2400, 800, 3200, 1500, 3000]
                    .map(|v| Some(v * 1000))
                    .to_vec(),
                ram: Some(92),
                mic: Some(false),
            };
            for i in 0..60 {
                app.history.push(
                    i as f64,
                    [Some(((i as u16 * 23) % 71) as u8), Some(70 + i % 18)],
                )
            }
            app.gauges.update(&app.stats, 0.);
            app.style.metrics = [1.; 3];
            app.light.shown = Some(70.);
            app.weather = weather::preview();
            for (p, file, tab) in [
                (0., "mini.png", 1),
                (0., "charging.png", 1),
                (1., "panel.png", 0),
                (1., "glass.png", 0),
                (1., "notifikasi.png", 1),
                (1., "koneksi.png", 2),
                (1., "sistem.png", 3),
                (1., "cores.png", 3),
                (1., "kontrol.png", 4),
                (1., "cuaca.png", 5),
                (1., "idle.png", 0),
            ] {
                app.core_page = usize::from(file == "cores.png");
                app.tab = tab;
                app.slide = tab as f64;
                app.progress = p;
                app.m.battery = Some((82, file == "charging.png"));
                app.cfg.glass = file == "glass.png";
                app.style.glass = if app.cfg.glass { 1. } else { 0. };
                app.glass_amount = if app.cfg.glass { 1. } else { 0. };
                app.m.playing = file == "panel.png" || app.cfg.glass;
                if file == "idle.png" {
                    app.m.timing = None;
                    app.m.players.clear();
                    app.m.id.clear();
                    app.m.artist.clear();
                    app.m.title.clear();
                    app.color = accent("");
                }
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
            app.cfg.glass = true;
            let s = cairo_image_surface_create(0, 444, 444);
            let c = cairo_create(s);
            settings::draw_settings(null_mut(), c, d);
            assert_eq!(cairo_surface_write_to_png(s, c"settings.png".as_ptr()), 0);
            cairo_destroy(c);
            cairo_surface_destroy(s);
            return;
        }
        std::env::set_var("GDK_BACKEND", "x11");
        gtk_init(null_mut(), null_mut());
        let w = gtk_window_new(0);
        app.w = w;
        let screen = gtk_widget_get_screen(w);
        let visual = gdk_screen_get_rgba_visual(screen);
        app.transparent = !visual.is_null() && gdk_screen_is_composited(screen) != 0;
        app.cfg = config::Config::load();
        app.hide_at = app.cfg.delay();
        app.tab = app.cfg.pages.resolve(1);
        app.slide = app.cfg.pages.pos(app.tab);
        app.glass_amount = if app.cfg.glass { 1. } else { 0. };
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
        layout::apply(&mut app);
        for signal in [c"monitors-changed", c"size-changed"] {
            g_signal_connect_data(
                screen,
                signal.as_ptr(),
                layout::changed as P,
                d,
                null_mut(),
                0,
            );
        }
        gtk_widget_add_events(
            w,
            (1 << 12)
                | (1 << 13)
                | (1 << 10)
                | (1 << 8)
                | (1 << 9)
                | (1 << 2)
                | (1 << 21)
                | (1 << 23),
        );
        for (name, cb) in [
            (c"enter-notify-event", interaction::crossing as P),
            (c"leave-notify-event", interaction::crossing as P),
            (c"key-press-event", interaction::key as P),
            (c"button-press-event", press as P),
            (c"motion-notify-event", motion as P),
            (c"scroll-event", scroll as P),
        ] {
            g_signal_connect_data(w, name.as_ptr(), cb, d, null_mut(), 0);
        }
        g_signal_connect_data(
            screen,
            c"composited-changed".as_ptr(),
            composited as P,
            d,
            null_mut(),
            0,
        );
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
        let monitor = start(app.tx.clone(), selection);
        gtk_widget_show(w);
        shape(&mut app);
        interaction::listen(&mut app);
        interaction::wake(&mut app);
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

fn spin(angle: f64, speed: f64, playing: bool, dt: f64) -> (f64, f64) {
    let max = std::f64::consts::TAU / 1.8;
    let next = if playing {
        max
    } else {
        (speed - max * dt / 0.68).max(0.)
    };
    let travel = if playing {
        next * dt
    } else {
        (speed + next) * 0.5 * dt.min(0.68 * speed / max)
    };
    ((angle + travel) % std::f64::consts::TAU, next)
}
#[test]
fn spin_pause() {
    let (angle, speed) = spin(0., 0., true, 0.9);
    let (a, v) = spin(angle, speed, false, 0.2);
    assert!(a > angle && v > 0. && v < speed);
    let (end, stop) = spin(a, v, false, 0.6);
    assert_eq!(stop, 0.);
    assert_eq!(spin(end, stop, false, 1.).0, end);
}
unsafe fn vinyl(c: P, angle: f64, k: Color) {
    use std::f64::consts::{PI, TAU};
    cairo_save(c);
    cairo_translate(c, 501., 79.);
    let disk = |r: f64, col: Color| pill(c, -r, -r, r * 2., r * 2., r, col, 1.);
    disk(38., (0.23, 0.24, 0.26));
    disk(37., (0.025, 0.025, 0.034));
    for j in 0..10 {
        let r = 15. + 2.2 * j as f64;
        let arc = |start: f64, end: f64, w: f64, a: f64| {
            cairo_new_path(c);
            ink(c, WHITE, a);
            cairo_set_line_width(c, w);
            cairo_arc(c, 0., 0., r, start, end);
            cairo_stroke(c);
        };
        arc(0., TAU, 0.8, 0.11);
        for t in [angle - 0.8, angle - 0.8 + PI] {
            arc(t, t + 0.55, 1.8, 0.09);
            arc(t + 0.14, t + 0.32, 1.6, 0.16);
        }
    }
    disk(13., k);
    disk(3., DARK);
    pill(
        c,
        8. * angle.cos() - 1.7,
        8. * angle.sin() - 1.7,
        3.4,
        3.4,
        1.7,
        DARK,
        0.85,
    );
    cairo_restore(c);
}
