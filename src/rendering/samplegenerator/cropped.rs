use crate::geom::{Scalar, Vector};
use crate::rendering::samplegenerator::SampleGenerator;

#[derive(Debug, Copy, Clone, serde::Serialize, serde::Deserialize)]
pub struct Cropped<const N: usize, S, G> {
    generator: G,
    scale: Vector<N, S>,
    offset: Vector<N, S>,
}


impl<const N: usize, S, G> Cropped<N, S, G> {
    pub fn new(generator: G, scale: Vector<N, S>, offset: Vector<N, S>) -> Self {
        Self { generator, scale, offset }
    }
}


impl<const N: usize, S, Sample, G> SampleGenerator<N, S, Sample> for Cropped<N, S, G>
where S: Scalar, G: SampleGenerator<N, S, Sample> {
    fn generate_at(&self, uv: Vector<N, S>) -> Sample {
        self.generator.generate_at(uv * self.scale.clone() + self.offset.clone())
    }
}

