use super::*;

// Transfer sole ownership of a finished thumbnail from the decoder to GTK.
pub struct Cover(P);
unsafe impl Send for Cover {}
impl Drop for Cover {
    fn drop(&mut self) {
        unsafe { g_object_unref(self.0) }
    }
}
pub fn load(url: &str) -> Option<Cover> {
    if !url.starts_with("file:///") {
        return None;
    }
    let uri = CString::new(url).ok()?;
    unsafe {
        let raw = g_filename_from_uri(uri.as_ptr(), null_mut(), null_mut());
        if raw.is_null() {
            return None;
        }
        let path = std::ffi::CStr::from_ptr(raw).to_owned();
        g_free(raw.cast());
        let info = std::fs::metadata(path.to_str().ok()?).ok()?;
        if !info.is_file() || info.len() > 8 * 1024 * 1024 {
            return None;
        }
        let pix = gdk_pixbuf_new_from_file_at_scale(path.as_ptr(), 40, 40, 0, null_mut());
        (!pix.is_null()).then(|| Cover(pix))
    }
}
pub unsafe fn cover(c: P, art: &Cover) {
    cairo_save(c);
    cairo_translate(c, 501., 79.);
    cairo_new_path(c);
    cairo_arc(c, 0., 0., 19., 0., std::f64::consts::TAU);
    cairo_clip(c);
    gdk_cairo_set_source_pixbuf(c, art.0, -20., -20.);
    cairo_paint(c);
    cairo_restore(c);
}
pub fn duration(s: &str) -> Option<f64> {
    s.parse::<u64>()
        .ok()
        .filter(|n| *n > 0)
        .map(|n| n as f64 / 1e6)
}
pub fn fraction(x: f64) -> f64 {
    ((x - 54.) / 282.).clamp(0., 1.)
}
fn time(t: f64) -> String {
    let t = t as u64;
    format!("{}:{:02}", t / 60, t % 60)
}
pub fn seek(a: &mut App, f: f64) {
    if let Some((_, len)) = a.m.timing {
        let t = f.clamp(0., 1.) * len;
        a.m.timing = Some((t, len));
        action(
            a.tx.clone(),
            "playerctl",
            vec![
                "-p".into(),
                a.m.id.clone(),
                "position".into(),
                format!("{t:.3}"),
            ],
        );
    }
}
pub fn cycle(a: &mut App) {
    let ids = &a.m.players;
    if let Some(i) = ids.iter().position(|id| *id == a.m.id) {
        let _ = a.select.send(ids[(i + 1) % ids.len()].clone());
    }
}
pub unsafe fn bar(c: P, a: &App, k: Color) {
    if let Some((pos, len)) = a.m.timing {
        let f = a.seeking.unwrap_or((pos / len).clamp(0., 1.));
        pill(c, 54., 106., 282., 3., 1.5, WHITE, visual::track(a) + 0.06);
        if f > 0.01 {
            pill(c, 54., 106., 282. * f, 3., 1.5, k, 1.)
        }
        let r = if a.seeking.is_some() { 5. } else { 3. };
        pill(c, 54. + 282. * f - r, 107.5 - r, 2. * r, 2. * r, r, k, 1.);
        label(
            c,
            345.,
            99.,
            112,
            &format!("{} / {}", time(f * len), time(len)),
            "Sans Medium 12px",
            MUTED,
            true,
        );
    }
}
#[test]
fn timing() {
    assert_eq!(duration("0"), None);
    assert_eq!(duration("62500000"), Some(62.5));
    assert_eq!(time(62.5), "1:02");
    assert_eq!(fraction(500.), 1.);
    assert_eq!(fraction(195.), 0.5);
    assert!(load("https://example.org").is_none())
}
