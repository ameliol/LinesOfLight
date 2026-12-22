use crate::geom::Vector;
use crate::part_linear::PartLinear;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Hit<const N: usize, S, Response> {
    pub point: Vector<N, S>,
    pub normal: Vector<N, S>,
    pub response: Response,
}

#[derive(Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Echo<const N: usize, S, Call, Response> {
    Hit(Hit<N, S, Response>),
    Miss(Call),
}

impl<const N: usize, S, Call, Response> Echo<N, S, Call, Response> {
    pub fn map<F, Response2>(self, mut f: F) -> Echo<N, S, Call, Response2>
    where
        F: FnMut(Hit<N, S, Response>) -> Hit<N, S, Response2>,
    {
        match self {
            Self::Hit(h) => Echo::Hit(f(h)),
            Self::Miss(x) => Echo::Miss(x),
        }
    }

    pub fn hit(self) -> Option<Hit<N, S, Response>> {
        match self {
            Echo::Hit(h) => Some(h),
            Echo::Miss(_) => None,
        }
    }

    pub fn miss(self) -> Option<Call> {
        match self {
            Echo::Hit(_) => None,
            Echo::Miss(m) => Some(m),
        }
    }
}

impl<const N: usize, S, Call, Response> PartLinear for Echo<N, S, Call, Response>
where
    Call: PartLinear,
    Response: PartLinear<Right=Call::Right>,
{
    type Left = Echo<N, S, Call::Left, Response::Left>;
    type Right = Call::Right;

    fn split(self) -> (Self::Left, Self::Right) {
        match self {
            Echo::Hit(Hit { point, normal, response }) => {
                let (resp_left, resp_right) = response.split();
                (Echo::Hit(Hit{point, normal, response: resp_left}), resp_right)
            }
            Echo::Miss(call) => {
                let (call_left, call_right) = call.split();
                (Echo::Miss(call_left), call_right)
            }
        }
    }

    fn combine(l: Self::Left, r: Self::Right) -> Self {
        match l {
            Echo::Hit(Hit{ point, normal, response })
            => Echo::Hit(Hit {point, normal, response: Response::combine(response, r)}),
            Echo::Miss(call) => Echo::Miss(Call::combine(call, r)),
        }
    }
}

pub mod responder;
pub mod world;
