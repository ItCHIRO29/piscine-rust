pub use lalgebra_scalar::*;

#[derive(Debug, PartialEq, Eq)]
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
}
