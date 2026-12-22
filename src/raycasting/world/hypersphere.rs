use crate::geom::{HalfLine, Scalar, Vector};
use crate::raycasting::responder::Responder;
use crate::raycasting::world::{World, WorldExt};
use crate::raycasting::{Echo, Hit};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Hypersphere<const N: usize, S, R> {
    pub center: Vector<N, S>,
    pub radius: S,
    pub responder: R,
}

impl<const N: usize, S, R> Hypersphere<N, S, R> {
    pub fn new(center: Vector<N, S>, radius: S, responder: R) -> Self {
        Self {
            center,
            radius,
            responder,
        }
    }
}

impl<const N: usize, S, Call, Response, R> World<N, S, Call, Response> for Hypersphere<N, S, R>
where
    S: Scalar,
    R: Responder<N, S, Call, Response>,
{
    fn cast(&self, line: HalfLine<N, S>, call: Call) -> Echo<N, S, Call, Response> {
        let zero = S::from(0);
        let from_center = line.start.clone() - self.center.clone();
        let half_b = from_center.clone().dot(line.direction.clone());
        let c = from_center.clone().mag2() - self.radius.clone() * self.radius.clone();
        let discriminant = half_b.clone() * half_b.clone() - c;
        if discriminant < zero.clone() {
            return Echo::Miss(call);
        }

        let root = discriminant.sqrt();
        let first = zero.clone() - half_b.clone() - root.clone();
        let second = zero.clone() - half_b + root;
        let distance = if first >= zero.clone() {
            first
        } else if second >= zero.clone() {
            second
        } else {
            return Echo::Miss(call);
        };

        let point = line.start.clone() + line.direction.clone() * distance;
        let radial = point.clone() - self.center.clone();
        let normal = radial.normalise();

        let response = self.responder.generate_response(
            line,
            Hit {
                point: point.clone(),
                normal: normal.clone(),
                response: (),
            },
            call,
        );

        Echo::Hit(Hit {
            point,
            normal,
            response,
        })
    }
}

impl<const N: usize, S, R> WorldExt<N, S> for Hypersphere<N, S, R> {

}
