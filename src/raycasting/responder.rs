mod brdf;
mod constant;
mod map;
mod make;

use crate::geom::{HalfLine, Scalar};
use crate::raycasting::{Hit, responder};
pub use brdf::emissive::Emissive;
pub use brdf::diffuse::Diffuse;
pub use brdf::mirror::Mirror;
pub use brdf::{BrdfCall, BrdfResponse};
pub use constant::Const;
pub use map::Map;
pub use make::Make;

pub trait Responder<const N: usize, S: Scalar, Call, Response> {
    fn generate_response(
        &self,
        line_cast: HalfLine<N, S>,
        hit: Hit<N, S, ()>,
        call: Call,
    ) -> Response;

    fn map<F, G>(self, f: F, g: G) -> responder::Map<Self, F, G, Call, Response>
    where
        Self: Sized,
    {
        responder::Map::new(self, f, g)
    }
}
