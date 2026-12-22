use crate::geom::{HalfLine, Rgb, Scalar, V3};
use crate::part_linear::PartLinear;
use crate::raycasting::Echo;
use crate::raycasting::responder::{BrdfCall, BrdfResponse};
use crate::raycasting::world::World;
use crate::rendering::raytracer::RayTracer;
use rand::rngs::ThreadRng;
use crate::rendering::sample::OverwriteSample;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct PtgiRaytracer<W, B> {
    world: W,
    background: B,
    max_depth: usize,
}

impl<W, B> PtgiRaytracer<W, B> {
    pub fn new(world: W, background: B, max_depth: usize) -> Self {
        Self {
            world,
            background,
            max_depth,
        }
    }

    fn trace_step<const N: usize, S>(&self, start: HalfLine<N, S>) -> Rgb<S>
    where
        S: Scalar,
        W: World<N, S, BrdfCall<ThreadRng>, BrdfResponse<N, S, ThreadRng>>,
        B: RayTracer<N, S, Rgb<S>>,
    {
        let mut rad = V3::zero();
        let mut att = V3::<S>::repeat(1i8.into());

        let mut pov = start;

        let mut rand = ThreadRng::default();

        for _ in 0..self.max_depth {
            let (hit, r) = self
                .world
                .cast(pov.clone(), BrdfCall { rng_state: rand })
                .split();

            rand = r;

            let Echo::Hit(hit) = hit else {
                break;
            };

            rad = rad + (att.clone() * V3::from_array(hit.response.emission.0));
            att = att * V3::from_array(hit.response.attenuation.0);

            let Some(d) = hit.response.direction else {
                break;
            };

            pov = HalfLine {
                start: hit.point + hit.normal * (S::from(1) / S::from(127)),
                direction: d,
            }
        }

        let bg_rad = self.background.trace(pov);
        rad = rad + (att.clone() * V3::from_array(bg_rad.0));

        Rgb::from_array(rad.0)
    }
}

impl<const N: usize, W, S, B> RayTracer<N, S, OverwriteSample<Rgb<S>>> for PtgiRaytracer<W, B>
where
    S: Scalar,
    W: World<N, S, BrdfCall<ThreadRng>, BrdfResponse<N, S, ThreadRng>>,
    B: RayTracer<N, S, Rgb<S>>,
{
    fn trace(&self, start: HalfLine<N, S>) -> OverwriteSample<Rgb<S>> {
        OverwriteSample(self.trace_step(start))
    }
}
