use crate::geom::{HalfLine, Scalar};
use crate::raycasting::Hit;
use crate::raycasting::responder::Responder;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Make<F>(F);


impl<F> Make<F> {
    pub fn new<const N: usize, S, Call, R>(f: F) -> Self
    where F: for<'a> Fn(&'a HalfLine<N, S>, &'a Hit<N, S, ()>, &'a Call) -> R {
        Make(f)
    }
}


impl<const N: usize, S, Call, Response, R, F> Responder<N, S, Call, Response> for Make<F>
where S: Scalar,
    R: Responder<N, S, Call, Response>,
F: for<'a> Fn(&'a HalfLine<N, S>, &'a Hit<N, S, ()>, &'a Call) -> R {
    fn generate_response(&self, line_cast: HalfLine<N, S>, hit: Hit<N, S, ()>, call: Call) -> Response {
        let new_responder = self.0(&line_cast, &hit, &call);
        new_responder.generate_response(line_cast, hit, call)
    }
}
