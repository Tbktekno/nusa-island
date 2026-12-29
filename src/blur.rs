// Read only the panel area from mapped windows below our top-level X11 frame.
// No desktop pixels are written to disk. The cached surface is downsampled.
use super::*;
use std::ffi::c_long;
#[repr(C)]
struct Attributes {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    border: i32,
    depth: i32,
    visual: P,
    root: usize,
    class: i32,
    bit_gravity: i32,
    win_gravity: i32,
    backing_store: i32,
    planes: usize,
    pixel: usize,
    save_under: i32,
    colormap: usize,
    map_installed: i32,
    map_state: i32,
    masks: [c_long; 3],
    override_redirect: i32,
    screen: P,
}
extern "C" {
    fn gdk_x11_display_get_xdisplay(d: P) -> P;
    fn gdk_x11_window_get_xid(w: P) -> usize;
    fn gtk_widget_get_scale_factor(w: P) -> i32;
    fn gdk_x11_display_error_trap_push(d: P);
    fn gdk_x11_display_error_trap_pop(d: P) -> i32;
    fn XQueryTree(
        d: P,
        w: usize,
        root: *mut usize,
        parent: *mut usize,
        children: *mut *mut usize,
        n: *mut u32,
    ) -> i32;
    fn XGetWindowAttributes(d: P, w: usize, attrs: *mut Attributes) -> i32;
    fn XFree(p: P) -> i32;
    fn XCompositeNameWindowPixmap(d: P, w: usize) -> usize;
    fn XFreePixmap(d: P, pix: usize) -> i32;
    fn cairo_xlib_surface_create(d: P, pix: usize, visual: P, w: i32, h: i32) -> P;
    fn cairo_set_source_surface(c: P, s: P, x: f64, y: f64);
    fn cairo_surface_flush(s: P);
    fn cairo_image_surface_get_data(s: P) -> *mut u32;
    fn cairo_surface_mark_dirty(s: P);
    fn cairo_get_source(c: P) -> P;
    fn cairo_pattern_set_extend(p: P, extend: i32);
    fn cairo_pattern_set_filter(p: P, filter: i32);
}
const W: usize = 67;
const H: usize = 21;
fn soften(pixels: &mut [u32]) {
    let mut tmp = [0u32; W * H];
    for _ in 0..2 {
        for (stride, len) in [(1, W), (W, H)] {
            for (i, out) in tmp.iter_mut().enumerate() {
                let pos = (i / stride) % len;
                let mut sum = [0u32; 4];
                for j in 0..5 {
                    let index = (pos + j).saturating_sub(2).min(len - 1);
                    let color = pixels[i - pos * stride + index * stride];
                    for (v, b) in sum.iter_mut().zip(color.to_ne_bytes()) {
                        *v += b as u32;
                    }
                }
                *out = u32::from_ne_bytes(sum.map(|v| ((v + 2) / 5) as u8));
            }
            pixels.copy_from_slice(&tmp);
        }
    }
}
unsafe fn below(d: P, mut id: usize) -> Vec<usize> {
    for _ in 0..8 {
        let (mut root, mut parent, mut n, mut children) = (0, 0, 0, null_mut());
        if XQueryTree(d, id, &mut root, &mut parent, &mut children, &mut n) == 0 {
            return vec![];
        }
        if !children.is_null() {
            XFree(children.cast());
        }
        if parent == root {
            if XQueryTree(d, root, &mut root, &mut parent, &mut children, &mut n) == 0
                || children.is_null()
            {
                return vec![];
            }
            let list = std::slice::from_raw_parts(children, n as usize);
            let windows = list
                .iter()
                .position(|&w| w == id)
                .map(|i| list[..i].to_vec())
                .unwrap_or_default();
            XFree(children.cast());
            return windows;
        }
        id = parent;
    }
    vec![]
}
unsafe fn capture(a: &App) -> P {
    let display = gdk_display_get_default();
    let d = gdk_x11_display_get_xdisplay(display);
    let scale = gtk_widget_get_scale_factor(a.w).max(1);
    let (x, y) = (a.origin.0 * scale, a.origin.1 * scale);
    let surface = cairo_image_surface_create(0, W as i32, H as i32);
    let c = cairo_create(surface);
    cairo_scale(
        c,
        W as f64 / (530 * scale) as f64,
        H as f64 / (168 * scale) as f64,
    );
    gdk_x11_display_error_trap_push(display);
    let mut drew = false;
    for w in below(d, gdk_x11_window_get_xid(gtk_widget_get_window(a.w))) {
        let mut attr: Attributes = std::mem::zeroed();
        if XGetWindowAttributes(d, w, &mut attr) == 0
            || attr.class != 1
            || attr.map_state != 2
            || attr.x >= x + 530 * scale
            || attr.y >= y + 168 * scale
            || attr.x + attr.width <= x
            || attr.y + attr.height <= y
        {
            continue;
        }
        let pix = XCompositeNameWindowPixmap(d, w);
        if pix == 0 {
            continue;
        }
        let s = cairo_xlib_surface_create(d, pix, attr.visual, attr.width, attr.height);
        cairo_set_source_surface(c, s, (attr.x - x) as f64, (attr.y - y) as f64);
        cairo_pattern_set_filter(cairo_get_source(c), 1);
        cairo_paint(c);
        cairo_surface_destroy(s);
        XFreePixmap(d, pix);
        drew = true;
    }
    cairo_destroy(c);
    cairo_surface_flush(surface);
    if gdk_x11_display_error_trap_pop(display) != 0 || !drew {
        cairo_surface_destroy(surface);
        return null_mut();
    }
    soften(std::slice::from_raw_parts_mut(
        cairo_image_surface_get_data(surface),
        W * H,
    ));
    cairo_surface_mark_dirty(surface);
    surface
}
impl Default for Backdrop {
    fn default() -> Self {
        Self {
            image: null_mut(),
            next: 0.,
        }
    }
}
pub struct Backdrop {
    image: P,
    next: f64,
}
impl Drop for Backdrop {
    fn drop(&mut self) {
        if !self.image.is_null() {
            unsafe { cairo_surface_destroy(self.image) }
        }
    }
}
pub unsafe fn refresh(a: &mut App) -> bool {
    if !a.transparent || a.shown == 0. || a.glass_amount == 0. || a.opacity == 100 {
        a.backdrop = Backdrop::default();
        return false;
    }
    if a.now() < a.backdrop.next {
        return false;
    }
    let image = capture(a);
    a.backdrop = Backdrop {
        image,
        next: a.now() + 0.15,
    };
    true
}
pub unsafe fn paint(c: P, a: &App) {
    if a.backdrop.image.is_null() {
        return;
    }
    cairo_save(c);
    cairo_translate(c, 0., -offset(a));
    cairo_scale(c, 530. / W as f64, 168. / H as f64);
    cairo_set_source_surface(c, a.backdrop.image, 0., 0.);
    cairo_pattern_set_extend(cairo_get_source(c), 3);
    cairo_paint(c);
    cairo_restore(c);
}
#[test]
fn blur_softens_edges() {
    let mut data = [0xff000000; W * H];
    for row in data.chunks_mut(W) {
        row[32..].fill(0xffffffff)
    }
    soften(&mut data);
    assert!(data[31] > data[0] && data[31] < data[32] && data[32] < data[66]);
    assert_eq!(data[66], 0xffffffff);
}
