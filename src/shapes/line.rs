use raylib::drawing::RaylibDraw;

use crate::{draw::RaylibShapeDrawing, vetor2::Vetor2};

#[derive(Copy, Clone)]
pub struct Line {
    pub p1: Vetor2,
    pub p2: Vetor2,
}

impl Line {
    pub const fn new(p1: Vetor2, p2: Vetor2) -> Self {
        Self { p1, p2 }
    }

    pub fn new_into(p1: impl Into<Vetor2>, p2: impl Into<Vetor2>) -> Self {
        Self::new(p1.into(), p2.into())
    }
}

impl From<(Vetor2, Vetor2)> for Line {
    fn from(value: (Vetor2, Vetor2)) -> Self {
        let (p1, p2) = value;
        Self::new(p1, p2)
    }
}

impl From<Line> for (Vetor2, Vetor2) {
    fn from(value: Line) -> Self {
        let Line { p1, p2 } = value;
        (p1, p2)
    }
}

impl RaylibShapeDrawing for Line {
    fn draw(self, d: &mut raylib::prelude::RaylibDrawHandle, color: raylib::prelude::Color) {
        d.draw_line_v(self.p1, self.p2, color);
    }
}
