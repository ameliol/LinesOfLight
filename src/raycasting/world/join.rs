use crate::geom::{HalfLine, Scalar};
use crate::raycasting::Echo;
use crate::raycasting::world::{World, WorldExt};

pub struct Join<W1, W2> {
    pub left: W1,
    pub right: W2,
}

impl<W1, W2> Join<W1, W2> {
    pub fn new(left: W1, right: W2) -> Self {
        Self { left, right }
    }
}

impl<const N: usize, S, Call, Response, W1, W2> World<N, S, Call, Response> for Join<W1, W2>
where
    S: Scalar,
    Call: Clone,
    W1: World<N, S, Call, Response>,
    W2: World<N, S, Call, Response>,
{
    fn cast(&self, line: HalfLine<N, S>, call: Call) -> Echo<N, S, Response> {
        let start = line.start.clone();
        let left_hit = self.left.cast(line.clone(), call.clone());
        let right_hit = self.right.cast(line, call);

        match (left_hit, right_hit) {
            (Some(left), Some(right)) => {
                if left.point.clone().dist2(start.clone()) <= right.point.clone().dist2(start) {
                    Some(left)
                } else {
                    Some(right)
                }
            }
            (Some(hit), None) | (None, Some(hit)) => Some(hit),
            (None, None) => None,
        }
    }
}

impl<const N: usize, S, W1, W2> WorldExt<N, S> for Join<W1, W2>
where
    W1: WorldExt<N, S>,
    W2: WorldExt<N, S>,
{
}
