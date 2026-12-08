use image::Rgb;
use linesoflight::geom::V3;
use linesoflight::raycasting::Hit;
use linesoflight::raycasting::responder::{BrdfCall, BrdfResponse, Diffuse, Emissive, Make, Mirror};
use linesoflight::raycasting::world::{Hypersphere, World, WorldExt};
use linesoflight::rendering::raytracer::PtgiRaytracer;
use linesoflight::rendering::sample::{AccumulateAvg, OverwriteSample};
use linesoflight::rendering::samplegenerator::time_varied::TimeVaried;
use linesoflight::rendering::samplegenerator::{Perspective2DRaytracer, SampleGenerator};
use linesoflight::rendering::{make_sample_buffer, multithread_block_sample_generator_pool, raytracer, to_image};
use rand::prelude::ThreadRng;
use std::array;
use std::f64::consts::TAU;
use std::sync::Arc;

fn make_world(time: f64) -> impl World<3, f64, BrdfCall<ThreadRng>, BrdfResponse<3, f64, ThreadRng>> {
    Hypersphere::new(V3::new(0., 0., 0.), 100., Emissive(Rgb([0.1, 0.15, 0.2])))
        .inside_out()
        .join(Hypersphere::new(
            V3::new(0., -102., 0.),
            100.,
            Make::new(|&_look, hit: &Hit<_, _, _>, &_| {
                if (f64::floor(hit.point.x()) as i32).rem_euclid(2)
                    == (f64::floor(hit.point.z()) as i32).rem_euclid(2)
                {
                    Diffuse::new(Rgb([1., 1., 1.]), Rgb([0.2, 0.2, 0.2]))
                } else {
                    Diffuse::new(Rgb([0.5, 0.5, 0.5]), Rgb([0., 0., 0.]))
                }
            }),
        ))
        .join(Hypersphere::new(
            V3::new(0., 0.5, 5.),
            2.,
            Mirror::new(Rgb([0.9, 0.9, 0.9]), Rgb([0., 0., 0.])),
        ))
        .join(
            array::from_fn::<_, 3, _>(|x| {
                    let k = TAU / 3.;
                    Hypersphere::new(
                        V3::new(0. + 3.*(time * TAU + x as f64 * k).sin(), 2.5, 5. + 3.*(time * TAU + x as f64 * k).cos()),
                        0.5,
                        Emissive(Rgb(array::from_fn(|y| if y == x { 5. } else { 0. }))),
                    )
                }),
        )
}

fn sampler(time: f64) -> impl SampleGenerator<2, f64, AccumulateAvg<Rgb<f64>>> {
    Perspective2DRaytracer::new(
        PtgiRaytracer::new(make_world(time), raytracer::Const(Rgb([0., 0., 0.])), 5),
        V3::new(0., -0.9, 0.),
        V3::new(1.6, 0., 0.),
        V3::new(0., 0., 1.),
        V3::new(0., 0., 0.),
    )
        .map(|OverwriteSample(x)| AccumulateAvg::one(x))
        .multisample(100)
}

fn main() {
    let sampler = TimeVaried::new(sampler);
    
    let workers = multithread_block_sample_generator_pool(8, Arc::new(sampler));

    let buff = make_sample_buffer(workers, [1920, 1080, 60], [192, 108, 1]);

    for (i, b) in buff.slices().into_iter().enumerate() {
        to_image::<_, Rgb<u8>>(b).save(format!("/tmp/out/{i}.png")).unwrap();
    }
}
