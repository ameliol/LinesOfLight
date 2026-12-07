use std::rc::Rc;
use image::Rgb;
use rand::Rng;
use rand::rngs::ThreadRng;
use crate::geom::{Vector, V2, V3};
use crate::part_linear::PartLinear;

pub mod emissive;
pub mod diffuse;
pub mod mirror;

#[derive(Debug)]
pub struct BrdfCall<R> {
    pub rng_state: R,
}

#[derive(Debug, PartialEq)]
pub struct BrdfResponse<const N: usize, S, R> {
    pub emission: Rgb<S>,
    pub attenuation: Rgb<S>,
    pub direction: Option<Vector<N, S>>,
    pub rng_state: R,
}

impl<R> PartLinear for BrdfCall<R> {
    type Left = ();
    type Right = R;

    fn split(self) -> (Self::Left, Self::Right) {
        ((), self.rng_state)
    }

    fn combine(_: Self::Left, r: Self::Right) -> Self {
        Self {
            rng_state: r,
        }
    }
}


impl<const N: usize, S, R> PartLinear for BrdfResponse<N, S, R> {
    type Left = BrdfResponse<N, S, ()>;
    type Right = R;

    fn split(self) -> (Self::Left, Self::Right) {
        (BrdfResponse {
            emission: self.emission,
            attenuation: self.attenuation,
            direction: self.direction,
            rng_state: (),
        }, self.rng_state)
    }

    fn combine(l: Self::Left, r: Self::Right) -> Self {
        Self {
            emission: l.emission,
            attenuation: l.attenuation,
            direction: l.direction,
            rng_state: r,
        }
    }
}
