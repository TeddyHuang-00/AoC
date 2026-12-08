use std::{
    cmp::Ordering,
    fmt::{Debug, Display},
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

use num_integer::Integer;

pub trait RationalNum: Integer + Copy + Neg<Output = Self> + Into<i128> {}
impl<T> RationalNum for T where T: Integer + Copy + Neg<Output = Self> + Into<i128> {}

/// Exact rational `num / den` in lowest terms (`den > 0`).
#[derive(Clone, Copy)]
pub struct Fraction<T: RationalNum> {
    pub num: T,
    pub den: T,
}

impl<T: RationalNum> Fraction<T> {
    #[must_use]
    pub fn zero() -> Self {
        Self {
            num: T::zero(),
            den: T::one(),
        }
    }

    #[must_use]
    pub fn one() -> Self {
        Self {
            num: T::one(),
            den: T::one(),
        }
    }

    pub fn from<U: Into<T>>(value: U) -> Self {
        Self {
            num: value.into(),
            den: T::one(),
        }
    }

    pub fn is_zero(&self) -> bool {
        self.num == T::zero()
    }

    pub fn reduced(num: T, den: T) -> Self {
        let (num, den) = if den < T::zero() {
            (-num, -den)
        } else {
            (num, den)
        };
        let gcd = num.gcd(&den);
        Self {
            num: num / gcd,
            den: den / gcd,
        }
    }
}

impl<T: RationalNum> Neg for Fraction<T> {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            num: -self.num,
            den: self.den,
        }
    }
}

impl<T: RationalNum> Add for Fraction<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::reduced(self.num * rhs.den + rhs.num * self.den, self.den * rhs.den)
    }
}

impl<T: RationalNum> AddAssign for Fraction<T> {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl<T: RationalNum> Sub for Fraction<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::reduced(self.num * rhs.den - rhs.num * self.den, self.den * rhs.den)
    }
}

impl<T: RationalNum> SubAssign for Fraction<T> {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl<T: RationalNum> Mul for Fraction<T> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self::reduced(self.num * rhs.num, self.den * rhs.den)
    }
}

impl<T: RationalNum> MulAssign for Fraction<T> {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl<T: RationalNum> Div for Fraction<T> {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        Self::reduced(self.num * rhs.den, self.den * rhs.num)
    }
}

impl<T: RationalNum> DivAssign for Fraction<T> {
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}

impl<T: RationalNum> PartialEq for Fraction<T> {
    fn eq(&self, other: &Self) -> bool {
        self.num * other.den == other.num * self.den
    }
}

impl<T: RationalNum> Eq for Fraction<T> {}

impl<T: RationalNum> PartialOrd for Fraction<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: RationalNum> Ord for Fraction<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        let lhs = self.num.into().abs() * other.den.into();
        let rhs = other.num.into().abs() * self.den.into();
        lhs.cmp(&rhs)
    }
}

impl<T: RationalNum + Debug> Debug for Fraction<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}/{:?}", self.num, self.den)
    }
}

impl<T: RationalNum + Display> Display for Fraction<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}
