use std::marker::PhantomData;
use crate::geom::{Scalar, Vector};
use crate::rendering::samplegenerator::SampleGenerator;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct TimeVaried<const N: usize, const M: usize, F, K> {
    f: F,
    _k: PhantomData<K>,
}

impl<const N: usize, const M: usize, F, K> TimeVaried<N, M, F, K> {
    pub fn new<S, Sample>(f: F) -> Self
    where
        F: Fn(S) -> K,
        K: SampleGenerator<N, S, Sample>,
        S: Scalar,
    {
        const {
            if M != N + 1 {
                panic!("We need M = N+1 to be manually specified due to compiler limitations")
            };
        }
        Self { f, _k: PhantomData }
    }
}

impl<const M: usize, const N: usize, F, S, K, Sample> SampleGenerator<M, S, Sample>
    for TimeVaried<N, M, F, K>
where
    S: Scalar,
    F: Fn(S) -> K,
    K: SampleGenerator<N, S, Sample>,
{
    fn generate_at(&self, uv: Vector<M, S>) -> Sample {
        const {
            if M != N + 1 {
                panic!("We need M = N+1 to be manually specified due to compiler limitations")
            };
        }

        let sampler = (self.f)(uv.clone().elem::<N>());
        sampler.generate_at(Vector::from_fn(move |i| uv.clone().nth(i).expect("M > N")))
    }
}
