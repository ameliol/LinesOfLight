use crate::geom::{HalfLine, Scalar};
use crate::part_linear::PartLinear;
use crate::raycasting::world::{World, WorldExt};
use crate::raycasting::Echo;

#[derive(serde::Serialize, serde::Deserialize)]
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
    W1: World<N, S, Call, Response>,
    W2: World<N, S, Call, Response>,

    Call: PartLinear,
    <Call as PartLinear>::Left: Clone,
    Response: PartLinear<Right=Call::Right>,
{
    fn cast(&self, line: HalfLine<N, S>, call: Call) -> Echo<N, S, Call, Response> {
        let start = line.start.clone();

        let (call_non_linear, call) = call.pull_out();

        let left_echo = self.left.cast(line.clone(), call);

        // Reconstitute call
        let (left_echo, resource) = left_echo.split();
        let call = Call::combine(call_non_linear.clone(), resource);

        let right_echo = self.right.cast(line, call);
        let (right_echo, resource) = right_echo.split();


        let echo = match (left_echo, right_echo) {
            (Echo::Hit(left), Echo::Hit(right)) => {
                if left.point.clone().dist2(start.clone()) <= right.point.clone().dist2(start) {
                    Echo::Hit(left)
                } else {
                    Echo::Hit(right)
                }
            }
            (Echo::Hit(hit), Echo::Miss(_)) | (Echo::Miss(_), Echo::Hit(hit)) => Echo::Hit(hit),
            (Echo::Miss(m), Echo::Miss(_)) => Echo::Miss(m),
        };

        Echo::combine(echo, resource)
    }
}

impl<const N: usize, S, W1, W2> WorldExt<N, S> for Join<W1, W2>
where
    W1: WorldExt<N, S>,
    W2: WorldExt<N, S>,
{
}
