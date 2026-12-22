use crate::geom::{HalfLine, Scalar};
use crate::raycasting::responder::Responder;
use crate::raycasting::Hit;
use std::marker::PhantomData;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Map<T, F, G, C1, R1>(T, F, G, PhantomData<(C1, R1)>);

impl<T, F, G, C1, R1> Map<T, F, G, C1, R1> {
    pub(crate) fn new(inner: T, f: F, g: G) -> Self {
        Self(inner, f, g, PhantomData)
    }
}

impl<const N: usize, S: Scalar, Call1, Call2, Response1, Response2, T, F, G>
    Responder<N, S, Call2, Response2> for Map<T, F, G, Call1, Response1>
where
    T: Responder<N, S, Call1, Response1>,
    F: Fn(HalfLine<N, S>, Hit<N, S, ()>, Call2) -> Call1,
    G: Fn(HalfLine<N, S>, Hit<N, S, ()>, Response1) -> Response2,
{
    fn generate_response(
        &self,
        line: HalfLine<N, S>,
        hit: Hit<N, S, ()>,
        call: Call2,
    ) -> Response2 {
        let mapped_call = self.1(line.clone(), hit.clone(), call);
        let response = self
            .0
            .generate_response(line.clone(), hit.clone(), mapped_call);
        self.2(line, hit, response)
    }
}
