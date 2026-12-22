use crate::rendering::sample::{HalfSample, Sample, SplatSample};
use crate::geom::Vector;
use image::{Luma, LumaA, Rgb, Rgba};
use std::array::from_fn;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct AccumulateAvg<S> {
    value: S,
    count: u64,
}

impl<S> AccumulateAvg<S>
where
    S: Averagable,
{
    pub fn one(value: S) -> Self {
        Self { value, count: 1 }
    }

    pub fn avg(self) -> S {
        self.value.average(self.count)
    }
}


impl<A> From<A> for AccumulateAvg<A> where A: Averagable {
    fn from(value: A) -> Self {
        Self::one(value)
    }
}

impl<S> HalfSample for AccumulateAvg<S>
where
    S: Averagable,
{
    fn combine_in_place(&mut self, other: Self) {
        let v = std::mem::replace(&mut self.value, S::unit());
        self.value = v.add(other.value);
        self.count += other.count;
    }
}

impl<S> Sample for AccumulateAvg<S>
where
    S: Averagable,
{
    fn empty() -> Self {
        Self {
            value: S::unit(),
            count: 0,
        }
    }
}

pub trait Averagable {
    fn unit() -> Self;
    fn add(self, other: Self) -> Self;
    fn average(self, count: u64) -> Self;
}

impl<const N: usize, S> Averagable for Vector<N, S>
where
    S: Averagable,
{
    fn unit() -> Self {
        Self(from_fn(|_| S::unit()))
    }

    fn add(self, other: Self) -> Self {
        let mut other_channels = other.0.into_iter();
        Self(self.0.map(|channel| {
            channel.add(other_channels.next().expect("Same lengths"))
        }))
    }

    fn average(self, count: u64) -> Self {
        Self(self.0.map(|channel| channel.average(count)))
    }
}

impl Averagable for f64 {
    fn unit() -> Self {
        0f64
    }

    fn add(self, other: Self) -> Self {
        self + other
    }

    fn average(self, count: u64) -> Self {
        self / count as f64
    }
}

impl Averagable for f32 {
    fn unit() -> Self {
        0f32
    }

    fn add(self, other: Self) -> Self {
        self + other
    }

    fn average(self, count: u64) -> Self {
        self / count as f32
    }
}


impl<A> Averagable for Luma<A> where A : Averagable {
    fn unit() -> Self {
        Self(from_fn(|_| A::unit()))
    }

    fn add(self, other: Self) -> Self {
        let mut oit = other.0.into_iter();
        Self(self.0.map(|x| x.add(oit.next().expect("Same lengths"))))
    }

    fn average(self, count: u64) -> Self {
        Self(self.0.map(|x| x.average(count)))
    }
}

impl<A> Averagable for LumaA<A> where A : Averagable {
    fn unit() -> Self {
        Self(from_fn(|_| A::unit()))
    }

    fn add(self, other: Self) -> Self {
        let mut oit = other.0.into_iter();
        Self(self.0.map(|x| x.add(oit.next().expect("Same lengths"))))
    }
    fn average(self, count: u64) -> Self {
        Self(self.0.map(|x| x.average(count)))
    }
}

impl<A> Averagable for Rgb<A> where A : Averagable {
    fn unit() -> Self {
        Self(from_fn(|_| A::unit()))
    }

    fn add(self, other: Self) -> Self {
        let mut oit = other.0.into_iter();
        Self(self.0.map(|x| x.add(oit.next().expect("Same lengths"))))
    }
    fn average(self, count: u64) -> Self {
        Self(self.0.map(|x| x.average(count)))
    }
}

impl<A> Averagable for Rgba<A> where A : Averagable {
    fn unit() -> Self {
        Self(from_fn(|_| A::unit()))
    }

    fn add(self, other: Self) -> Self {
        let mut oit = other.0.into_iter();
        Self(self.0.map(|x| x.add(oit.next().expect("Same lengths"))))
    }
    fn average(self, count: u64) -> Self {
        Self(self.0.map(|x| x.average(count)))
    }
}


impl<A, S> SplatSample<S> for AccumulateAvg<A> where A: Averagable + SplatSample<S> {
    fn splat(self) -> S {
        self.avg().splat()
    }
}
