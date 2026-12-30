use std::ffi::c_void;
pub type P = *mut c_void;
pub type S = *const i8;
#[repr(C)]
#[derive(Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
extern "C" {
    pub fn gtk_init(a: P, b: P);
    pub fn gtk_window_new(t: i32) -> P;
    pub fn gtk_window_set_decorated(w: P, v: i32);
    pub fn gtk_window_set_keep_above(w: P, v: i32);
    pub fn gtk_window_set_skip_taskbar_hint(w: P, v: i32);
    pub fn gtk_window_set_skip_pager_hint(w: P, v: i32);
    pub fn gtk_window_set_accept_focus(w: P, v: i32);
    pub fn gtk_window_stick(w: P);
    pub fn gtk_window_move(w: P, x: i32, y: i32);
    pub fn gtk_widget_set_size_request(w: P, x: i32, y: i32);
    pub fn gtk_widget_set_app_paintable(w: P, v: i32);
    pub fn gtk_widget_get_screen(w: P) -> P;
    pub fn gdk_screen_get_rgba_visual(s: P) -> P;
    pub fn gdk_screen_get_monitor_geometry(s: P, i: i32, r: *mut Rect);
    pub fn gdk_screen_get_primary_monitor(s: P) -> i32;
    pub fn gtk_widget_set_visual(w: P, v: P);
    pub fn gtk_widget_add_events(w: P, m: i32);
    pub fn gtk_widget_show(w: P);
    pub fn gtk_widget_queue_draw(w: P);
    pub fn gtk_widget_input_shape_combine_region(w: P, r: P);
    pub fn gtk_widget_shape_combine_region(w: P, r: P);
    pub fn gdk_screen_is_composited(s: P) -> i32;
    pub fn gtk_main();
    pub fn gtk_main_quit();
    pub fn g_signal_connect_data(w: P, s: S, f: P, d: P, a: P, b: i32) -> usize;
    pub fn g_timeout_add(ms: u32, f: unsafe extern "C" fn(P) -> i32, d: P) -> u32;
    pub fn gdk_event_get_coords(e: P, x: *mut f64, y: *mut f64) -> i32;
    pub fn gdk_event_get_button(e: P, b: *mut u32) -> i32;
    pub fn cairo_region_destroy(p: P);
    pub fn cairo_set_operator(c: P, o: i32);
    pub fn cairo_paint(c: P);
    pub fn cairo_set_source_rgba(c: P, r: f64, g: f64, b: f64, a: f64);
    pub fn cairo_arc(c: P, x: f64, y: f64, r: f64, a: f64, b: f64);
    pub fn cairo_close_path(c: P);
    pub fn cairo_fill(c: P);
    pub fn cairo_arc_negative(c: P, x: f64, y: f64, r: f64, a: f64, b: f64);
    pub fn cairo_scale(c: P, x: f64, y: f64);
    pub fn cairo_translate(c: P, x: f64, y: f64);
    pub fn gdk_event_get_scroll_deltas(e: P, x: *mut f64, y: *mut f64) -> i32;
    pub fn gdk_event_get_scroll_direction(e: P, v: *mut i32) -> i32;
    pub fn cairo_new_path(c: P);
    pub fn cairo_line_to(c: P, x: f64, y: f64);
    pub fn cairo_move_to(c: P, x: f64, y: f64);
    pub fn cairo_save(c: P);
    pub fn cairo_restore(c: P);
    pub fn cairo_clip(c: P);
    pub fn cairo_push_group(c: P);
    pub fn cairo_pop_group_to_source(c: P);
    pub fn cairo_paint_with_alpha(c: P, a: f64);
    pub fn cairo_image_surface_create(t: i32, w: i32, h: i32) -> P;
    pub fn cairo_create(s: P) -> P;
    pub fn cairo_surface_write_to_png(s: P, path: S) -> i32;
    pub fn cairo_destroy(c: P);
    pub fn cairo_surface_destroy(s: P);
    pub fn pango_cairo_create_layout(c: P) -> P;
    pub fn pango_font_description_from_string(s: S) -> P;
    pub fn pango_layout_set_font_description(l: P, f: P);
    pub fn pango_layout_set_text(l: P, s: S, n: i32);
    pub fn pango_layout_set_width(l: P, n: i32);
    pub fn pango_layout_set_ellipsize(l: P, n: i32);
    pub fn pango_layout_set_alignment(l: P, n: i32);
    pub fn pango_cairo_show_layout(c: P, l: P);
    pub fn pango_font_description_free(f: P);
    pub fn g_object_unref(o: P);
}
#[repr(C)]
pub struct Mask {
    pub device: i32,
    pub len: i32,
    pub bits: *mut u8,
}
extern "C" {
    pub fn XOpenDisplay(name: S) -> P;
    pub fn XCloseDisplay(d: P) -> i32;
    pub fn XDefaultRootWindow(d: P) -> usize;
    pub fn XIQueryVersion(d: P, major: *mut i32, minor: *mut i32) -> i32;
    pub fn XISelectEvents(d: P, w: usize, m: *mut Mask, n: i32) -> i32;
    pub fn XPending(d: P) -> i32;
    pub fn XNextEvent(d: P, e: *mut usize) -> i32;
    pub fn XFlush(d: P) -> i32;
    pub fn gdk_display_get_default() -> P;
    pub fn gdk_display_get_default_seat(d: P) -> P;
    pub fn gdk_seat_get_pointer(s: P) -> P;
    pub fn gdk_device_get_window_at_position(d: P, x: *mut i32, y: *mut i32) -> P;
    pub fn gtk_widget_get_window(w: P) -> P;
    pub fn gdk_cairo_region_create_from_surface(s: P) -> P;
}
extern "C" {
    pub fn gdk_device_get_position(device: P, screen: *mut P, x: *mut i32, y: *mut i32);
    pub fn cairo_region_contains_point(region: P, x: i32, y: i32) -> i32;
}
extern "C" {
    pub fn cairo_new_sub_path(c: P);
    pub fn cairo_set_line_cap(c: P, v: i32);
    pub fn cairo_set_line_join(c: P, v: i32);
    pub fn cairo_set_line_width(c: P, w: f64);
    pub fn cairo_stroke(c: P);
    pub fn cairo_curve_to(c: P, x: f64, y: f64, x1: f64, y1: f64, x2: f64, y2: f64);
}

extern "C" {
    pub fn gdk_pixbuf_new_from_file_at_scale(path: S, w: i32, h: i32, preserve: i32, error: P)
        -> P;
    pub fn gdk_cairo_set_source_pixbuf(c: P, pix: P, x: f64, y: f64);
    pub fn g_filename_from_uri(uri: S, host: P, error: P) -> *mut i8;
    pub fn g_free(p: P);
    pub fn gtk_icon_theme_get_default() -> P;
    pub fn gtk_icon_theme_load_icon(theme: P, name: S, size: i32, flags: i32, error: P) -> P;
}
extern "C" {
    pub fn gtk_widget_create_pango_layout(w: P, text: S) -> P;
    pub fn pango_layout_set_wrap(layout: P, mode: i32);
    pub fn pango_layout_get_iter(layout: P) -> P;
    pub fn pango_layout_iter_get_index(iter: P) -> i32;
    pub fn pango_layout_iter_next_line(iter: P) -> i32;
    pub fn pango_layout_iter_free(iter: P);
}
extern "C" {
    pub fn cairo_pop_group(c: P) -> P;
    pub fn cairo_mask(c: P, p: P);
    pub fn cairo_set_source(c: P, p: P);
    pub fn cairo_pattern_destroy(p: P);
}
extern "C" {
    pub fn gtk_window_resize(w: P, width: i32, height: i32);
}
