mod constant;
pub mod map;
mod multisample;
pub mod perspective_raytracer;

pub use constant::Const;
pub use map::Map;
pub use multisample::Multisample;
pub use perspective_raytracer::Perspective2DRaytracer;

use std::array::from_fn;
use crate::geom::{Scalar, Vector};
use crate::rendering;
use crate::rendering::sample::SampleBuffer;


pub trait SampleGenerator<const N: usize, S, Sample>
where
    S: Scalar,
{
    fn generate_at(&self, uv: Vector<N, S>) -> Sample;

    fn make_sample_buffer(&self, size: [u16; N]) -> SampleBuffer<N, Sample>
    where
        S: From<u16>,
    {
        let mut p = [0u16; N];
        let lookup: [Vec<S>; N] = from_fn(|axis| {
            (0..size[axis])
                .map(|i| S::from(i) / S::from(size[axis]))
                .collect()
        });

        SampleBuffer::from_vec(
            size.map(|x| x as usize),
            (0..size.into_iter().map(|x| x as usize).product())
                .map(move |_| {
                    let uv = Vector::from_fn(|i| lookup[i][p[i] as usize].clone());

                    let mut i = 0;
                    loop {
                        if i >= N {
                            break;
                        }
                        p[i] += 1;
                        if p[i] >= size[i] {
                            p[i] = 0;
                            i += 1
                        } else {
                            break;
                        }
                    }

                    self.generate_at(uv)
                })
                .collect(),
        )
    }

    fn map<F>(self, f: F) -> Map<Self, F, Sample>
    where
        Self: Sized,
    {
        Map::new(self, f)
    }

    fn multisample(self, count: u64) -> Multisample<Self>
    where
        Self: Sized,
    {
        Multisample::new(self, count)
    }
}
