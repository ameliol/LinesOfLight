use crate::geom::{HalfLine, Rgb, Scalar, Vector};
use crate::raycasting::Hit;
use crate::raycasting::responder::{BrdfCall, BrdfResponse, Responder};
use rand::{Rng, RngExt};

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(bound(
    serialize = "S: serde::Serialize",
    deserialize = "S: serde::Deserialize<'de>"
))]
pub struct Diffuse<S> {
    pub albedo: Rgb<S>,
    pub emission: Rgb<S>,
}

impl<S> Diffuse<S> {
    pub fn new(albedo: Rgb<S>, emission: Rgb<S>) -> Self {
        Self { albedo, emission }
    }
}

impl<const N: usize, S, R> Responder<N, S, BrdfCall<R>, BrdfResponse<N, S, R>>
    for Diffuse<S>
where
    S: Scalar,
    R: Rng,
{
    fn generate_response(
        &self,
        line_cast: HalfLine<N, S>,
        hit: Hit<N, S, ()>,
        BrdfCall{mut rng_state}: BrdfCall<R>,
    ) -> BrdfResponse<N, S, R> {
        let zero = S::from(0);
        let mut normal = hit.normal.normalise();
        if normal.clone().dot(line_cast.direction) > zero.clone() {
            normal = -normal;
        }

        let direction = if N == 1 {
            normal
        } else {
            let random_tangent = Vector::from_fn(|_| {
                let u = 1.0 - rng_state.random::<f64>();
                let v = rng_state.random::<f64>();
                S::from_f64((-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos())
            });
            let tangent = (random_tangent.clone()
                - normal.clone() * random_tangent.dot(normal.clone()))
            .normalise();

            let u = rng_state.random::<f64>();
            let tangent_radius = S::from_f64((1.0 - u).powf(1.0 / (N - 1) as f64));
            let normal_component =
                (S::from(1) - tangent_radius.clone() * tangent_radius.clone()).sqrt();
            (tangent * tangent_radius + normal * normal_component).normalise()
        };

        BrdfResponse {
            emission: self.emission.clone(),
            attenuation: self.albedo.clone(),
            direction: Some(direction),
            rng_state
        }
    }
}
