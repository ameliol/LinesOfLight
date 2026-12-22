use crate::geom::{Scalar, Vector};
use crate::rendering::sample::{SampleBuffer, SplatSample};
use crate::rendering::samplegenerator::SampleGenerator;
use crate::rendering::worker::WorkerPool;
use crate::rendering::worker::threadpool::ThreadPool;
use image::{ImageBuffer, Pixel};
use std::array;
use std::cmp::min;

pub mod raytracer;
pub mod sample;
pub mod samplegenerator;
pub mod worker;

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

#[derive(Debug, Copy, Clone, serde::Serialize, serde::Deserialize)]
pub struct Viewport<const N: usize> {
    #[serde(with = "serde_arrays")]
    pub start: [usize; N],
    #[serde(with = "serde_arrays")]
    pub size: [usize; N],
    #[serde(with = "serde_arrays")]
    pub buffer_size: [usize; N],
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BufferWithViewport<const N: usize, Sample> {
    viewport: Viewport<N>,
    buffer: SampleBuffer<N, Sample>,
}

impl<const N: usize, Sample> BufferWithViewport<N, Sample> {
    pub fn new(viewport: Viewport<N>, buffer: SampleBuffer<N, Sample>) -> Self {
        assert_eq!(viewport.size, buffer.size());

        Self { viewport, buffer }
    }
}

pub fn multithread_block_sample_generator_pool<const N: usize, T, S, Sample, G>(
    thread_count: u32,
    g: G,
) -> ThreadPool<T, Viewport<N>, BufferWithViewport<N, Sample>>
where
    T: Send + 'static,
    G: SampleGenerator<N, S, Sample> + Clone + Send + 'static,
    S: Scalar + From<u16>,
    Sample: Send + 'static,
{
    ThreadPool::new(thread_count, move |viewport: Viewport<N>| {
        let offset = Vector::from_fn(|i| {
            S::from(viewport.start[i] as u16) / S::from(viewport.buffer_size[i] as u16)
        });
        let scale = Vector::from_fn(|i| {
            S::from(viewport.size[i] as u16) / S::from(viewport.buffer_size[i] as u16)
        });
        let b = (&g)
            .crop(offset, scale)
            .make_sample_buffer(viewport.size.map(|x| x as u16));
        BufferWithViewport::new(viewport, b)
    })
}

fn pull<const N: usize, W, Sample>(
    limit: u32,
    workerpool: &mut W,
    buff: &mut SampleBuffer<N, Sample>,
    total_block_count: usize,
    submitted: usize,
) where
    W: WorkerPool<(), Viewport<N>, Result = BufferWithViewport<N, Sample>>,
    Sample: sample::Sample,
{
    while workerpool.outstanding() > limit {
        let Some(((), result)) = workerpool.result() else {
            break;
        };
        let number = submitted as u32 - workerpool.outstanding();
        eprintln!(
            "Received block {number:05} / {total_block_count} ({:03}% done)",
            (100. * number as f64 / total_block_count as f64) as u8
        );
        buff.combine_in_place_with_offset(result.buffer, result.viewport.start);
    }
}

pub fn make_sample_buffer<const N: usize, W, Sample>(
    mut workerpool: W,
    size: [usize; N],
    block_size: [usize; N],
) -> SampleBuffer<N, Sample>
where
    W: WorkerPool<(), Viewport<N>, Result = BufferWithViewport<N, Sample>>,
    Sample: sample::Sample,
{
    assert_eq!(workerpool.outstanding(), 0);
    let mut final_buffer = SampleBuffer::empty(size);
    let blocks: [_; N] = array::from_fn(|i| size[i].div_ceil(block_size[i]));

    let total_block_count: usize = blocks.iter().product();

    for mut i in 0..blocks.iter().product() {
        pull(
            workerpool.enqueue_size_hint(),
            &mut workerpool,
            &mut final_buffer,
            total_block_count,
            i,
        );
        let t: [_; N] = array::from_fn(move |j| {
            let k = i % blocks[j];
            i = i / blocks[j];
            k * block_size[j]
        });

        let viewport = Viewport {
            start: t,
            size: array::from_fn(|j| min(block_size[j], size[j].saturating_sub(t[j]))),
            buffer_size: size,
        };
        workerpool.submit((), viewport);
    }

    pull(
        0,
        &mut workerpool,
        &mut final_buffer,
        total_block_count,
        total_block_count,
    );
    final_buffer
}
