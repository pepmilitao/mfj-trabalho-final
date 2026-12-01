#![allow(dead_code)]

use crate::{shapes::CollidesWith, vetor2::Vetor2};

#[derive(Clone, Copy, Default)]
pub struct Circle2 {
    pub center: Vetor2,
    pub radius: f32,
}

impl Circle2 {
    pub const UNIT: Self = Self::new(Vetor2::ZERO, 1.);

    pub const fn new(center: Vetor2, radius: f32) -> Self {
        Self { center, radius }
    }

    pub fn is_degenerate(self) -> bool {
        self.radius <= 1e-6
    }
}

impl CollidesWith for Circle2 {
    fn collides_with(self, rhs: Self) -> bool {
        let degenerate = self.is_degenerate() || rhs.is_degenerate();
        let distance = (rhs.center - self.center).mag();
        !degenerate && distance <= self.radius + rhs.radius
    }
}
