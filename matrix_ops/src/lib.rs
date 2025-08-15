// pub use lalgebra_vector::{Add};
pub use matrix::*;
// pub use std::ops::{Add, Sub};

// impl<T> Add for Matrix<T>
// where
//     T: Scalar + Add<Output = T> + Clone,
// {
//     type Output = Option<Matrix<T>>;
//     fn add(self, other: Self) -> Self::Output {
//         if self.0.len() != other.0.len() {
//             return None;
//         }
//         if self.0.len() == 0 || self.0[0].len() != other.0[0].len() {
//             return None;
//         }
//         let mut res = Vec::new();
//         for i in 0..self.0.len() {
//             let mut temp = Vec::new();
//             for j in 0..self.0[i].len() {
//                 let temp1 = self.0[i][j].clone() + other.0[i][j].clone();
//                 temp.push(temp1);
//             }
//             res.push(temp);
//         }
//         Some(Matrix(res))
//     }
// }

// // impl Sub for Matrix {
// //     fn sub(self, other: Self) -> Self {}
// // }
