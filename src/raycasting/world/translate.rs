use crate::geom::{HalfLine, Scalar, Vector};
use crate::raycasting::world::{World, WorldExt};
use crate::raycasting::{Echo, Hit};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Translate<const N: usize, S, W> {
    pub world: W,
    pub offset: Vector<N, S>,
}

impl<const N: usize, S, W> Translate<N, S, W> {
    pub fn new(world: W, offset: Vector<N, S>) -> Self {
        Self { world, offset }
    }
}

impl<const N: usize, S, Call, Response, W> World<N, S, Call, Response> for Translate<N, S, W>
where
    S: Scalar,
    W: World<N, S, Call, Response>,
{
    fn cast(&self, line: HalfLine<N, S>, call: Call) -> Echo<N, S, Call, Response> {
        let translated_line = HalfLine {
            start: line.start - self.offset.clone(),
            direction: line.direction,
        };

        self.world.cast(translated_line, call).map(|hit| Hit {
            point: hit.point + self.offset.clone(),
            normal: hit.normal,
            response: hit.response,
        })
    }
}

impl<const N: usize, S, W> WorldExt<N, S> for Translate<N, S, W> where W: WorldExt<N, S> {}
