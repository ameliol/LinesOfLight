use image::Rgb;
use linesoflight::geom::V3;
use linesoflight::raycasting::Hit;
use linesoflight::raycasting::responder::{Diffuse, Emissive, Make, Mirror};
use linesoflight::raycasting::world::{Hypersphere, WorldExt};
use linesoflight::rendering::raytracer::PtgiRaytracer;
use linesoflight::rendering::sample::{AccumulateAvg, OverwriteSample};
use linesoflight::rendering::samplegenerator::{Perspective2DRaytracer, SampleGenerator};
use linesoflight::rendering::{make_sample_buffer, multithread_block_sample_generator_pool, raytracer, to_image};
use std::array;
use std::f64::consts::PI;
use std::sync::Arc;

fn main() {
    let world = Hypersphere::new(V3::new(0., 0., 0.), 100., Emissive(Rgb([0.1, 0.15, 0.2])))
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
            (0..3)
                .map(|x| {
                    let k = 2. * PI / 3.;
                    Hypersphere::new(
                        V3::new(0. + 3.*(x as f64 * k).sin(), 2.5, 5. + 3.*(x as f64 * k).cos()),
                        0.5,
                        Emissive(Rgb(array::from_fn(|y| if y == x { 5. } else { 0. }))),
                    )
                })
                .collect::<Vec<_>>(),
        );

    let raytracer = PtgiRaytracer::new(world, raytracer::Const(Rgb([0., 0., 0.])), 5);

    let sampler = Perspective2DRaytracer::new(
        raytracer,
        V3::new(0., -0.9, 0.),
        V3::new(1.6, 0., 0.),
        V3::new(0., 0., 1.),
        V3::new(0., 0., 0.),
    )
    .map(|OverwriteSample(x)| AccumulateAvg::one(x))
    .multisample(100);
    
    let workers = multithread_block_sample_generator_pool(8, Arc::new(sampler));

    let buff = make_sample_buffer(workers, [1920, 1080], [192, 108]);

    to_image::<_, Rgb<u8>>(buff).save("/tmp/image.png").unwrap();
}
