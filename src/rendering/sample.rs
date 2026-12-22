mod accumulate_avg;
mod overwrite;

use crate::geom::Vector;
pub use accumulate_avg::AccumulateAvg;
pub use overwrite::OverwriteSample;
use std::array;

use image::{Luma, LumaA, Rgb, Rgba};

// This is usually a semigroup :)
pub trait HalfSample {
    fn combine_in_place(&mut self, other: Self);

    fn combine(mut self, other: Self) -> Self
    where
        Self: Sized,
    {
        self.combine_in_place(other);
        self
    }
}

// This is usually a monoid :)
pub trait Sample: HalfSample {
    fn empty() -> Self;
}

pub trait SplatSample<T> {
    fn splat(self) -> T;
}

impl<S> HalfSample for Option<S>
where
    S: HalfSample,
{
    fn combine_in_place(&mut self, other: Self) {
        match (self, other) {
            (Some(a), Some(b)) => a.combine_in_place(b),
            (_, None) => (),
            (s, Some(b)) => *s = Some(b),
        }
    }
}

impl<S> Sample for Option<S>
where
    S: HalfSample,
{
    fn empty() -> Self {
        None
    }
}

impl<S, U> SplatSample<S> for Option<U>
where
    U: SplatSample<S>,
    S: Default,
{
    fn splat(self) -> S {
        match self {
            Some(s) => s.splat(),
            None => Default::default(),
        }
    }
}

macro_rules! id_splat {
    ($($(.< $($u: ident),* >)?$t: ty),*) => {
        $(impl$(<$($u),*>)? SplatSample<$t> for $t {
            fn splat(self) -> $t {
                self
            }
        })*
    }
}

id_splat! {
    i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64,
    .<T> Luma<T>,
    .<T> LumaA<T>,
    .<T> Rgb<T>,
    .<T> Rgba<T>,
    .<T> (T,),
    .<T, U> (T, U),
    .<T, U, V> (T, U, V),
    .<T, U, V, W> (T, U, V, W)
}

impl<const N: usize, S> SplatSample<Vector<N, S>> for Vector<N, S> {
    fn splat(self) -> Vector<N, S> {
        self
    }
}

macro_rules! obvious_colour_channel_splats {
    ($($t: ident),*) => {
        $(impl SplatSample<$t<u8>> for $t<f32> {
            fn splat(self) -> $t<u8> {
                $t(self.0.map(|f| (f * 255.) as u8))
            }
        }

        impl SplatSample<$t<u8>> for $t<f64> {
            fn splat(self) -> $t<u8> {
                $t(self.0.map(|f| (f * 255.) as u8))
            }
        })*
    }
}

obvious_colour_channel_splats! {
    Rgb, Rgba, Luma, LumaA
}

macro_rules! pixel_to_image_splats {
    ($(($channels: literal, $pixel: ident)),*) => {
        $(impl SplatSample<image::$pixel<u8>> for Vector<$channels, f32> {
            fn splat(self) -> image::$pixel<u8> {
                image::$pixel(self.0.map(|channel| (channel * 255.) as u8))
            }
        }

        impl SplatSample<image::$pixel<u8>> for Vector<$channels, f64> {
            fn splat(self) -> image::$pixel<u8> {
                image::$pixel(self.0.map(|channel| (channel * 255.) as u8))
            }
        })*
    }
}

pixel_to_image_splats! {
    (1, Luma), (2, LumaA), (3, Rgb), (4, Rgba)
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SampleBuffer<const N: usize, S> {
    #[serde(with = "serde_arrays")]
    size: [usize; N],
    samples: Vec<S>,
}

impl<const N: usize, S> SampleBuffer<N, S> {
    pub fn empty(size: [usize; N]) -> Self
    where
        S: Sample,
    {
        Self {
            size,
            samples: (0..size.iter().product()).map(|_| S::empty()).collect(),
        }
    }

    pub fn from_vec(size: [usize; N], vec: Vec<S>) -> Self {
        assert_eq!(size.iter().product::<usize>(), vec.len());
        Self { size, samples: vec }
    }

    pub fn size(&self) -> [usize; N] {
        self.size
    }

    pub fn combine(self, other: Self) -> Self
    where
        Self: Sized,
        S: HalfSample,
    {
        assert_eq!(self.size, other.size);
        Self {
            size: self.size,
            samples: self
                .samples
                .into_iter()
                .zip(other.samples)
                .map(|(l, r)| l.combine(r))
                .collect(),
        }
    }

    pub fn combine_in_place(&mut self, other: Self)
    where
        S: HalfSample,
    {
        assert_eq!(self.size, other.size);
        for (l, r) in self.samples.iter_mut().zip(other.samples) {
            l.combine_in_place(r)
        }
    }

    pub fn combine_in_place_with_offset(&mut self, other: Self, offset: [usize; N])
    where
        S: HalfSample,
    {
        assert!((0..N).all(|axis| {
            offset[axis] <= self.size[axis] && other.size[axis] <= self.size[axis] - offset[axis]
        }));

        let other_size = other.size;
        for (flat_index, sample) in other.samples.into_iter().enumerate() {
            let mut remainder = flat_index;
            let mut coordinates = [0; N];
            for axis in 0..N {
                coordinates[axis] = remainder % other_size[axis];
                remainder /= other_size[axis];
            }

            let mut destination_index = 0;
            let mut destination_stride = 1;
            for axis in 0..N {
                destination_index += (offset[axis] + coordinates[axis]) * destination_stride;
                destination_stride *= self.size[axis];
            }
            self.samples[destination_index].combine_in_place(sample);
        }
    }

    pub fn into_vec(self) -> Vec<S> {
        self.samples
    }

    pub fn map<U, F: FnMut(S) -> U>(self, f: F) -> SampleBuffer<N, U> {
        SampleBuffer {
            size: self.size,
            samples: self.samples.into_iter().map(f).collect(),
        }
    }

    pub fn slices<const M: usize>(&self) -> Vec<SampleBuffer<M, S>>
    where
        S: Clone,
    {
        const {
            if N != M + 1 {
                panic!("We need N = M+1 to be manually specified due to compiler limitations")
            };
        }
        self.samples
            .chunks(self.size[0..M].iter().product())
            .map(|samples| SampleBuffer {
                size: array::from_fn(|i| self.size[i]),
                samples: samples.to_vec(),
            })
            .collect()
    }
}
