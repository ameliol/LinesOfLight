mod ptgi;
mod simple_flat;
mod constant;

pub use ptgi::PtgiRaytracer;
pub use simple_flat::SimpleFlatRaytracer;
pub use constant::Const;

use crate::geom::HalfLine;

pub trait RayTracer<const N: usize, S, Sample> {
    fn trace(&self, start: HalfLine<N, S>) -> Sample;
}
