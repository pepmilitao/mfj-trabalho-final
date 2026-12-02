#![allow(dead_code)]
use raylib::{drawing::RaylibDraw, ffi::Rectangle};

use crate::{
    draw::RaylibShapeDrawing,
    shapes::{Circle, Collider, CollidesWith, Line},
    vetor2::Vetor2,
};

#[derive(Debug, Clone, Copy, Default)]
pub struct AABB2 {
    pub min: Vetor2,
    pub max: Vetor2,
}

impl AABB2 {
    pub const UNIT: Self = Self::new(Vetor2::ZERO, Vetor2::ONE);

    pub const fn new(p1: Vetor2, p2: Vetor2) -> Self {
        let min = Vetor2::new(p1.x.min(p2.x), p1.y.min(p2.y));
        let max = Vetor2::new(p1.x.max(p2.x), p1.y.max(p2.y));
        Self { min, max }
    }

    pub fn new_into(p1: impl Into<Vetor2>, p2: impl Into<Vetor2>) -> Self {
        Self::new(p1.into(), p2.into())
    }

    pub fn width(self) -> f32 {
        self.max.x - self.min.x
    }

    pub fn height(self) -> f32 {
        self.max.y - self.min.y
    }
}

impl From<AABB2> for Rectangle {
    fn from(value: AABB2) -> Self {
        let AABB2 { min, max } = value;
        Self {
            x: min.x,
            y: min.y,
            width: (max - min).x,
            height: (max - min).y,
        }
    }
}

impl Collider for AABB2 {
    fn center(&self) -> Vetor2 {
        self.min + (self.max - self.min) * 0.5
    }

    fn edges(&self) -> Vec<Line> {
        let (e1, e2) = (self.min, self.min + Vetor2::RIGHT * self.width());
        let (e3, e4) = (self.max, self.max + Vetor2::LEFT * self.width());
        vec![
            Line::new(e1, e2),
            Line::new(e2, e3),
            Line::new(e3, e4),
            Line::new(e4, e1),
        ]
    }

    fn size(&self) -> Vetor2 {
        self.max - self.min
    }

    fn project(&self, axis: Vetor2) -> (f32, f32) {
        let extents = (self.max - self.min) * 0.5;
        let center_p = self.center().dot(axis);
        let extents_p =
            extents.x * axis.dot(Vetor2::RIGHT).abs() + extents.y * axis.dot(Vetor2::DOWN).abs();
        // min, max
        (center_p - extents_p, center_p + extents_p)
    }

    fn sat_axes(&self, rhs: impl Collider + Copy) -> Vec<Vetor2> {
        let _ = rhs;
        vec![Vetor2::RIGHT, Vetor2::DOWN]
    }

    fn set_center(&mut self, pos: impl Into<Vetor2>) {
        let size = self.size();
        let pos: Vetor2 = pos.into();
        self.min = pos - size * 0.5;
        self.max = pos + size * 0.5;
    }
}

impl CollidesWith for AABB2 {
    fn collides_with(self, rhs: Self) -> bool {
        !(self.max.x < rhs.min.x
            || self.max.y < rhs.min.y
            || self.min.x > rhs.max.x
            || self.min.y > rhs.max.y)
    }
}

impl CollidesWith<Circle> for AABB2 {}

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
