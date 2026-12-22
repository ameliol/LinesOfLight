use crate::geom::{HalfLine, Scalar};
use crate::raycasting::Hit;
use crate::raycasting::world::World;
use crate::rendering::raytracer::RayTracer;

#[derive(Debug, Copy, Clone, serde::Serialize, serde::Deserialize)]
pub struct SimpleFlatRaytracer<W> {
    world: W,
}

impl<W> SimpleFlatRaytracer<W> {
    pub fn new(world: W) -> Self {
        Self { world }
    }
}

impl<const N: usize, S, W, Response> RayTracer<N, S, Option<Response>> for SimpleFlatRaytracer<W>
where
    W: World<N, S, (), Response>,
    S: Scalar,
{
    fn trace(&self, start: HalfLine<N, S>) -> Option<Response> {
        self.world.cast(start, ()).hit().map(
            |Hit {
                 point: _,
                 normal: _,
                 response,
             }| response,
        )
    }
}
