use lalgebra_scalar::Scalar;
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Vector<T: Scalar>(pub Vec<T>);

use std::ops::{Add, Mul};

impl<T: Scalar + Add<Output = T> + Clone> Add for Vector<T> {
    type Output = Vector<T>;
    fn add(self, other: Self) -> Self::Output {
        if self.0.len() != other.0.len() {
            panic!("not same length!")
        }
        let mut res = vec![];
        for i in 0..self.0.len() {
            let a = self.0[i].clone();
            let b = other.0[i].clone();
            res.push(a + b);
        }
        Vector(res)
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
