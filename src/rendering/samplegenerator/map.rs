use crate::geom::{Scalar, Vector};
use crate::rendering::samplegenerator::SampleGenerator;
use std::marker::PhantomData;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Map<G, F, S1>(G, F, PhantomData<S1>);

impl<G, F, S1> Map<G, F, S1> {
    pub fn new(internal_sampler: G, f: F) -> Self {
        Self(internal_sampler, f, PhantomData)
    }
}

impl<const N: usize, G, F, S, Sample1, Sample2> SampleGenerator<N, S, Sample2>
    for Map<G, F, Sample1>
where
    S: Scalar,
    G: SampleGenerator<N, S, Sample1>,
    F: Fn(Sample1) -> Sample2,
{
    fn generate_at(&self, uv: Vector<N, S>) -> Sample2 {
        (self.1)(self.0.generate_at(uv))
    }
}
