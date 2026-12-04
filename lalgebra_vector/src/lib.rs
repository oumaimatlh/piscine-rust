
use std::ops::{Add, Mul};

pub trait Scalar: Sized + Add<Output = Self> + Mul<Output = Self> {
    fn zero() -> Self;
}

impl Scalar for i32 {
    fn zero() -> Self { 0 }
}

impl Scalar for i64 {
    fn zero() -> Self { 0 }
}

impl Scalar for u32 {
    fn zero() -> Self { 0 }
}

impl Scalar for u64 {
    fn zero() -> Self { 0 }
}

impl Scalar for f32 {
    fn zero() -> Self { 0.0 }
}

impl Scalar for f64 {
    fn zero() -> Self { 0.0 }
}

#[derive(Debug, PartialEq)]
pub struct Vector<T: Scalar>(pub Vec<T>);

impl<T: Scalar> Add for Vector<T> {
    type Output = Option<Vector<T>>;

    fn add(self, rhs: Self) -> Self::Output {
        if self.0.len() != rhs.0.len() {
            return None;
        }

        let result = self.0
            .into_iter()
            .zip(rhs.0)
            .map(|(a, b)| a + b)
            .collect();

        Some(Vector(result))
    }
}

impl<T: Scalar> Vector<T> {
    pub fn dot(self, rhs: Self) -> Option<T> {
        if self.0.len() != rhs.0.len() {
            return None;
        }

        let result = self.0
            .into_iter()
            .zip(rhs.0)
            .fold(T::zero(), |sum, (a, b)| sum + a * b);

        Some(result)
    }
}
