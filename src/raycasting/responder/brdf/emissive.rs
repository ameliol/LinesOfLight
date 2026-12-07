use crate::geom::{HalfLine, Scalar};
use crate::raycasting::Hit;
use crate::raycasting::responder::{BrdfCall, BrdfResponse, Responder};
use image::Rgb;
use std::array::from_fn;

#[derive(Debug, Clone, PartialEq)]
pub struct Emissive<S>(pub Rgb<S>);

impl<'a, const N: usize, S: Scalar, R> Responder<N, S, BrdfCall<R>, BrdfResponse<N, S, R>>
    for Emissive<S>
where
    S: Scalar,
{
    fn generate_response(
        &self,
        _line_cast: HalfLine<N, S>,
        _hit: Hit<N, S, ()>,
        BrdfCall{rng_state}: BrdfCall<R>,
    ) -> BrdfResponse<N, S, R> {
        BrdfResponse {
            emission: self.0.clone(),
            attenuation: Rgb(from_fn(|_| S::from(0))),
            direction: None,
            rng_state
        }
    }
}
