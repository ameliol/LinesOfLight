use crate::rendering::sample::{SampleBuffer, SplatSample};
use image::{ImageBuffer, Pixel};

pub mod sample;
pub mod raytracer;
pub mod samplegenerator;

pub fn to_image<S, P>(buff: SampleBuffer<2, S>) -> ImageBuffer<P, Vec<P::Subpixel>>
where
    S: SplatSample<P>,
    P: Pixel,
{
    let [width, height] = buff.size();
    ImageBuffer::from_vec(
        width as u32,
        height as u32,
        buff.into_vec()
            .into_iter()
            .flat_map(|p| p.splat().channels().to_owned().into_iter())
            .collect(),
    )
    .expect("Sample buffer had proper size")
}
