use crate::geom::{HalfLine, Rgb, Scalar};
use crate::raycasting::Hit;
use crate::raycasting::responder::{BrdfCall, BrdfResponse, Responder};

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(bound(
    serialize = "S: serde::Serialize",
    deserialize = "S: serde::Deserialize<'de>"
))]
pub struct Mirror<S> {
    pub albedo: Rgb<S>,
    pub emission: Rgb<S>,
}

impl<S> Mirror<S> {
    pub fn new(albedo: Rgb<S>, emission: Rgb<S>) -> Self {
        Self { albedo, emission }
    }
}

impl<const N: usize, S: Scalar, R> Responder<N, S, BrdfCall<R>, BrdfResponse<N, S, R>>
    for Mirror<S>
{
    fn generate_response(
        &self,
        line_cast: HalfLine<N, S>,
        hit: Hit<N, S, ()>,
        BrdfCall{rng_state}: BrdfCall<R>,
    ) -> BrdfResponse<N, S, R> {
        let normal = hit.normal.normalise();
        let direction = line_cast.direction;
        let reflected_direction =
            (direction.clone() - normal.clone() * (S::from(2) * direction.dot(normal))).normalise();

        BrdfResponse {
            emission: self.emission.clone(),
            attenuation: self.albedo.clone(),
            direction: Some(reflected_direction),
            rng_state,
        }
    }
}
