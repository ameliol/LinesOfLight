use crate::geom::{HalfLine, Scalar};
use crate::raycasting::responder::Responder;
use crate::raycasting::Hit;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Const<T>(pub T);

impl<const N: usize, S: Scalar, Call, Response> Responder<N, S, Call, Response> for Const<Response>
where
    Response: Clone,
{
    fn generate_response(
        &self,
        _line_cast: HalfLine<N, S>,
        _hit: Hit<N, S, ()>,
        _call: Call,
    ) -> Response {
        self.0.clone()
    }
}
