// use lalgebra_scalar::Scalar;
use std::ops::{Add, Div, Mul, Sub};
pub trait Scalar: Add + Div + Sub + Mul + std::marker::Sized + Clone {
    type Item;
    fn zero() -> Self::Item;
    fn one() -> Self::Item;
}

impl Scalar for u32 {
    type Item = u32;
    fn zero() -> Self::Item {
        0 as u32
    }
    fn one() -> Self::Item {
        1 as u32
    }
}
impl Scalar for u64 {
    type Item = u64;
    fn zero() -> Self::Item {
        0 as u64
    }
    fn one() -> Self::Item {
        1 as u64
    }
}
impl Scalar for i32 {
    type Item = i32;
    fn zero() -> Self::Item {
        0 as i32
    }
    fn one() -> Self::Item {
        1 as i32
    }
}
impl Scalar for i64 {
    type Item = i64;
    fn zero() -> Self::Item {
        0 as i64
    }
    fn one() -> Self::Item {
        1 as i64
    }
}
impl Scalar for f32 {
    type Item = f32;
    fn zero() -> Self::Item {
        0 as f32
    }
    fn one() -> Self::Item {
        1 as f32
    }
}
impl Scalar for f64 {
    type Item = f64;
    fn zero() -> Self::Item {
        0 as f64
    }
    fn one() -> Self::Item {
        1 as f64
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Vector<T: Scalar>(pub Vec<T>);

// use std::ops::{Add, Mul};

impl<T: Scalar + Add<Output = T> + Clone> Add for Vector<T> {
    type Output = Option<Vector<T>>;
    fn add(self, other: Self) -> Option<Vector<T>> {
        if self.0.len() != other.0.len() {
            panic!("not same length!")
        }
        let mut res = vec![];
        for i in 0..self.0.len() {
            let a = self.0[i].clone();
            let b = other.0[i].clone();
            res.push(a + b);
        }
        Some(Vector(res))
    }
}

impl<T: Scalar + Add<Output = T> + Mul<Output = T> + Clone + Default> Vector<T> {
    pub fn new() -> Self {
        Vector(vec![])
    }

    pub fn dot(&self, other: &Self) -> Option<T> {
        if self.0.len() != other.0.len() {
            return None;
        }
        let mut res = T::default();
        for i in 0..self.0.len() {
            let a = self.0[i].clone();
            let b = other.0[i].clone();
            res = res + (a * b);
            // res.push(a * b);
        }
        Some(res)
    }
}
