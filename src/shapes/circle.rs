#![allow(dead_code)]

use raylib::drawing::RaylibDraw;

use crate::prelude::*;

#[derive(Debug, Clone, Copy)]
pub struct Circle {
    pub center: Vetor2,
    pub radius: f32,
}

impl Circle {
    pub const UNIT: Self = Self::new(Vetor2::ZERO, 1.);

    #[inline]
    pub const fn new(center: Vetor2, radius: f32) -> Self {
        Self { center, radius }
    }

    #[inline]
    pub fn new_into(center: impl Into<Vetor2>, radius: f32) -> Self {
        Self::new(center.into(), radius)
    }

    fn from_enclosing(points: &Vec<Vetor2>) -> Self {
        assert!(points.len() > 0, "Nuvem de pontos deve ser maior que zero!");
        let AABB2 { min, max } = AABB2::from_enclosing(points);
        let center = (min + max) / 2.0;
        let radius = points
            .iter()
            .map(|p| (*p - center).mag_square())
            .max_by(f32::total_cmp)
            .unwrap()
            .sqrt();
        Circle::new(center, radius)
    }

    #[inline]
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

impl Default for Circle {
    fn default() -> Self {
        Self::UNIT
    }
}

impl Collider for Circle {
    #[inline]
    fn center(&self) -> Vetor2 {
        self.center
    }

    #[inline]
    fn edges(&self) -> Vec<Line> {
        Vec::new()
    }

    #[inline]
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

    #[inline]
    fn set_center(&mut self, pos: impl Into<Vetor2>) {
        self.center = pos.into();
    }
}

impl CollidesWith for Circle {}

impl CollidesWith<AABB2> for Circle {}

impl CollidesWith<OBB2> for Circle {}

impl RaylibShapeDrawing for Circle {
    #[inline]
    fn draw(self, d: &mut raylib::prelude::RaylibDrawHandle, color: raylib::prelude::Color) {
        let Circle { center, radius } = self;
        d.draw_circle_v(center, radius, color);
    }

    #[inline]
    fn draw_lines(self, d: &mut raylib::prelude::RaylibDrawHandle, color: raylib::prelude::Color) {
        let Circle { center, radius } = self;
        d.draw_circle_lines_v(center, radius, color);
    }
}
