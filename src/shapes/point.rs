#![allow(dead_code)]

use raylib::drawing::RaylibDraw;

use crate::{
    draw::RaylibShapeDrawing,
    shapes::{AABB2, Circle, Collider, OBB2},
    vetor2::Vetor2,
};

pub trait IsInCollider<Rhs: Collider + Copy> {
    fn is_in(self, rhs: Rhs) -> bool;
}

// #[derive(Debug, Clone, Copy, Default)]
pub type Point = Vetor2;

impl IsInCollider<Circle> for Point {
    fn is_in(self, rhs: Circle) -> bool {
        (self - rhs.center()).mag_square() <= rhs.radius * rhs.radius
    }
}

impl IsInCollider<AABB2> for Point {
    fn is_in(self, rhs: AABB2) -> bool {
        let AABB2 { min, max } = rhs;
        !(min.x > self.x || min.y > self.y || max.x < self.x || max.y < self.y)
    }
}

impl IsInCollider<OBB2> for Point {
    fn is_in(self, rhs: OBB2) -> bool {
        let st = self - rhs.center;
        let nv = Vetor2::new(
            st.dot(rhs.u),
            st.dot(rhs.v),
        );
        let (min, max) = (-rhs.extents, rhs.extents);
        !(min.x > nv.x || min.y > nv.y || max.x < nv.x || max.y < nv.y)
    }
}

impl RaylibShapeDrawing for Point {
    #[inline]
    fn draw(self, d: &mut raylib::prelude::RaylibDrawHandle, color: raylib::prelude::Color) {
        self.draw_lines_ex(d, 2., color);
    }

    #[inline]
    fn draw_lines(self, d: &mut raylib::prelude::RaylibDrawHandle, color: raylib::prelude::Color) {
        self.draw_lines_ex(d, 2., color);
    }

    #[inline]
    fn draw_lines_ex(
        self,
        d: &mut raylib::prelude::RaylibDrawHandle,
        line_thick: f32,
        color: raylib::prelude::Color,
    ) {
        d.draw_circle_v(self, line_thick, color);
    }
}
