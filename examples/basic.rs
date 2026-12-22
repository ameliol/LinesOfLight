use image::Rgb as ImageRgb;
use linesoflight::geom::{Rgb, V3};
use linesoflight::raycasting::Hit;
use linesoflight::raycasting::responder::{
    BrdfCall, BrdfResponse, Diffuse, Emissive, Make, Mirror,
};
use linesoflight::raycasting::world::{Hypersphere, World, WorldExt};
use linesoflight::rendering::raytracer::PtgiRaytracer;
use linesoflight::rendering::sample::{AccumulateAvg, OverwriteSample};
use linesoflight::rendering::samplegenerator::time_varied::TimeVaried;
use linesoflight::rendering::samplegenerator::{Perspective2DRaytracer, SampleGenerator};
use linesoflight::rendering::worker::networker::{NetWorker, run_worker_client};
use linesoflight::rendering::{
    BufferWithViewport, Viewport, make_sample_buffer, multithread_block_sample_generator_pool,
    raytracer, to_image,
};
use rand::prelude::ThreadRng;
use std::f64::consts::TAU;
use std::io::ErrorKind;
use std::net::SocketAddr;
use std::sync::Arc;
use std::thread::available_parallelism;
use std::{array, io};

fn make_world(
    time: f64,
) -> impl World<3, f64, BrdfCall<ThreadRng>, BrdfResponse<3, f64, ThreadRng>> {
    Hypersphere::new(
        V3::new(0., 0., 0.),
        100.,
        Emissive(Rgb::from_array([0.1, 0.15, 0.2])),
    )
    .inside_out()
    .join(Hypersphere::new(
        V3::new(0., -102., 0.),
        100.,
        Make::new(|&_look, hit: &Hit<_, _, _>, &_| {
            if (f64::floor(hit.point.x()) as i32).rem_euclid(2)
                == (f64::floor(hit.point.z()) as i32).rem_euclid(2)
            {
                Diffuse::new(
                    Rgb::from_array([1., 1., 1.]),
                    Rgb::from_array([0.2, 0.2, 0.2]),
                )
            } else {
                Diffuse::new(
                    Rgb::from_array([0.5, 0.5, 0.5]),
                    Rgb::from_array([0., 0., 0.]),
                )
            }
        }),
    ))
    .join(Hypersphere::new(
        V3::new(0., 0.5, 5.),
        2.,
        Mirror::new(
            Rgb::from_array([0.9, 0.9, 0.9]),
            Rgb::from_array([0., 0., 0.]),
        ),
    ))
    .join(array::from_fn::<_, 3, _>(|x| {
        let k = TAU / 3.;
        Hypersphere::new(
            V3::new(
                0. + 3. * (time * TAU + x as f64 * k).sin(),
                2.5,
                5. + 3. * (time * TAU + x as f64 * k).cos(),
            ),
            0.5,
            Emissive(Rgb::from_array(array::from_fn(|y| {
                if y == x { 5. } else { 0. }
            }))),
        )
    }))
}

fn sampler(time: f64) -> impl SampleGenerator<2, f64, AccumulateAvg<Rgb<f64>>> {
    Perspective2DRaytracer::new(
        PtgiRaytracer::new(
            make_world(time),
            raytracer::Const(Rgb::from_array([0., 0., 0.])),
            5,
        ),
        V3::new(0., -0.9, 0.),
        V3::new(1.6, 0., 0.),
        V3::new(0., 0., 1.),
        V3::new(0., 0., 0.),
    )
    .map(|OverwriteSample(x)| AccumulateAvg::one(x))
    .multisample(1)
}

fn main() -> io::Result<()> {
    let Ok(Ok(addr)): Result<Result<SocketAddr, _>, _> = std::env::var("HOST").map(|x| x.parse())
    else {
        eprintln!("Specify valid TCP addr (Ip addr:Port) in environment variable HOST");
        return Err(io::Error::new(ErrorKind::InvalidInput, "Env HOST invalid"));
    };
    match std::env::var("MODE").as_deref() {
        Ok("client") => {
            let sampler = TimeVaried::<2, 3, _, _>::new(sampler);

            let workers = multithread_block_sample_generator_pool(
                available_parallelism()?.get() as u32,
                Arc::new(sampler),
            );

            run_worker_client(
                std::env::var("NAME").unwrap_or("Unnamed".to_string()),
                addr,
                workers,
            );

            Ok(())
        }
        Ok("server") => {
            let mut workers: NetWorker<(),
                Viewport<3>,
                BufferWithViewport<3, AccumulateAvg<Rgb<f64>>>,
            > = NetWorker::new(addr)?;
            let buff = make_sample_buffer(&mut workers, [1920, 1080, 1], [192, 108, 1]);
            workers.join();

            for (i, b) in buff.slices().into_iter().enumerate() {
                to_image::<_, ImageRgb<u8>>(b)
                    .save(format!("/tmp/out/{i}.png"))
                    .map_err(|e| io::Error::new(ErrorKind::Other, e))?;
            }
            Ok(())
        }
        _ => {
            eprintln!("Specify environment variable MODE = \"client\" or \"server\".");
            Err(std::io::Error::new(
                ErrorKind::InvalidInput,
                "Env MODE invalid",
            ))
        }
    }
}
