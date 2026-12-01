use image::Rgb;
use linesoflight::geom::V3;
use linesoflight::raycasting::responder::Const;
use linesoflight::raycasting::world::{Hypersphere, WorldExt};
use linesoflight::rendering::raytracer::SimpleFlatRaytracer;
use linesoflight::rendering::sample::OverwriteSample;
use linesoflight::rendering::samplegenerator::{Perspective2DRaytracer, SampleGenerator};
use linesoflight::rendering::to_image;

fn main() {
    let world = Hypersphere::new(
        V3::new(0., 0., 0.),
        100.,
        Const(OverwriteSample(Rgb([100u8, 120, 200]))),
    )
    //.inside_out()
    .join(Hypersphere::new(
        V3::new(0., 0., 50.),
        10.,
        Const(OverwriteSample(Rgb([255, 0, 0]))),
    ));

    let raycaster = SimpleFlatRaytracer::new(world);
    let sampler = Perspective2DRaytracer::new(
        raycaster,
        V3::new(0., 1., 0.),
        V3::new(1., 0., 0.),
        V3::new(0., 0., 1.),
        V3::new(0., 0., 0.),
    );

    let buff = sampler.make_sample_buffer([10000, 10000]);
    let buff = buff.map(|x| x.unwrap_or_else(|| OverwriteSample(Rgb([0, 0, 0]))));

    to_image::<_, Rgb<u8>>(buff).save("/tmp/image.png").unwrap();
}
