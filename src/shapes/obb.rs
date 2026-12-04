#![allow(dead_code)]

use raylib::{
    drawing::RaylibDraw,
    ffi::{Rectangle, Vector2},
};

use crate::prelude::*;

#[derive(Debug, Clone, Copy)]
pub struct OBB2 {
    pub center: Vetor2,
    pub extents: Vetor2,
    pub u: Vetor2,
    pub v: Vetor2,
}

impl OBB2 {
    #[inline]
    pub fn new(center: Vetor2, extents: Vetor2, matrix: (Vetor2, Vetor2)) -> Self {
        let (u, v) = (matrix.0.normalize(), matrix.1.normalize());
        Self {
            center,
            extents,
            u,
            v,
        }
    }

    #[inline]
    pub fn new_into(
        center: impl Into<Vetor2>,
        sizes: impl Into<Vetor2>,
        matrix: impl Into<(Vetor2, Vetor2)>,
    ) -> Self {
        Self::new(center.into(), sizes.into(), matrix.into())
    }
}

impl Default for OBB2 {
    #[inline]
    fn default() -> Self {
        Self {
            center: Vetor2::ZERO,
            extents: Vetor2::ONE,
            u: Vetor2::RIGHT,
            v: Vetor2::UP,
        }
    }
}

impl Collider for OBB2 {
    #[inline]
    fn size(&self) -> Vetor2 {
        self.extents * 2.0
    }

    #[inline]
    fn center(&self) -> Vetor2 {
        self.center
    }

    fn project(&self, axis: Vetor2) -> (f32, f32) {
        let center_p = self.center().dot(axis);
        let extends_p = self.extents.dot(self.u).abs() * axis.dot(self.u).abs()
            + self.extents.dot(self.v).abs() * axis.dot(self.v).abs();
        // min, max
        (center_p - extends_p, center_p + extends_p)
    }

    fn edges(&self) -> Vec<Line> {
        let right = self.u * self.extents.x;
        let up = -self.v * self.extents.y;
        let e1 = self.center() + up - right;
        let e2 = self.center() + up + right;
        let e3 = self.center() - up + right;
        let e4 = self.center() - up - right;
        vec![
            Line::new(e1, e2),
            Line::new(e2, e3),
            Line::new(e3, e4),
            Line::new(e4, e1),
        ]
    }

    #[inline]
    fn sat_axes(&self, rhs: impl Collider + Copy) -> Vec<Vetor2> {
        let _ = rhs;
        vec![self.u, self.v]
    }

    #[inline]
    fn set_center(&mut self, pos: impl Into<Vetor2>) {
        self.center = pos.into();
    }
}

impl CollidesWith for OBB2 {}

impl CollidesWith<Circle> for OBB2 {}

impl CollidesWith<AABB2> for OBB2 {}

impl RaylibShapeDrawing for OBB2 {
    fn draw(self, d: &mut raylib::prelude::RaylibDrawHandle, color: raylib::prelude::Color) {
        let rotation = self.u.angle_to(Vetor2::RIGHT).to_degrees();
        let origin = self.extents * 0.5;
        let pos = self.center - origin;
        let size = self.extents * 2.0;
        let rec = Rectangle::new(pos.x, pos.y, size.x, size.y);
        d.draw_rectangle_pro(rec, origin, rotation, color);
    }

    fn draw_lines(self, d: &mut raylib::prelude::RaylibDrawHandle, color: raylib::prelude::Color) {
        let edges = self.edges();
        let (e1, e2) = edges[0].into();
        let (e3, e4) = edges[2].into();
        let points = [
            Vector2::from(e1),
            Vector2::from(e2),
            Vector2::from(e3),
            Vector2::from(e4),
            Vector2::from(e1),
        ];
        d.draw_line_strip(&points, color);
    }
}
