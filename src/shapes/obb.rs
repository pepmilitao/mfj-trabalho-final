#![allow(dead_code)]

use raylib::{drawing::RaylibDraw, ffi::Rectangle};

use crate::{draw::RaylibShapeDrawing, vetor2::Vetor2};

#[derive(Debug, Clone, Copy)]
pub struct OBB2 {
    pub center: Vetor2,
    pub extends: Vetor2,
    pub u: Vetor2,
    pub v: Vetor2,
}

impl OBB2 {
    pub const fn new(center: Vetor2, extends: Vetor2, matrix: (Vetor2, Vetor2)) -> Self {
        let (u, v) = matrix;
        Self {
            center,
            extends,
            u,
            v,
        }
    }

    pub fn new_into(
        center: impl Into<Vetor2>,
        extends: impl Into<Vetor2>,
        matrix: impl Into<(Vetor2, Vetor2)>,
    ) -> Self {
        Self::new(center.into(), extends.into(), matrix.into())
    }
}

impl Default for OBB2 {
    fn default() -> Self {
        Self {
            center: Vetor2::ZERO,
            extends: Vetor2::ONE,
            u: Vetor2::RIGHT,
            v: Vetor2::DOWN,
        }
    }
}

impl RaylibShapeDrawing for OBB2 {
    fn draw(self, d: &mut raylib::prelude::RaylibDrawHandle, color: raylib::prelude::Color) {
        let rotation = self.u.angle_to(Vetor2::RIGHT).to_degrees();
        let origin = self.extends * 0.5;
        let pos = self.center - origin;
        let size = self.extends * 2.0;
        let rec = Rectangle::new(pos.x, pos.y, size.x, size.y);
        d.draw_rectangle_pro(rec, origin, rotation, color);
    }

    fn draw_lines(self, d: &mut raylib::prelude::RaylibDrawHandle, color: raylib::prelude::Color) {
        // d.draw_line_strip(points, color);
        todo!()
    }
}
