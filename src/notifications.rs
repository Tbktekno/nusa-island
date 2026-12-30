use super::*;
pub struct Note {
    pub app: String,
    pub title: String,
    icon: String,
    body: String,
    at: Instant,
    read: bool,
}
impl Note {
    pub fn new(app: &str, icon: &str, title: &str, body: &str) -> Self {
        Self {
            app: app.into(),
            icon: icon.into(),
            title: title.into(),
            body: body.into(),
            at: Instant::now(),
            read: false,
        }
    }
}
impl Default for Inbox {
    fn default() -> Self {
        Self {
            art: null_mut(),
            wrapped: vec![],
            detail: None,
            unread: false,
        }
    }
}
pub struct Inbox {
    pub unread: bool,
    detail: Option<usize>,
    art: P,
    wrapped: Vec<String>,
}
impl Drop for Inbox {
    fn drop(&mut self) {
        self.clear()
    }
}
impl Inbox {
    fn clear(&mut self) {
        if !self.art.is_null() {
            unsafe { g_object_unref(self.art) }
            self.art = null_mut()
        }
    }
}
fn age(s: u64) -> String {
    match s {
        0..=59 => "Baru saja".into(),
        60..=3599 => format!("{} mnt lalu", s / 60),
        _ => format!("{} jam lalu", s / 3600),
    }
}
pub fn current(a: &App) -> Option<usize> {
    a.notes
        .iter()
        .enumerate()
        .filter(|(_, n)| !a.inbox.unread || !n.read)
        .nth(a.page)
        .map(|(i, _)| i)
}
fn count(a: &App) -> usize {
    a.notes
        .iter()
        .filter(|n| !a.inbox.unread || !n.read)
        .count()
}
pub fn reset(a: &mut App) {
    a.inbox.clear();
    a.inbox.wrapped.clear();
    a.inbox.detail = None;
    if a.page >= count(a) {
        a.page = 0
    }
    let Some(i) = current(a) else { return };
    if a.w.is_null() {
        return;
    }
    let n = &a.notes[i];
    for key in [&n.icon, &n.app.to_lowercase()] {
        if key.is_empty() || key.contains('/') {
            continue;
        }
        if let Ok(name) = CString::new(key.as_str()) {
            unsafe {
                a.inbox.art = gtk_icon_theme_load_icon(
                    gtk_icon_theme_get_default(),
                    name.as_ptr(),
                    26,
                    16,
                    null_mut(),
                )
            }
            if !a.inbox.art.is_null() {
                break;
            }
        }
    }
}
fn lines(w: P, n: &Note) -> Vec<String> {
    let mut text = n.title.clone();
    if !n.body.is_empty() {
        text.push_str(" · ");
        text.push_str(&n.body)
    }
    let Ok(value) = CString::new(text.as_str()) else {
        return vec![];
    };
    unsafe {
        let layout = gtk_widget_create_pango_layout(w, value.as_ptr());
        let font = pango_font_description_from_string(c"Sans 13px".as_ptr());
        pango_layout_set_font_description(layout, font);
        pango_font_description_free(font);
        pango_layout_set_width(layout, 378 * 1024);
        pango_layout_set_wrap(layout, 2);
        let iter = pango_layout_get_iter(layout);
        let mut offsets = vec![0];
        while pango_layout_iter_next_line(iter) != 0 {
            offsets.push(pango_layout_iter_get_index(iter) as usize)
        }
        pango_layout_iter_free(iter);
        g_object_unref(layout);
        offsets.push(text.len());
        offsets
            .windows(2)
            .filter_map(|r| text.get(r[0]..r[1]).map(|s| s.trim().to_owned()))
            .collect()
    }
}
pub fn click(a: &mut App, x: f64, y: f64) {
    let i = current(a);
    if (122. ..160.).contains(&y) {
        match x as i32 {
            45..=234 => {
                a.inbox.unread = !a.inbox.unread;
                a.page = 0
            }
            245..=335 => a.quiet = !a.quiet,
            341..=431 => {
                if let Some(i) = i {
                    visual::press(a, (341., 123., 90., 34.));
                    a.notes.remove(i);
                }
            }
            437..=540 => {
                if !a.notes.is_empty() {
                    visual::press(a, (437., 123., 90., 34.))
                }
                a.notes.clear()
            }
            _ => return,
        }
    } else if (44. ..111.).contains(&y) {
        let Some(i) = i else { return };
        if x >= 490. {
            a.notes[i].read = true;
            if !a.inbox.unread {
                a.page += 1
            }
        } else {
            let next = a.inbox.detail.map_or(0, |p| p + 1);
            if next == 0 {
                a.inbox.wrapped = lines(a.w, &a.notes[i]);
            }
            if next * 3 < a.inbox.wrapped.len() {
                a.inbox.detail = Some(next);
                return;
            }
            a.notes[i].read = true;
        }
    } else {
        return;
    }
    reset(a);
}
pub unsafe fn draw(c: P, a: &App, k: Color) {
    let n = count(a);
    let status = if a.quiet { (1., 0.74, 0.28) } else { k };
    if a.inbox.art.is_null() {
        icon(c, Glyph::Bell, 66., 76., status)
    } else {
        cairo_save(c);
        gdk_cairo_set_source_pixbuf(c, a.inbox.art, 53., 63.);
        cairo_paint(c);
        cairo_restore(c)
    }
    if let Some(i) = current(a) {
        let note = &a.notes[i];
        if !note.read {
            pill(c, 77., 55., 6., 6., 3., (0.34, 0.77, 1.), 1.)
        }
        if let Some(p) = a.inbox.detail {
            let all = &a.inbox.wrapped;
            for (row, line) in all.iter().skip(3 * p).take(3).enumerate() {
                label(
                    c,
                    94.,
                    49. + 18. * row as f64,
                    390,
                    line,
                    visual::CAPTION,
                    WHITE,
                    false,
                )
            }
            label(
                c,
                493.,
                49.,
                52,
                &format!("{}/{}", p + 1, all.len().div_ceil(3)),
                "Sans 11px",
                MUTED,
                true,
            );
        } else {
            label(c, 94., 52., 260, &note.app, "Sans Medium 13px", k, false);
            label(
                c,
                355.,
                52.,
                130,
                &age(note.at.elapsed().as_secs()),
                "Sans 12px",
                MUTED,
                true,
            );
            label(
                c,
                94.,
                75.,
                390,
                &note.title,
                "Sans Semi-Bold 16px",
                WHITE,
                false,
            );
        }
        label(c, 492., 66., 52, "›", "Sans Bold 20px", k, true);
    } else {
        label(
            c,
            96.,
            67.,
            440,
            if a.offline {
                "Akses D-Bus tidak tersedia"
            } else if a.quiet {
                "Penerimaan dijeda"
            } else if a.inbox.unread {
                "Semua sudah dibaca"
            } else {
                "Belum ada notifikasi baru"
            },
            visual::BODY,
            MUTED,
            false,
        );
    }
    visual::separator(c, a);
    let filter = if a.inbox.unread {
        "Belum dibaca"
    } else {
        "Semua"
    };
    label(
        c,
        52.,
        132.,
        181,
        &format!("{filter} · {n}  ▾"),
        visual::BUTTON,
        WHITE,
        false,
    );
    if a.quiet {
        pill(c, 245., 124., 90., 32., 16., status, 0.17)
    }
    for (x, t) in [
        (245., if a.quiet { "Ⅱ Lanjut" } else { "Jeda" }),
        (341., "Hapus"),
        (437., "Kosongkan"),
    ] {
        label(
            c,
            x,
            132.,
            90,
            t,
            visual::BUTTON,
            if x == 245. { status } else { WHITE },
            true,
        )
    }
}
#[test]
fn relative() {
    assert_eq!(age(59), "Baru saja");
    assert_eq!(age(120), "2 mnt lalu");
    assert_eq!(age(3600), "1 jam lalu")
}
