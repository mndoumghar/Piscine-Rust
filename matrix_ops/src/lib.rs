use core::ops::{Add, Sub, Mul};

pub type Matrix<const W: usize, const H: usize, T> = [[T; W]; H];

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct Wrapper<const W: usize, const H: usize, T>(pub Matrix<W, H, T>);


impl<const W: usize, const H: usize, T> From<[[T; W]; H]>
    for Wrapper<W, H, T>
{
    fn from(value: [[T; W]; H]) -> Self {
        Self(value)
    }
}

impl<const W: usize, const H: usize, T> Add for Wrapper<W, H, T>
where
    T: Copy + Add<Output = T>,
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let mut result = self.0;

        for y in 0..H {
            for x in 0..W {
                result[y][x] = self.0[y][x] + rhs.0[y][x];
            }
        }

        Self(result)
    }
}

impl<const W: usize, const H: usize, T> Sub for Wrapper<W, H, T>
where
    T: Copy + Sub<Output = T>,
{
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        let mut result = self.0;

        for y in 0..H {
            for x in 0..W {
                result[y][x] = self.0[y][x] - rhs.0[y][x];
            }
        }

Self(result)#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct Wrapper<const W: usize,const H:usize, T>(pub Matrix<W, H, T>);
 use core::ops::{Mul,Sub, Add};

impl<const W: usize,const H:usize, T> From<[[T; W]; H]> for Wrapper<W, H, T> {
        Self([[T::default(); W]; H])

}


impl<const W: usize,const H:usize, T>  Add for Wrapper<W, H, T> {
        Self([[T::default(); W]; H])

}


impl<const W: usize,const H:usize, T>  Sub for Wrapper<W, H, T> {
        Self([[T::default(); W]; H])

}

impl<const S:usize, T> Mul for Wrapper<S, S, T> {

}





    }
}


impl<const S: usize, T> Mul for Wrapper<S, S, T>
where
    T: Copy + Default + Add<Output = T> + Mul<Output = T>,
{
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        let mut result = [[T::default(); S]; S];

        for y in 0..S {
            for x in 0..S {
                let mut sum = T::default();
                for k in 0..S {
                    sum = sum + self.0[y][k] * rhs.0[k][x];
                }
                result[y][x] = sum;
            }
        }

        Self(result)
    }
}