use crate::geom::{HalfLine, Rgb, Scalar};
use crate::raycasting::Hit;
use crate::raycasting::responder::{BrdfCall, BrdfResponse, Responder};
use std::array::from_fn;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(bound(
    serialize = "S: serde::Serialize",
    deserialize = "S: serde::Deserialize<'de>"
))]
pub struct Emissive<S>(pub Rgb<S>);

impl<const N: usize, S: Scalar, R> Responder<N, S, BrdfCall<R>, BrdfResponse<N, S, R>>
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
            attenuation: Rgb::from_array(from_fn(|_| S::from(0))),
            direction: None,
            rng_state
        }
    }
}
