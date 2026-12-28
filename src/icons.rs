// Generated from icons/icons.json by icons/paths.py
use super::*;
pub enum Glyph {
    Wifi,
    Bluetooth,
    Mic,
    Sun,
    Heat,
    Chip,
    Memory,
    Bell,
}
pub unsafe fn icon(c: P, g: Glyph, x: f64, y: f64, k: Color) {
    cairo_save(c);
    cairo_translate(c, x - 12., y - 12.);
    ink(c, k, 1.);
    cairo_new_path(c);
    cairo_set_line_cap(c, 1);
    cairo_set_line_join(c, 1);
    cairo_set_line_width(c, 1.75);
    match g {
        Glyph::Wifi => {
            cairo_move_to(c, 3.0, 8.0);
            cairo_curve_to(c, 8.0, 3.0, 16.0, 3.0, 21.0, 8.0);
            cairo_move_to(c, 6.0, 12.0);
            cairo_curve_to(c, 9.0, 8.5, 15.0, 8.5, 18.0, 12.0);
            cairo_move_to(c, 9.0, 15.5);
            cairo_curve_to(c, 10.5, 14.0, 13.5, 14.0, 15.0, 15.5);
            cairo_move_to(c, 12.0, 19.0);
            cairo_line_to(c, 12.0, 19.3);
        }
        Glyph::Bluetooth => {
            cairo_move_to(c, 6.0, 7.0);
            cairo_line_to(c, 17.5, 17.5);
            cairo_line_to(c, 11.0, 21.0);
            cairo_line_to(c, 11.0, 3.0);
            cairo_line_to(c, 17.5, 6.5);
            cairo_line_to(c, 6.0, 17.0);
        }
        Glyph::Mic => {
            cairo_move_to(c, 9.0, 6.0);
            cairo_curve_to(c, 9.0, 2.0, 15.0, 2.0, 15.0, 6.0);
            cairo_line_to(c, 15.0, 11.0);
            cairo_curve_to(c, 15.0, 15.0, 9.0, 15.0, 9.0, 11.0);
            cairo_close_path(c);
            cairo_move_to(c, 5.0, 11.0);
            cairo_curve_to(c, 5.0, 20.0, 19.0, 20.0, 19.0, 11.0);
            cairo_move_to(c, 12.0, 18.0);
            cairo_line_to(c, 12.0, 21.0);
        }
        Glyph::Sun => {
            cairo_move_to(c, 12.0, 3.0);
            cairo_line_to(c, 12.0, 4.5);
            cairo_move_to(c, 12.0, 19.5);
            cairo_line_to(c, 12.0, 21.0);
            cairo_move_to(c, 3.0, 12.0);
            cairo_line_to(c, 4.5, 12.0);
            cairo_move_to(c, 19.5, 12.0);
            cairo_line_to(c, 21.0, 12.0);
            cairo_move_to(c, 5.5, 5.5);
            cairo_line_to(c, 6.5, 6.5);
            cairo_move_to(c, 17.5, 17.5);
            cairo_line_to(c, 18.5, 18.5);
            cairo_move_to(c, 5.5, 18.5);
            cairo_line_to(c, 6.5, 17.5);
            cairo_move_to(c, 17.5, 6.5);
            cairo_line_to(c, 18.5, 5.5);
            cairo_new_sub_path(c);
            cairo_arc(c, 12., 12., 4.2, 0., std::f64::consts::TAU);
        }
        Glyph::Heat => {
            cairo_move_to(c, 9.5, 13.0);
            cairo_line_to(c, 9.5, 5.5);
            cairo_curve_to(c, 9.5, 2.2, 14.5, 2.2, 14.5, 5.5);
            cairo_line_to(c, 14.5, 13.0);
            cairo_curve_to(c, 18.0, 16.0, 16.0, 21.0, 12.0, 21.0);
            cairo_curve_to(c, 8.0, 21.0, 6.0, 16.0, 9.5, 13.0);
            cairo_close_path(c);
            cairo_move_to(c, 12.0, 15.0);
            cairo_line_to(c, 12.0, 17.0);
            cairo_move_to(c, 18.0, 6.0);
            cairo_line_to(c, 20.0, 6.0);
            cairo_move_to(c, 18.0, 10.0);
            cairo_line_to(c, 19.0, 10.0);
        }
        Glyph::Chip => {
            cairo_move_to(c, 8.0, 6.0);
            cairo_line_to(c, 16.0, 6.0);
            cairo_curve_to(c, 17.5, 6.0, 18.0, 6.5, 18.0, 8.0);
            cairo_line_to(c, 18.0, 16.0);
            cairo_curve_to(c, 18.0, 17.5, 17.5, 18.0, 16.0, 18.0);
            cairo_line_to(c, 8.0, 18.0);
            cairo_curve_to(c, 6.5, 18.0, 6.0, 17.5, 6.0, 16.0);
            cairo_line_to(c, 6.0, 8.0);
            cairo_curve_to(c, 6.0, 6.5, 6.5, 6.0, 8.0, 6.0);
            cairo_close_path(c);
            cairo_move_to(c, 9.0, 3.0);
            cairo_line_to(c, 9.0, 6.0);
            cairo_move_to(c, 15.0, 3.0);
            cairo_line_to(c, 15.0, 6.0);
            cairo_move_to(c, 9.0, 18.0);
            cairo_line_to(c, 9.0, 21.0);
            cairo_move_to(c, 15.0, 18.0);
            cairo_line_to(c, 15.0, 21.0);
            cairo_move_to(c, 3.0, 9.0);
            cairo_line_to(c, 6.0, 9.0);
            cairo_move_to(c, 3.0, 15.0);
            cairo_line_to(c, 6.0, 15.0);
            cairo_move_to(c, 18.0, 9.0);
            cairo_line_to(c, 21.0, 9.0);
            cairo_move_to(c, 18.0, 15.0);
            cairo_line_to(c, 21.0, 15.0);
            cairo_move_to(c, 10.0, 10.0);
            cairo_line_to(c, 14.0, 10.0);
            cairo_line_to(c, 14.0, 14.0);
            cairo_line_to(c, 10.0, 14.0);
            cairo_close_path(c);
        }
        Glyph::Memory => {
            cairo_move_to(c, 3.0, 8.0);
            cairo_curve_to(c, 3.0, 6.0, 4.0, 6.0, 5.0, 6.0);
            cairo_line_to(c, 19.0, 6.0);
            cairo_curve_to(c, 21.0, 6.0, 21.0, 7.0, 21.0, 8.0);
            cairo_line_to(c, 21.0, 16.0);
            cairo_line_to(c, 3.0, 16.0);
            cairo_close_path(c);
            cairo_move_to(c, 7.0, 10.0);
            cairo_line_to(c, 7.0, 12.0);
            cairo_move_to(c, 12.0, 10.0);
            cairo_line_to(c, 12.0, 12.0);
            cairo_move_to(c, 17.0, 10.0);
            cairo_line_to(c, 17.0, 12.0);
            cairo_move_to(c, 6.0, 16.0);
            cairo_line_to(c, 6.0, 19.0);
            cairo_move_to(c, 10.0, 16.0);
            cairo_line_to(c, 10.0, 19.0);
            cairo_move_to(c, 14.0, 16.0);
            cairo_line_to(c, 14.0, 19.0);
            cairo_move_to(c, 18.0, 16.0);
            cairo_line_to(c, 18.0, 19.0);
        }
        Glyph::Bell => {
            cairo_move_to(c, 5.0, 17.0);
            cairo_curve_to(c, 3.0, 17.0, 6.0, 15.0, 6.0, 12.0);
            cairo_line_to(c, 6.0, 10.0);
            cairo_curve_to(c, 6.0, 2.0, 18.0, 2.0, 18.0, 10.0);
            cairo_line_to(c, 18.0, 12.0);
            cairo_curve_to(c, 18.0, 15.0, 21.0, 17.0, 19.0, 17.0);
            cairo_close_path(c);
            cairo_move_to(c, 12.0, 3.0);
            cairo_line_to(c, 12.0, 4.0);
            cairo_move_to(c, 10.0, 20.0);
            cairo_curve_to(c, 11.0, 21.0, 13.0, 21.0, 14.0, 20.0);
        }
    }
    cairo_stroke(c);
    cairo_restore(c);
}
