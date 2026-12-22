use crate::geom::{Scalar, Vector};
use crate::rendering::sample;
use crate::rendering::samplegenerator::SampleGenerator;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Multisample<I> {
    sampler: I,
    count: u64,
}


impl<I> Multisample<I> {
    pub fn new(sampler: I, count: u64) -> Self {
        Multisample { sampler, count }
    }
}


impl<const N: usize, S, Sample, G> SampleGenerator<N, S, Sample> for Multisample<G>
where
    S: Scalar,
    Sample: sample::Sample,
    G: SampleGenerator<N, S, Sample>,
{
    fn generate_at(&self, uv: Vector<N, S>) -> Sample {
        let mut unit = Sample::empty();
        for _ in 0..self.count {
            unit.combine_in_place(self.sampler.generate_at(uv.clone()))
        }

        unit
    }
}
