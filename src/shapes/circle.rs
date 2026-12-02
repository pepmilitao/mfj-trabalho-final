#![allow(dead_code)]

use raylib::drawing::RaylibDraw;

use crate::{draw::RaylibShapeDrawing, shapes::CollidesWith, vetor2::Vetor2};

#[derive(Debug, Clone, Copy, Default)]
pub struct Circle {
    pub center: Vetor2,
    pub radius: f32,
}

impl Circle {
    pub const UNIT: Self = Self::new(Vetor2::ZERO, 1.);

    pub const fn new(center: Vetor2, radius: f32) -> Self {
        Self { center, radius }
    }

    pub fn new_into(center: impl Into<Vetor2>, radius: f32) -> Self {
        Self::new(center.into(), radius)
    }

    pub fn is_degenerate(self) -> bool {
        self.radius <= 1e-6
    }
}

impl CollidesWith for Circle {
    fn collides_with(self, rhs: Self) -> bool {
        let degenerate = self.is_degenerate() || rhs.is_degenerate();
        let distance = (rhs.center - self.center).mag();
        !degenerate && distance <= self.radius + rhs.radius
    }
}

impl RaylibShapeDrawing for Circle {
    fn draw(self, d: &mut raylib::prelude::RaylibDrawHandle, color: raylib::prelude::Color) {
        let Circle { center, radius } = self;
        d.draw_circle_v(center, radius, color);
    }

    fn draw_lines(self, d: &mut raylib::prelude::RaylibDrawHandle, color: raylib::prelude::Color) {
        let Circle { center, radius } = self;
        d.draw_circle_lines_v(center, radius, color);
    }
}
