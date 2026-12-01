use crate::geom::Vector;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct Hit<const N: usize, S, Response> {
    pub point: Vector<N, S>,
    pub normal: Vector<N, S>,
    pub response: Response,
}

pub type Echo<const N: usize, S, Response> = Option<Hit<N, S, Response>>;

pub mod responder;
pub mod world;
