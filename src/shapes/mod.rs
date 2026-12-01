mod aabb;
mod circle;

pub use aabb::*;
pub use circle::*;

pub trait CollidesWith<Rhs: Copy = Self> {
    fn collides_with(self, rhs: Rhs) -> bool;
}
