use crate::geom::{Scalar, Vector};
use crate::rendering::samplegenerator::SampleGenerator;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Const<S>(pub S);

impl<const N: usize, S, Sample> SampleGenerator<N, S, Sample> for Const<Sample>
where
    S: Scalar,
    Sample: Clone,
{
    fn generate_at(&self, _uv: Vector<N, S>) -> Sample {
        self.0.clone()
    }
}
