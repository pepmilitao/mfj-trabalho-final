mod circle;

pub use circle::*;

pub trait CollidesWith<Rhs: Copy = Self> {
    fn collides_with(self, rhs: Rhs) -> bool;
}
