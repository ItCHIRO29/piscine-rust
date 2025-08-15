use lalgebra_scalar::*;
use std::ops::{Add, Mul, Sub};
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

// impl Display<T> for Matrix<T> {
//     pub fn fmt(f: Formatter) {}
// }

impl<T: Scalar<Item = T>> Matrix<T> {
    pub fn new() -> Matrix<T> {
        Matrix(Vec::new())
    }

    pub fn zero(row: usize, col: usize) -> Matrix<T> {
        // let zeros = T::zero();
        Matrix(vec![vec![T::zero(); col]; row])
    }

    pub fn identity(n: usize) -> Matrix<T> {
        // todo!()
        let mut res = Matrix::new();
        for _i in 0..n {
            res.0.push(vec![]);
        }
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    res.0[i].push(T::one());
                } else {
                    res.0[i].push(T::zero());
                }
            }
        }
        res
    }
    pub fn number_of_cols(&self) -> usize {
        self.0[0].len()
    }

    pub fn number_of_rows(&self) -> usize {
        self.0.len()
    }

    pub fn row(&self, n: usize) -> Vec<T> {
        let res = self.0.iter().nth(n).clone();
        res.unwrap().to_vec()
        // vec![]
    }

    pub fn col(&self, n: usize) -> Vec<T> {
        // vec![]
        let mut res: Vec<T> = vec![];
        for i in 0..self.number_of_rows() {
            for j in 0..self.number_of_cols() {
                if j == n {
                    // println!("self.0[j] = {:?}", self.0[j]);
                    res.push(self.0[i][j].clone());
                }
            }
        }
        res
    }
}

impl<T> Add for Matrix<T>
where
    T: Scalar + Add<Output = T> + Clone,
{
    type Output = Option<Matrix<T>>;
    fn add(self, other: Self) -> Self::Output {
        if self.0.len() != other.0.len() {
            return None;
        }
        if self.0.len() == 0 || self.0[0].len() != other.0[0].len() {
            return None;
        }
        let mut res = Vec::new();
        for i in 0..self.0.len() {
            let mut temp = Vec::new();
            for j in 0..self.0[i].len() {
                let temp1 = self.0[i][j].clone() + other.0[i][j].clone();
                temp.push(temp1);
            }
            res.push(temp);
        }
        Some(Matrix(res))
    }
}

impl<T> Sub for Matrix<T>
where
    T: Scalar + Sub<Output = T> + Clone,
{
    type Output = Option<Matrix<T>>;
    fn sub(self, other: Self) -> Self::Output {
        if self.0.len() != other.0.len() {
            return None;
        }
        if self.0.len() == 0 || self.0[0].len() != other.0[0].len() {
            return None;
        }
        let mut res = Vec::new();
        for i in 0..self.0.len() {
            let mut temp = Vec::new();
            for j in 0..self.0[i].len() {
                let temp1 = self.0[i][j].clone() - other.0[i][j].clone();
                temp.push(temp1);
            }
            res.push(temp);
        }
        Some(Matrix(res))
    }
}
// impl Sub for Matrix {
//     fn sub(self, other: Self) -> Self {}
// }

impl<T> Mul for Matrix<T>
where
    T: Scalar<Item = T>
        + std::ops::Mul<Output = T>
        + std::ops::Add<Output = T>
        + Clone
        + std::iter::Sum<T>
        + Default,
{
    type Output = Option<Self>;

    fn mul(self, other: Self) -> Self::Output {
        let row = self.number_of_rows();
        let col = other.number_of_cols();

        // Check dimension compatibility
        if self.number_of_cols() != other.number_of_rows() {
            return None;
        }

        let mut res = Matrix::zero(row, col);

        for j in 0..row {
            for i in 0..col {
                let mut sum = T::default();
                for k in 0..self.number_of_cols() {
                    let a = self.0[j][k].clone();
                    let b = other.0[k][i].clone();
                    sum = sum + (a * b);
                }
                res.0[j][i] = sum;
            }
        }

        Some(res)
    }
}
