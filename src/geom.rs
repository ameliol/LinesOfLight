use std::array::from_fn;
use std::iter::Sum;
use std::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(bound(
    serialize = "S: serde::Serialize",
    deserialize = "S: serde::Deserialize<'de>"
))]
pub struct Vector<const N: usize, S>(#[serde(with = "serde_arrays")] pub [S; N]);

impl<const N: usize, S> Vector<N, S> {
    pub fn from_fn<F: FnMut(usize) -> S>(f: F) -> Self {
        Self(from_fn(f))
    }

    pub fn from_array(arr: [S; N]) -> Self {
        Self(arr)
    }

    pub fn zero() -> Self
    where
        S: From<i8>,
    {
        Self::from_fn(|_| 0.into())
    }

    pub fn repeat(s: S) -> Self where S: Clone {
        Self::from_fn(move |_| s.clone())
    }

    pub fn map<S2, F: FnMut(S) -> S2>(self, f: F) -> Vector<N, S2> {
        Vector(self.0.map(f))
    }

    pub fn map2<S2, S3, F: FnMut(S, S2) -> S3>(
        self,
        other: Vector<N, S2>,
        mut f: F,
    ) -> Vector<N, S3> {
        let mut a = self.0.into_iter();
        let mut b = other.0.into_iter();
        Vector(from_fn(move |_| {
            f(
                a.next().expect("All lengths match"),
                b.next().expect("All lengths match"),
            )
        }))
    }



    pub fn dot(self, other: Self) -> S
    where
        S: Sum + Mul<Output = S>,
    {
        self.map2(other, S::mul).0.into_iter().sum()
    }

    pub fn mag2(self) -> S
    where
        Self: Clone,
        S: Sum + Mul<Output = S>,
    {
        self.clone().dot(self)
    }

    pub fn dist2(self, other: Self) -> S
    where
        S: Clone + Sum + Mul<Output = S> + Sub<Output = S>,
    {
        (self - other).mag2()
    }

    pub fn dist(self, other: Self) -> S
    where
        S: Scalar,
    {
        (self - other).mag()
    }

    pub fn mag(self) -> S
    where
        S: Scalar,
    {
        self.mag2().sqrt()
    }

    pub fn normalise(self) -> Self
    where
        S: Scalar,
    {
        let mag = self.clone().mag();
        self.map(move |x| x / mag.clone())
    }

    pub fn elem<const M: usize>(self) -> S {
        const {
            if M >= N {
                panic!("Element not present");
            }
        };

        self.0.into_iter().nth(M).expect("We checked at compile time")
    }

    pub fn nth(self, i: usize) -> Option<S> {
        self.0.into_iter().nth(i)
    }
}


macro_rules! components {
    ($($name: ident, $which: literal)*) => {
        $(impl<const N: usize, S> Vector<N, S> {
            pub fn $name(self) -> S{
                self.elem::<$which>()
            }
        })*
    }
}


components! {
    x,0
    y,1
    z,2
    w,3

    r,0
    g,1
    b,2
    a,3

    u,0
    v,1
}


#[macro_export]
macro_rules! swizzle {
    (@$v: ident, $n: ident) => {
        v.clone().$n()
    };
    (@$v: ident, $n: literal) => {
        v.clone().elem::<$n>()
    };
    (@$v: ident, $n: expr) => {
        v.clone().nth($n)
    };
    ($v: expr , $($t: tt)*) => {
        {
            let v = $v;

            Vector::from_array([$(
                $crate::geom::swizzle!(@v, $t),
            ),*])
        }
    }
}


pub type V2<F> = Vector<2, F>;
pub type V3<F> = Vector<3, F>;
pub type V4<F> = Vector<4, F>;

impl<F> V2<F> {
    pub fn new(x: F, y: F) -> Self {
        Self([x, y])
    }

    pub fn cross2d(self, rhs: Self) -> F
    where
        F: Mul<Output = F> + Sub<Output = F>,
    {
        let [x1, y1] = self.0;
        let [x2, y2] = rhs.0;
        x1 * y2 - y1 * x2
    }
}

impl<F> V3<F> {
    pub fn new(x: F, y: F, z: F) -> Self {
        Self([x, y, z])
    }

    pub fn cross(self, rhs: Self) -> Self
    where
        F: Clone + Mul<Output = F> + Sub<Output = F>,
    {
        let [x1, y1, z1] = self.0;
        let [x2, y2, z2] = rhs.0;
        Self([
            y1.clone() * z2.clone() - z1.clone() * y2.clone(),
            z1 * x2.clone() - x1.clone() * z2,
            x1 * y2 - y1 * x2,
        ])
    }
}

impl<F> V4<F> {
    pub fn new(x: F, y: F, z: F, w: F) -> Self {
        Self([x, y, z, w])
    }
}


pub type Luma<S> = Vector<1, S>;
pub type LumaA<S> = Vector<2, S>;
pub type Rgb<S> = Vector<3, S>;
pub type Rgba<S> = Vector<4, S>;



impl<const N: usize, S> Add for Vector<N, S>
where
    S: Add<Output = S>,
{
    type Output = Vector<N, S>;

    fn add(self, rhs: Self) -> Self::Output {
        self.map2(rhs, Add::add)
    }
}

impl<const N: usize, S> Sub for Vector<N, S>
where
    S: Sub<Output = S>,
{
    type Output = Vector<N, S>;

    fn sub(self, rhs: Self) -> Self::Output {
        self.map2(rhs, Sub::sub)
    }
}

impl<const N: usize, S> Neg for Vector<N, S>
where
    S: Neg<Output = S>,
{
    type Output = Vector<N, S>;

    fn neg(self) -> Self::Output {
        self.map(Neg::neg)
    }
}

impl<const N: usize, S> Mul<Vector<N, S>> for Vector<N, S>
where
    S: Mul<Output = S>,
{
    type Output = Vector<N, S>;

    fn mul(self, rhs: Vector<N, S>) -> Self::Output {
        self.map2(rhs, Mul::mul)
    }
}

impl<const N: usize, S> Div for Vector<N, S>
where
    S: Div<Output = S>,
{
    type Output = Vector<N, S>;

    fn div(self, rhs: Self) -> Self::Output {
        self.map2(rhs, Div::div)
    }
}

impl<const N: usize, S> Mul<S> for Vector<N, S>
where
    S: Clone + Mul<Output = S>,
{
    type Output = Vector<N, S>;

    fn mul(self, rhs: S) -> Self::Output {
        self.map(move |x| x * rhs.clone())
    }
}

impl<const N: usize, S> Div<S> for Vector<N, S>
where
    S: Clone + Div<Output = S>,
{
    type Output = Vector<N, S>;

    fn div(self, rhs: S) -> Self::Output {
        self.map(move |x| x / rhs.clone())
    }
}

pub trait Scalar:
    Sized
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + Sum
    + PartialOrd
    + PartialEq
    + Clone
    + From<i8>
{
    fn sqrt(self) -> Self;
    fn sin(self) -> Self;
    fn cos(self) -> Self;
    fn from_f64(value: f64) -> Self;
    fn to_f64(self) -> f64;
}

impl Scalar for f32 {
    fn sqrt(self) -> Self {
        f32::sqrt(self)
    }

    fn sin(self) -> Self {
        f32::sin(self)
    }

    fn cos(self) -> Self {
        f32::cos(self)
    }

    fn from_f64(value: f64) -> Self {
        value as f32
    }

    fn to_f64(self) -> f64 {
        self as f64
    }
}

impl Scalar for f64 {
    fn sqrt(self) -> Self {
        f64::sqrt(self)
    }

    fn sin(self) -> Self {
        f64::sin(self)
    }

    fn cos(self) -> Self {
        f64::cos(self)
    }

    fn from_f64(value: f64) -> Self {
        value
    }

    fn to_f64(self) -> f64 {
        self
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct HalfLine<const N: usize, S> {
    pub start: Vector<N, S>,
    pub direction: Vector<N, S>,
}
