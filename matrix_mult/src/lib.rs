
pub use std::iter::Sum;
pub use std::ops::{Add, Mul};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Matrix<T> (pub Vec<Vec<T>>);

pub trait Scalar {
	fn zero() -> Self;
}

impl Scalar for u32 {
	fn zero()-> Self {
		0
	}
}

impl<T> Matrix<T>
where 
T: Scalar + Clone,

{
	pub fn zero(rows: usize, cols :usize) -> Self {
		Matrix(vec![vec![T::zero();cols];rows])
	}
    pub fn number_of_cols(&self) -> usize {
        self.0[0].len()
    }

    pub fn number_of_rows(&self) -> usize {
        self.0.len()
    }

    pub fn row(&self, n: usize) -> Vec<T> {
        self.0[n].clone()
    }
    pub fn col(&self, n: usize) -> Vec<T> {
        let mut column = Vec::new();
        for row in &self.0 {
            for (i, v) in row.iter().enumerate() {
                if i == n {
                    column.push(v.clone());
                }
            }
        }
        column
    }
}

impl<T> Mul for Matrix<T>
where
T: Scalar + Clone + Mul<Output = T> + Add<Output = T> + Sum<T>,
{
    type Output = Option<Matrix<T>>;

    fn mul(self, rhs: Self) -> Self::Output {
        if self.number_of_cols() != rhs.number_of_rows() {
            return None;
        }

        let rows = self.number_of_rows();
        let cols = rhs.number_of_cols();
        let mut result = Matrix::zero(rows, cols);

        for i in 0..rows {
            for j in 0..cols {
                let val: T = (0..self.number_of_cols())
                    .map(|k| self.0[i][k].clone() * rhs.0[k][j].clone())
                    .sum();

                result.0[i][j] = val;
            }
        }

        Some(result)
    }
}

