use super::*;
pub const WHITE: Color = (0.97, 0.98, 1.);
pub const MUTED: Color = (0.69, 0.72, 0.78);
pub const DARK: Color = (0.045, 0.052, 0.072);
pub const GLASS: Color = (0.035, 0.065, 0.105);
pub const CAPTION: &str = "Sans 13px";
pub const BODY: &str = "Sans 14px";
pub const BUTTON: &str = "Sans Semi-Bold 14px";
pub const MEDIUM: &str = "Sans Medium 14px";
pub const TITLE: &str = "Sans Semi-Bold 15px";
pub const EDGE: f64 = 52.;
pub const DIVIDER: f64 = 1.;
pub const RADIUS: f64 = 24.;
pub const CONTROL_RADIUS: f64 = 12.;
pub const STROKE: f64 = 1.7;
pub const SWITCH: f64 = 0.24;
const PRESS: f64 = 0.14;
const RECOVERY: f64 = 0.28;
const CONTRAST: f64 = 0.22;

#[derive(Default)]
pub struct Style {
    pub metrics: [f64; 3],
    pub glass: f64,
    pub light: f64,
    pub flash: Option<(usize, (f64, f64, f64, f64), f64)>,
}
fn toward(v: &mut f64, target: f64, step: f64) -> bool {
    let old = *v;
    *v = if (target - old).abs() <= step {
        target
    } else {
        old + (target - old).signum() * step
    };
    *v != old
}
pub fn tick(a: &mut App, dt: f64) -> bool {
    let mut changed = false;
    if let Some((page, _, left)) = &mut a.style.flash {
        *left -= dt;
        if *left <= 0. || !a.open || *page != a.tab {
            a.style.flash = None
        }
        changed = true;
    }
    for (alpha, value) in a.style.metrics.iter_mut().zip(a.gauges.0) {
        if value.is_none() {
            *alpha = 0.
        } else if a.open && a.tab == 3 {
            changed |= toward(alpha, 1., dt / 0.18)
        } else {
            *alpha = 1.
        }
    }
    if a.shown == 0. || a.glass_amount == 0. {
        a.style.glass = 0.;
        return changed;
    }
    let valid = a.transparent && a.backdrop.valid;
    if valid {
        // Apply a safe initial tint before revealing a newly captured desktop.
        if a.style.glass == 0. || a.backdrop.light > a.style.light {
            a.style.light = a.backdrop.light
        }
        changed |= toward(&mut a.style.light, a.backdrop.light, dt / CONTRAST);
    }
    changed |= toward(
        &mut a.style.glass,
        if valid { 1. } else { 0. },
        dt / RECOVERY,
    );
    changed
}
pub fn low(opacity: u8) -> f64 {
    smooth((40. - opacity as f64) / 30.)
}
pub fn tint(opacity: u8, light: f64) -> f64 {
    let v = opacity as f64 / 100.;
    // Keep white backgrounds under control even just above the low-opacity threshold.
    let floor = 0.78 * smooth((light - 0.16) / 0.72);
    v.max(floor) + low(opacity) * 0.09 * (1. - v.max(floor))
}
pub fn solid(a: &App) -> f64 {
    a.glass_amount * (1. - a.style.glass)
}
pub fn contrast(a: &App) -> f64 {
    solid(a) + a.glass_amount * a.style.glass * low(a.cfg.opacity)
}
pub fn track(a: &App) -> f64 {
    0.13 + 0.09 * contrast(a)
}
pub unsafe fn rule(c: P, a: &App, x: f64, y: f64, w: f64, h: f64) {
    pill(c, x, y, w, h, 0., WHITE, 0.11 + 0.09 * contrast(a))
}
pub unsafe fn separator(c: P, a: &App) {
    rule(c, a, EDGE, 112., 600. - 2. * EDGE, DIVIDER)
}
pub fn press(a: &mut App, rect: (f64, f64, f64, f64)) {
    a.style.flash = Some((a.tab, rect, PRESS))
}
pub unsafe fn feedback(c: P, a: &App, k: Color) {
    if let Some((page, (x, y, w, h), left)) = a.style.flash {
        if page == a.tab {
            pill(
                c,
                x,
                y,
                w,
                h,
                CONTROL_RADIUS,
                k,
                0.23 * smooth(left / PRESS),
            )
        }
    }
}
// Use the foreground's existing alpha mask so text and glyphs share one shadow.
pub unsafe fn paint_shadow(c: P, amount: f64) {
    let pattern = cairo_pop_group(c);
    cairo_save(c);
    cairo_translate(c, 0., 1.);
    ink(c, (0., 0., 0.), 0.58 * amount);
    cairo_mask(c, pattern);
    cairo_restore(c);
    cairo_set_source(c, pattern);
    cairo_paint(c);
    cairo_pattern_destroy(pattern);
}
#[test]
fn low_glass() {
    assert_eq!(low(40), 0.);
    assert_eq!(low(10), 1.);
    assert!(tint(10, 1.) > tint(10, 0.));
    for n in 10..=100 {
        assert!((0.1..=1.).contains(&tint(n, 1.)))
    }
}
#[test]
fn settles() {
    let mut v = 1.;
    for _ in 0..18 {
        toward(&mut v, 0., 1. / 60. / RECOVERY);
    }
    assert_eq!(v, 0.);
    assert!(!toward(&mut v, 0., 0.1))
}
