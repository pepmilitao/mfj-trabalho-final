#![allow(dead_code)]

use raylib::drawing::RaylibDraw;

use crate::{
    draw::RaylibShapeDrawing,
    shapes::{AABB2, Collider, CollidesWith, Line},
    vetor2::Vetor2,
};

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

    pub fn sanitized_axis(self, point: Vetor2) -> Option<Vetor2> {
        if self.center == point {
            None
        } else {
            Some((self.center - point).normalize())
        }
    }

    pub fn closest_point_on_line(&self, line: Line) -> Vetor2 {
        let line_dr = line.p2 - line.p1;
        let ac = self.center - line.p1;
        let t = (ac.dot(line_dr) / line_dr.mag_square()).clamp(0.0, 1.0);
        line.p1 + line_dr * t
    }
}

impl Collider for Circle {
    fn center(&self) -> Vetor2 {
        self.center
    }

    fn edges(&self) -> Vec<crate::prelude::Line> {
        Vec::new()
    }

    fn size(&self) -> Vetor2 {
        Vetor2::new(self.radius, self.radius)
    }

    fn project(&self, axis: Vetor2) -> (f32, f32) {
        let c = self.center.dot(axis);
        (c - self.radius, c + self.radius)
    }

    fn sat_axes(&self, rhs: impl Collider + Copy) -> Vec<Vetor2> {
        let edges = rhs.edges();

        let point = edges
            .into_iter()
            .map(|edge| self.closest_point_on_line(edge))
            .min_by(|p1, p2| {
                let p1_dist = (self.center - *p1).mag_square();
                let p2_dist = (self.center - *p2).mag_square();
                p1_dist.total_cmp(&p2_dist)
            })
            .unwrap_or(rhs.center());
        if let Some(axis) = self.sanitized_axis(point) {
            vec![axis]
        } else {
            Vec::new()
        }
    }

    fn set_center(&mut self, pos: impl Into<Vetor2>) {
        self.center = pos.into();
    }
}

impl CollidesWith for Circle {
    fn collides_with(self, rhs: Self) -> bool {
        let degenerate = self.is_degenerate() || rhs.is_degenerate();
        let distance = (rhs.center - self.center).mag();
        !degenerate && distance <= self.radius + rhs.radius
    }
}

impl CollidesWith<AABB2> for Circle {}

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
