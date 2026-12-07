mod hypersphere;
mod invert;
mod join;
mod translate;

pub use hypersphere::Hypersphere;
pub use invert::Invert;
pub use join::Join;
pub use translate::Translate;

use crate::geom::{HalfLine, Scalar, Vector};
use crate::raycasting::Echo;

pub trait World<const N: usize, S: Scalar, Call, Response> {
    fn cast(&self, line: HalfLine<N, S>, call: Call) -> Echo<N, S, Call, Response>;
}

pub trait WorldExt<const N: usize, S> {
    fn translate(self, offset: Vector<N, S>) -> Translate<N, S, Self> where Self: Sized {
        Translate::new(self, offset)
    }

    fn inside_out(self) -> Invert<Self> where Self: Sized {
        Invert::new(self)
    }

    fn join<O>(self, other: O) -> Join<Self, O> where Self: Sized {
        Join::new(self, other)
    }
}
