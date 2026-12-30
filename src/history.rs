use super::*;
use std::collections::VecDeque;
#[derive(Default)]
pub struct History(VecDeque<(f64, [Option<u8>; 2])>);
impl History {
    pub fn push(&mut self, t: f64, v: [Option<u8>; 2]) {
        while self.0.len() >= 60 || self.0.front().is_some_and(|(at, _)| t - at > 60.) {
            self.0.pop_front();
        }
        self.0.push_back((t, v))
    }
    pub unsafe fn draw(&self, c: P, x: f64, i: usize, k: Color) {
        let Some(&(end, _)) = self.0.back() else {
            return;
        };
        cairo_save(c);
        cairo_new_path(c);
        ink(c, k, 0.92);
        cairo_set_line_width(c, visual::STROKE);
        let mut joined = false;
        for (at, v) in &self.0 {
            if let Some(n) = v[i] {
                let pt = x + 92. * (1. - (end - at) / 60.);
                let y = 107. - n as f64 * 0.115;
                if joined {
                    cairo_line_to(c, pt, y)
                } else {
                    cairo_move_to(c, pt, y)
                }
                joined = true;
            } else {
                joined = false
            }
        }
        cairo_stroke(c);
        cairo_restore(c)
    }
}
#[test]
fn bounded() {
    let mut h = History::default();
    for t in 0..80 {
        h.push(t as f64, [None, Some(30)])
    }
    assert_eq!(h.0.len(), 60);
    h.push(150., [None; 2]);
    assert_eq!(h.0.len(), 1)
}
