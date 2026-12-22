use crate::geom::{HalfLine, Scalar, Vector};
use crate::rendering::raytracer::RayTracer;
use crate::rendering::samplegenerator::SampleGenerator;

#[derive(Debug, Copy, Clone, serde::Serialize, serde::Deserialize)]
pub struct Perspective2DRaytracer<const N: usize, S, R> {
    raytracer: R,
    down: Vector<N, S>,
    right: Vector<N, S>,
    forward: Vector<N, S>,
    origin: Vector<N, S>,
}

impl<const N: usize, S, R> Perspective2DRaytracer<N, S, R> {
    pub fn new(
        raytracer: R,
        down: Vector<N, S>,
        right: Vector<N, S>,
        forward: Vector<N, S>,
        origin: Vector<N, S>,
    ) -> Self
    where
        S: Scalar,
    {
        Self {
            raytracer,
            down,
            right,
            forward,
            origin,
        }
    }
}

impl<const N: usize, S, R, Sample> SampleGenerator<2, S, Sample> for Perspective2DRaytracer<N, S, R>
where
    R: RayTracer<N, S, Sample>,
    S: Scalar,
{
    fn generate_at(&self, uv: Vector<2, S>) -> Sample {
        let uv2 = uv * S::from(2i8) - Vector::repeat(S::from(1i8));
        let off =
            self.down.clone() * uv2.clone().y() + self.right.clone() * uv2.x() + self.forward.clone();

        self.raytracer.trace(HalfLine {
            start: self.origin.clone(),
            direction: off.normalise(),
        })
    }
}
