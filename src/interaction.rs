use super::*;
use std::{
    io::{Read, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
};

extern "C" {
    fn gtk_widget_add_tick_callback(
        w: P,
        callback: unsafe extern "C" fn(P, P, P) -> i32,
        data: P,
        destroy: P,
    ) -> u32;
    fn XConnectionNumber(d: P) -> i32;
    fn g_source_remove(source: u32) -> i32;
    fn gdk_frame_clock_get_frame_time(clock: P) -> i64;
    fn gdk_event_get_keyval(e: P, key: *mut u32) -> i32;
    fn gdk_event_get_state(e: P, state: *mut u32) -> i32;
    fn gdk_window_focus(w: P, time: u32);
    fn gtk_window_present(w: P);
    fn g_unix_fd_add(
        fd: i32,
        events: u32,
        cb: unsafe extern "C" fn(i32, u32, P) -> i32,
        d: P,
    ) -> u32;
    fn cairo_region_union_rectangle(region: P, rect: *const Rect) -> i32;
}

#[derive(Default)]
pub struct Motion {
    frame: bool,
    source: u32,
    pub redraw: bool,
    pub inside: bool,
    pub pause_switch: bool,
    last: i64,
    service: bool,
    pub hover: f64,
    pub countdown: f64,
    pub pulse: f64,
    pub focus: Option<usize>,
    pub speed: f64,
    pub gesture: Gesture,
}
#[derive(Default)]
pub struct Gesture {
    distance: f64,
    last: f64,
    locked: bool,
}
impl Gesture {
    pub fn push(&mut self, delta: f64, time: f64) -> Option<bool> {
        if time - self.last > 0.18 {
            *self = Self::default()
        }
        self.last = time;
        if self.locked || delta == 0. {
            return None;
        }
        if delta * self.distance < 0. {
            self.distance = 0.;
        }
        self.distance += delta;
        if self.distance.abs() < 0.55 {
            return None;
        }
        self.locked = true;
        Some(self.distance > 0.)
    }
}
pub fn step(a: &mut App, right: bool) {
    if (a.slide - a.cfg.pages.pos(a.tab)).abs() > 0.06 && a.drag.is_none() {
        return;
    }
    a.tab = a.cfg.pages.next(a.tab, right);
    a.motion.focus = None;
    a.refresh = 0.;
}
pub unsafe fn wake(a: &mut App) {
    if !a.motion.frame {
        a.motion.frame = true;
        a.motion.last = 0;
        gtk_widget_add_tick_callback(a.w, frame, (a as *mut App).cast(), null_mut());
    }
}
unsafe extern "C" fn frame(_: P, clock: P, d: P) -> i32 {
    let a = &mut *(d as *mut App);
    let now = gdk_frame_clock_get_frame_time(clock);
    let dt = if a.motion.last == 0 {
        0.008
    } else {
        ((now - a.motion.last) as f64 / 1e6).clamp(0., 0.05)
    };
    a.motion.last = now;
    let again = advance(a, dt);
    a.motion.frame = again;
    if !again
        && !a.motion.service
        && a.shown > 0.
        && ((a.open && ((2..=4).contains(&a.tab) || a.buttons.is_null()))
            || (a.cfg.glass && a.cfg.opacity < 100 && a.transparent)
            || a.notice()
            || a.error > a.now()
            || a.spotify_error > a.now())
    {
        a.motion.service = true;
        g_timeout_add(
            if a.buttons.is_null() && a.open {
                64
            } else if !a.notice() && !a.open && a.error <= a.now() && a.spotify_error <= a.now() {
                a.backdrop.delay(a.now())
            } else {
                150
            },
            service,
            d,
        );
    }
    again as i32
}
// One-shot checks for outside clicks, sensor refreshes and the existing glass cache.
unsafe extern "C" fn service(d: P) -> i32 {
    let a = &mut *(d as *mut App);
    a.motion.service = false;
    if a.shown > 0. {
        wake(a)
    }
    0
}
pub unsafe extern "C" fn crossing(_: P, _: P, d: P) -> i32 {
    wake(&mut *(d as *mut App));
    0
}
pub unsafe fn trigger(region: P, size: layout::Size, shift: f64) {
    cairo_region_union_rectangle(
        region,
        &Rect {
            x: ((123. + shift) * size.x()).floor() as i32,
            y: 0,
            w: (284. * size.x()).ceil() as i32,
            h: (3. * size.y()).ceil() as i32,
        },
    );
}
// Forward the existing worker channel to GTK without polling a hidden window.
pub fn events() -> (Sender<Event>, Receiver<Event>, UnixStream) {
    let (tx, rx) = channel();
    let (out, input) = channel();
    let (reader, mut writer) = UnixStream::pair().expect("GTK event pipe");
    reader.set_nonblocking(true).unwrap();
    std::thread::spawn(move || {
        for ev in rx {
            if out.send(ev).is_err() || writer.write_all(&[1]).is_err() {
                break;
            }
        }
    });
    (tx, input, reader)
}
pub unsafe fn listen(a: &mut App) {
    g_unix_fd_add(a.pipe.as_raw_fd(), 1, ready, (a as *mut App).cast());
}
unsafe extern "C" fn ready(_: i32, _: u32, d: P) -> i32 {
    let a = &mut *(d as *mut App);
    let mut buf = [0; 256];
    while let Ok(n) = a.pipe.read(&mut buf) {
        if n == 0 {
            return 0;
        }
    }
    receive(a);
    if (a.motion.redraw && a.shown > 0.) || a.notice() || a.open {
        wake(a)
    }
    1
}
pub unsafe fn take_focus(a: &mut App) {
    gtk_window_set_accept_focus(a.w, 1);
    gtk_window_present(a.w);
    gdk_window_focus(gtk_widget_get_window(a.w), 0);
}
type BoxArea = (f64, f64, f64, f64);
fn targets(a: &App) -> Vec<BoxArea> {
    let mut r = vec![
        (43., 7., 82., 31.),
        (468., 5., 38., 35.),
        (514., 5., 38., 35.),
    ];
    match a.tab {
        0 => {
            if a.m.players.len() > 1 {
                r.push((231., 8., 138., 30.))
            }
            if !a.m.playing {
                r.push((42., 44., 513., 50.))
            }
            if a.m.timing.is_some() {
                r.push((45., 96., 300., 21.))
            }
            for x in [254., 300., 346.] {
                r.push((x - 22., 117., 44., 46.))
            }
        }
        1 => {
            if notifications::current(a).is_some() {
                r.push((43., 44., 442., 66.));
                r.push((493., 44., 55., 66.))
            }
            r.push((45., 121., 185., 39.));
            for x in [245., 341., 437.] {
                r.push((x, 121., 90., 39.))
            }
        }
        2 => {
            for (y, h) in [(45., 62.), (120., 40.)] {
                for x in [45., 310.] {
                    r.push((x, y, 244., h))
                }
            }
        }
        3 => {
            if a.stats.cores.len() > controls::PER_PAGE {
                r.extend([(42., 116., 40., 44.), (518., 116., 40., 44.)])
            }
        }
        4 => {
            for y in [44., 102.] {
                for x in [50., 150., 250.] {
                    r.push((x, y, 96., 56.))
                }
            }
            for x in [416., 497.] {
                r.push((x - 34., 44., 68., 116.))
            }
        }
        5 => r.push(if a.weather.active() {
            (45., 44., 172., 113.)
        } else {
            (198., 113., 204., 44.)
        }),
        _ => {}
    }
    for i in 0..a.cfg.pages.len() {
        r.push((a.cfg.pages.left() + 2. + 28. * i as f64, 166., 24., 21.))
    }
    r
}
pub unsafe fn ring(c: P, a: &App, k: Color) {
    let Some(index) = a.motion.focus else { return };
    if (a.slide - a.cfg.pages.pos(a.tab)).abs() > 0.05 {
        return;
    }
    if let Some(&(x, y, w, h)) = targets(a).get(index) {
        path(c, x, y, w, h, 9.);
        ink(c, k, 0.95);
        cairo_set_line_width(c, 2.);
        cairo_stroke(c);
    }
}
pub unsafe extern "C" fn key(_: P, e: P, d: P) -> i32 {
    let a = &mut *(d as *mut App);
    let (mut key, mut mods) = (0, 0);
    gdk_event_get_keyval(e, &mut key);
    gdk_event_get_state(e, &mut mods);
    if !a.open || a.settings_open {
        return 0;
    }
    if key == 0xff1b {
        collapse(a);
        wake(a);
        return 1;
    }
    if a.drag.is_some() || mods & 12 != 0 {
        return 0;
    }
    let list = targets(a);
    match key {
        0xff09 | 0xfe20 => {
            let n = list.len();
            a.motion.focus = Some(if key == 0xfe20 || mods & 1 != 0 {
                (a.motion.focus.unwrap_or(0) + n - 1) % n
            } else {
                a.motion.focus.map_or(0, |i| (i + 1) % n)
            });
        }
        0xff51 | 0xff53 => {
            step(a, key == 0xff53);
            a.motion.focus = Some(0);
        }
        0xff0d | 0xff8d | 0x20 | 0xff52 | 0xff54 => {
            let Some(&(x, y, w, h)) = a.motion.focus.and_then(|i| list.get(i)) else {
                return 0;
            };
            let (x, y) = (x + w / 2., y + h / 2.);
            if a.tab == 0 && a.m.timing.is_some() && (96. ..118.).contains(&y) {
                if let Some((pos, len)) = a.m.timing {
                    if matches!(key, 0xff52 | 0xff54) {
                        media::seek(a, (pos + if key == 0xff52 { 5. } else { -5. }) / len)
                    }
                }
            } else if a.tab == 4 && controls::slider(x, y).is_some() {
                if matches!(key, 0xff52 | 0xff54) {
                    controls::keyboard_level(a, x > 450., key == 0xff52)
                }
            } else if matches!(key, 0xff0d | 0xff8d | 0x20) {
                activate(a, d, x, y);
            }
        }
        _ => return 0,
    }
    wake(a);
    gtk_widget_queue_draw(a.w);
    1
}
#[test]
fn scroll_momentum() {
    let mut g = Gesture::default();
    assert_eq!(g.push(0.3, 0.), None);
    assert_eq!(g.push(0.3, 0.02), Some(true));
    for i in 1..20 {
        assert_eq!(g.push(0.8, i as f64 * 0.04), None)
    }
    assert_eq!(g.push(-1., 1.1), Some(false));
}

pub unsafe fn watch(a: &mut App) {
    a.buttons = watch_buttons();
    if !a.buttons.is_null() {
        a.motion.source = g_unix_fd_add(
            XConnectionNumber(a.buttons),
            1,
            button,
            (a as *mut App).cast(),
        );
    }
}
pub unsafe fn unwatch(a: &mut App) {
    if a.motion.source != 0 {
        g_source_remove(a.motion.source);
        a.motion.source = 0;
    }
}
unsafe extern "C" fn button(_: i32, _: u32, d: P) -> i32 {
    let a = &mut *(d as *mut App);
    if outside(a) && !a.settings_open {
        a.motion.source = 0;
        collapse(a);
        wake(a);
        return 0;
    }
    1
}
