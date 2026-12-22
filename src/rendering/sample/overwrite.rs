use crate::rendering::sample::{HalfSample, SplatSample};

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct OverwriteSample<S>(pub S);

impl<S> HalfSample for OverwriteSample<S>
where
    S: Clone,
{
    fn combine_in_place(&mut self, other: Self) {
        *self = other;
    }
}


impl<S, T> SplatSample<T> for OverwriteSample<S>
where
    S: Into<T>,
{
    fn splat(self) -> T {
        self.0.into()
    }
}
