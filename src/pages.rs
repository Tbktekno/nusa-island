use super::*;
pub const KEYS: [&str; 6] = [
    "music",
    "notifications",
    "connections",
    "system",
    "quick_controls",
    "weather",
];
pub const NAMES: [&str; 6] = [
    "Musik",
    "Notifikasi",
    "Koneksi",
    "Sistem",
    "Kontrol cepat",
    "Cuaca",
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pages(pub [bool; 6]);
impl Pages {
    pub fn ids(self) -> impl Iterator<Item = usize> {
        (0..6).filter(move |&i| self.0[i])
    }
    pub fn len(self) -> usize {
        self.ids().count()
    }
    pub fn toggle(&mut self, i: usize) {
        if !self.0[i] || self.len() > 1 {
            self.0[i] = !self.0[i]
        }
    }
    pub fn resolve(self, id: usize) -> usize {
        if self.0[id] {
            id
        } else {
            self.at(0)
        }
    }
    pub fn at(self, n: usize) -> usize {
        self.ids()
            .nth(n)
            .unwrap_or_else(|| self.ids().last().unwrap_or(0))
    }
    pub fn pos(self, id: usize) -> f64 {
        self.ids().take_while(|&v| v < id).count() as f64
    }
    pub fn next(self, id: usize, right: bool) -> usize {
        self.at(controls::next(self.pos(id) as usize, right, self.len()))
    }
    pub fn left(self) -> f64 {
        300. - 14. * self.len() as f64
    }
    pub fn palette(self, color: Color, slide: f64) -> (Color, Color) {
        let i = slide.floor() as usize;
        let (bg, k) = theme(color, self.at(i) as f64);
        let (other, t) = theme(color, self.at(i + 1) as f64);
        (mix(bg, other, slide.fract()), mix(k, t, slide.fract()))
    }
}
#[test]
fn sparse() {
    let mut p = Pages([true, false, false, false, true, false]);
    assert_eq!(p.next(0, true), 4);
    assert_eq!(p.next(4, false), 0);
    assert_eq!(p.resolve(1), 0);
    p.toggle(0);
    p.toggle(4);
    assert_eq!(p.len(), 1);
    assert_eq!(p.next(4, true), 4);
    assert_eq!(p.left(), 286.)
}

#[test]
fn all_combinations() {
    for mask in 1..64 {
        let p = Pages(std::array::from_fn(|i| mask & (1 << i) != 0));
        for (pos, id) in p.ids().enumerate() {
            assert_eq!(p.at(pos), id);
            assert_eq!(p.pos(id), pos as f64);
            assert_eq!(p.next(id, true), p.at(pos + 1));
            assert_eq!(p.next(id, false), p.at(pos.saturating_sub(1)));
            assert_eq!(p.palette(WHITE, pos as f64), theme(WHITE, id as f64));
        }
    }
}
