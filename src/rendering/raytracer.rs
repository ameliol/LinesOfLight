mod simple_flat;
pub use simple_flat::SimpleFlatRaytracer;

use crate::geom::HalfLine;

pub trait RayTracer<const N: usize, S, Sample> {
    fn trace(&self, start: HalfLine<N, S>) -> Sample;
}
