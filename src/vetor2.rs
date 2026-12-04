use raylib::ffi::Vector2;

use std::{
    fmt::Display,
    ops::{Add, Div, Mul, Neg, Sub},
};

#[derive(Debug, Copy, Clone, Default, PartialEq, PartialOrd)]
pub struct Vetor2 {
    pub x: f32,
    pub y: f32,
}

impl Vetor2 {
    pub const ZERO: Self = Self::new(0., 0.);
    pub const ONE: Self = Self::new(1., 1.);
    pub const RIGHT: Self = Self::new(1., 0.);
    pub const LEFT: Self = Self::new(-1., 0.);
    pub const UP: Self = Self::new(0., -1.);
    pub const DOWN: Self = Self::new(0., 1.);

    #[inline]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    #[inline]
    pub fn from_angle(theta: f32) -> Self {
        Self::new(theta.cos(), theta.sin())
    }

    #[inline]
    pub fn get_point(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    #[inline]
    pub fn mag_square(self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    #[inline]
    pub fn mag(&self) -> f32 {
        self.mag_square().sqrt()
    }

    #[inline]
    pub fn normalize(&self) -> Self {
        let mag = self.mag();
        Self::new(self.x / mag, self.y / mag)
    }

    #[inline]
    pub fn dot(&self, b: Self) -> f32 {
        self.x * b.x + self.y * b.y
    }

    #[inline]
    pub fn cross(&self, v: Self) -> f32 {
        self.x * v.y - self.y * v.x
    }

    #[inline]
    pub fn get_perpendicular(&self) -> Self {
        Self::new(-self.y, self.x)
    }

    #[inline]
    pub fn projection(&self, v: Self) -> Self {
        let a = self.dot(v);
        let b = v.dot(v);
        let l = a / b;
        v * l
    }

    #[inline]
    pub fn projection_normalized(&self, v_normalized: Self) -> Self {
        v_normalized * self.dot(v_normalized)
    }

    pub fn react(&self, n: Self, alpha: f32, beta: f32, is_normalized: bool) -> Self {
        let vn = if is_normalized {
            self.projection_normalized(n)
        } else {
            self.projection(n)
        };
        let vp = *self - vn;
        vp * alpha - vn * beta
    }

    #[inline]
    pub fn slide(&self, n: Self, is_normalized: bool) -> Self {
        self.react(n, 1.0, 0.0, is_normalized)
    }

    #[inline]
    pub fn reflect(&self, n: Self, is_normalized: bool) -> Self {
        self.react(n, 1.0, 1.0, is_normalized)
    }

    pub fn intercepts(&self, a: Vetor2, c: Vetor2, v: Self) -> bool {
        let b = a + *self;
        let d = c + v;
        if self.cross(c - a) * self.cross(d - a) >= 0.0 {
            false
        } else {
            v.cross(a - c) * v.cross(b - c) < 0.0
        }
    }

    #[inline]
    pub fn angle_to(self, rhs: Self) -> f32 {
        f32::atan2(self.y - rhs.y, self.x - rhs.x)
    }

    #[inline]
    pub fn is_parallel(self, rhs: Self) -> bool {
        self.cross(rhs).abs() <= 1e-6
    }

    #[inline]
    pub fn transform_by(self, matrix: (Vetor2, Vetor2)) -> Self {
        let (u, v) = matrix;
        Vetor2::new(u.x * self.x + v.x * self.x, u.y * self.y + v.y * self.y)
    }
}

impl From<Vector2> for Vetor2 {
    fn from(value: Vector2) -> Self {
        Self::new(value.x, value.y)
    }
}

impl From<Vetor2> for Vector2 {
    fn from(value: Vetor2) -> Self {
        let Vetor2 { x, y } = value;
        Self { x, y }
    }
}

impl From<&Vetor2> for Vector2 {
    fn from(value: &Vetor2) -> Self {
        let Vetor2 { x, y } = *value;
        Self { x, y }
    }
}

impl From<(f32, f32)> for Vetor2 {
    fn from(value: (f32, f32)) -> Self {
        let (x, y) = value;
        Self { x, y }
    }
}

// Adição, subtração e negação
impl Add<Self> for Vetor2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::Output::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub<Self> for Vetor2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::Output::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Neg for Vetor2 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::Output::new(-self.x, -self.y)
    }
}

// Multiplicação e divisão por escalar
impl Mul<f32> for Vetor2 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl Mul<Vetor2> for f32 {
    type Output = Vetor2;

    fn mul(self, rhs: Vetor2) -> Self::Output {
        Self::Output::new(rhs.x * self, rhs.y * self)
    }
}

impl Div<f32> for Vetor2 {
    type Output = Self;

    fn div(self, rhs: f32) -> Self::Output {
        Self::Output::new(self.x / rhs, self.y / rhs)
    }
}

impl Div<Vetor2> for f32 {
    type Output = Vetor2;

    fn div(self, rhs: Vetor2) -> Self::Output {
        Self::Output::new(rhs.x / self, rhs.y / self)
    }
}

impl Display for Vetor2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
