fn main() {
    for lib in [
        "X11.so.6",
        "Xcomposite.so.1",
        "Xi.so.6",
        "gtk-3.so.0",
        "gdk-3.so.0",
        "gdk_pixbuf-2.0.so.0",
        "gobject-2.0.so.0",
        "glib-2.0.so.0",
        "cairo.so.2",
        "pango-1.0.so.0",
        "pangocairo-1.0.so.0",
    ] {
        println!("cargo:rustc-link-arg=-l:lib{lib}");
    }
}
