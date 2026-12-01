#![allow(dead_code)]
use raylib::{drawing::RaylibDraw, ffi::Rectangle};

use crate::{
    draw::RaylibShapeDrawing,
    shapes::{Circle, CollidesWith},
    vetor2::Vetor2,
};

#[derive(Debug, Clone, Copy, Default)]
pub struct AABB2 {
    pub position: Vetor2,
    pub size: Vetor2,
}

impl AABB2 {
    pub const UNIT: Self = Self::new(Vetor2::ZERO, Vetor2::ONE);

    pub const fn new(position: Vetor2, size: Vetor2) -> Self {
        Self { position, size }
    }

    pub fn new_into(position: impl Into<Vetor2>, size: impl Into<Vetor2>) -> Self {
        Self::new(position.into(), size.into())
    }

    pub fn is_degenerate(self) -> bool {
        self.size.mag_square() <= 1e-12
    }

    pub fn get_corners(self) -> (Vetor2, Vetor2, Vetor2, Vetor2) {
        (
            self.position,
            self.position + Vetor2::RIGHT * self.size.get_x(),
            self.position + self.size,
            self.position + Vetor2::DOWN * self.size.get_y(),
        )
    }

    pub fn get_components(self) -> (f32, f32, f32, f32) {
        (
            self.position.get_x(),
            self.position.get_y(),
            self.size.get_x(),
            self.size.get_y(),
        )
    }
}

impl From<AABB2> for Rectangle {
    fn from(value: AABB2) -> Self {
        let AABB2 { position, size } = value;
        Self {
            x: position.get_x(),
            y: position.get_y(),
            width: size.get_x(),
            height: size.get_y(),
        }
    }
}

impl CollidesWith for AABB2 {
    fn collides_with(self, rhs: Self) -> bool {
        let (sx, sy, sw, sh) = self.get_components();
        let (rx, ry, rw, rh) = rhs.get_components();

        sx + sw < rx || sy + sh < ry || sx > rx + rw || sy > ry + rh
    }
}

impl CollidesWith<Circle> for AABB2 {
    fn collides_with(self, rhs: Circle) -> bool {
        todo!()
    }
}

impl RaylibShapeDrawing for AABB2 {
    fn draw(self, d: &mut raylib::prelude::RaylibDrawHandle, color: raylib::prelude::Color) {
        d.draw_rectangle_rec(self, color);
    }

    fn draw_lines(self, d: &mut raylib::prelude::RaylibDrawHandle, color: raylib::prelude::Color) {
        d.draw_rectangle_lines_ex(self, 2., color);
    }

    fn draw_lines_ex(
        self,
        d: &mut raylib::prelude::RaylibDrawHandle,
        line_thick: f32,
        color: raylib::prelude::Color,
    ) {
        d.draw_rectangle_lines_ex(self, line_thick, color);
    }
}
