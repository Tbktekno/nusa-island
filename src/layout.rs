use super::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub w: i32,
    pub h: i32,
}
impl Default for Size {
    fn default() -> Self {
        Self { w: 530, h: 168 }
    }
}
impl Size {
    pub fn x(self) -> f64 {
        self.w as f64 / 530.
    }
    pub fn y(self) -> f64 {
        self.h as f64 / 168.
    }
}
fn place(area: Rect, c: config::Config) -> (Size, (i32, i32)) {
    let scale = [0.85_f64, 1., 1.15][c.size]
        .min(area.w as f64 / 530.)
        .min(area.h as f64 / 168.);
    let size = Size {
        w: (530. * scale).round().max(1.) as i32,
        h: (168. * scale).round().max(1.) as i32,
    };
    let dx = (area.w - size.w).max(0) * c.align as i32 / 2;
    (
        size,
        (area.x + dx, area.y + c.offset.min((area.h - size.h).max(0))),
    )
}
pub unsafe fn apply(a: &mut App) {
    let screen = gtk_widget_get_screen(a.w);
    let mut area = Rect::default();
    gdk_screen_get_monitor_geometry(
        screen,
        gdk_screen_get_primary_monitor(screen).max(0),
        &mut area,
    );
    if area.w < 1 || area.h < 1 {
        return;
    }
    (a.size, a.origin) = place(area, a.cfg);
    gtk_widget_set_size_request(a.w, a.size.w, a.size.h);
    gtk_window_resize(a.w, a.size.w, a.size.h);
    gtk_window_move(a.w, a.origin.0, a.origin.1);
    a.backdrop = Default::default();
    a.style.glass = 0.;
    a.shape = -1;
    if !a.region.is_null() {
        shape(a);
        gtk_widget_queue_draw(a.w);
        interaction::wake(a)
    }
}
pub unsafe extern "C" fn changed(_: P, d: P) {
    apply(&mut *(d as *mut App))
}
#[test]
fn bounds() {
    for size in 0..3 {
        for align in 0..3 {
            for (w, h) in [(320, 100), (1920, 1080)] {
                let (s, (x, y)) = place(
                    Rect {
                        x: -w,
                        y: -200,
                        w,
                        h,
                    },
                    config::Config {
                        align,
                        size,
                        offset: 120,
                        ..Default::default()
                    },
                );
                assert!(x >= -w && x + s.w <= 0 && y >= -200 && y + s.h <= h - 200);
                if align == 2 {
                    assert_eq!(x + s.w, 0)
                }
            }
        }
    }
}
