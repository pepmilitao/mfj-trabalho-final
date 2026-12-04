mod aabb;
mod circle;
mod line;
mod obb;
mod point;

pub use aabb::*;
pub use circle::*;
pub use line::*;
pub use obb::*;
pub use point::*;

use crate::vetor2::Vetor2;

pub trait Collider
where
    Self: Sized,
{
    fn size(&self) -> Vetor2;

    fn center(&self) -> Vetor2;

    fn project(&self, axis: Vetor2) -> (f32, f32);

    fn edges(&self) -> Vec<Line>;

    fn sat_axes(&self, rhs: impl Collider + Copy) -> Vec<Vetor2>;

    fn set_center(&mut self, pos: impl Into<Vetor2>);
}

pub trait CollidesWith<Rhs: Collider + Copy = Self>
where
    Self: Sized + Collider + Copy,
{
    fn collides_with(self, rhs: Rhs) -> bool {
        let ax = self.sat_axes(rhs);
        let bx = rhs.sat_axes(self);
        let axes = ax.iter().chain(
            bx.iter()
                .filter(|baxis| !ax.iter().any(|aaxis| aaxis.is_parallel(**baxis))),
        );

        !axes.into_iter().any(|axis| {
            let (mina, maxa) = self.project(*axis);
            let (minb, maxb) = rhs.project(*axis);
            maxa < minb || maxb < mina
        })
    }
}
