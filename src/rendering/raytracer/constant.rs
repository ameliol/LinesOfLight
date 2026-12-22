use crate::geom::HalfLine;
use crate::rendering::raytracer::RayTracer;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Const<T>(pub T);

impl<const N: usize, S, Sample> RayTracer<N, S, Sample> for Const<Sample>
where
    Sample: Clone,
{
    fn trace(&self, _start: HalfLine<N, S>) -> Sample {
        self.0.clone()
    }
}