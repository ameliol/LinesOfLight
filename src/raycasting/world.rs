mod hypersphere;
mod invert;
mod join;
mod translate;

use std::rc::Rc;
use std::sync::Arc;
pub use hypersphere::Hypersphere;
pub use invert::Invert;
pub use join::Join;
pub use translate::Translate;

use crate::geom::{HalfLine, Scalar, Vector};
use crate::part_linear::PartLinear;
use crate::raycasting::Echo;

pub trait World<const N: usize, S: Scalar, Call, Response> {
    fn cast(&self, line: HalfLine<N, S>, call: Call) -> Echo<N, S, Call, Response>;
}

pub trait WorldExt<const N: usize, S> {
    fn translate(self, offset: Vector<N, S>) -> Translate<N, S, Self>
    where
        Self: Sized,
    {
        Translate::new(self, offset)
    }

    fn inside_out(self) -> Invert<Self>
    where
        Self: Sized,
    {
        Invert::new(self)
    }

    fn join<O>(self, other: O) -> Join<Self, O>
    where
        Self: Sized,
    {
        Join::new(self, other)
    }
}

impl<const N: usize, S, Call, Response, W> World<N, S, Call, Response> for &W
where
    S: Scalar,
    W: World<N, S, Call, Response>,
{
    fn cast(&self, line: HalfLine<N, S>, call: Call) -> Echo<N, S, Call, Response> {
        (*self).cast(line, call)
    }
}

impl<const N: usize, S, W> WorldExt<N, S> for &W where W: WorldExt<N, S> {}


impl<const N: usize, S, Call, Response, W> World<N, S, Call, Response> for Arc<W>
where
    S: Scalar,
    W: World<N, S, Call, Response>,
{
    fn cast(&self, line: HalfLine<N, S>, call: Call) -> Echo<N, S, Call, Response> {
        (**self).cast(line, call)
    }
}

impl<const N: usize, S, W> WorldExt<N, S> for Arc<W> where W: WorldExt<N, S> {}



impl<const N: usize, S, Call, Response, W> World<N, S, Call, Response> for Rc<W>
where
    S: Scalar,
    W: World<N, S, Call, Response>,
{
    fn cast(&self, line: HalfLine<N, S>, call: Call) -> Echo<N, S, Call, Response> {
        (**self).cast(line, call)
    }
}

impl<const N: usize, S, W> WorldExt<N, S> for Rc<W> where W: WorldExt<N, S> {}

impl<const N: usize, S, Call, Response, W> World<N, S, Call, Response> for [W]
where
    S: Scalar,
    W: World<N, S, Call, Response>,
    Call: PartLinear,
    Call::Left: Clone,
    Response: PartLinear<Right = Call::Right>,
{
    fn cast(&self, line: HalfLine<N, S>, call: Call) -> Echo<N, S, Call, Response> {
        let start = line.start.clone();
        let (call_non_linear, mut call) = call.pull_out();
        let mut closest_echo = None;

        for world in self {
            let world_echo = world.cast(line.clone(), call);
            let (world_echo, resource) = world_echo.split();
            call = Call::combine(call_non_linear.clone(), resource);

            closest_echo = Some(match (closest_echo, world_echo) {
                (None, echo) => echo,
                (Some(Echo::Hit(closest)), Echo::Hit(hit)) => {
                    if closest.point.clone().dist2(start.clone())
                        <= hit.point.clone().dist2(start.clone())
                    {
                        Echo::Hit(closest)
                    } else {
                        Echo::Hit(hit)
                    }
                }
                (Some(Echo::Hit(hit)), Echo::Miss(_)) => Echo::Hit(hit),
                (Some(Echo::Miss(_)), Echo::Hit(hit)) => Echo::Hit(hit),
                (Some(Echo::Miss(call)), Echo::Miss(_)) => Echo::Miss(call),
            });
        }

        let (call, resource) = call.split();
        Echo::combine(closest_echo.unwrap_or(Echo::Miss(call)), resource)
    }
}


impl<const N: usize, const M: usize, S, W, Call, Response> World<N, S, Call, Response> for [W; M] where
    S: Scalar,
    W: World<N, S, Call, Response>,
    Call: PartLinear,
    Call::Left: Clone,
    Response: PartLinear<Right = Call::Right>,
{
    fn cast(&self, line: HalfLine<N, S>, call: Call) -> Echo<N, S, Call, Response> {
        <[W]>::cast(self, line, call)
    }
}

impl<const N: usize, S, W> WorldExt<N, S> for [W] where W: WorldExt<N, S> {}

impl<const N: usize, S, Call, Response, W> World<N, S, Call, Response> for Vec<W>
where
    S: Scalar,
    W: World<N, S, Call, Response>,
    Call: PartLinear,
    Call::Left: Clone,
    Response: PartLinear<Right = Call::Right>,
{
    fn cast(&self, line: HalfLine<N, S>, call: Call) -> Echo<N, S, Call, Response> {
        (**self).cast(line, call)
    }
}
