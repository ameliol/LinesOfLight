use crate::geom::{HalfLine, Scalar};
use crate::raycasting::world::{World, WorldExt};
use crate::raycasting::{Echo, Hit};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Invert<W> {
    pub world: W,
}

impl<W> Invert<W> {
    pub fn new(world: W) -> Self {
        Self { world }
    }
}

impl<const N: usize, S, Call, Response, W> World<N, S, Call, Response> for Invert<W>
where
    S: Scalar,
    W: World<N, S, Call, Response>,
{
    fn cast(&self, line: HalfLine<N, S>, call: Call) -> Echo<N, S, Call, Response> {
        self.world.cast(line, call).map(|hit| Hit {
            point: hit.point,
            normal: -hit.normal,
            response: hit.response,
        })
    }
}

impl<const N: usize, S, W> WorldExt<N, S> for Invert<W> where W: WorldExt<N, S> {}
