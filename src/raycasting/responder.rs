mod constant;
mod map;

use crate::geom::{HalfLine, Scalar};
use crate::raycasting::{responder, Hit};
pub use constant::Const;
pub use map::Map;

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
