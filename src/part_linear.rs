// Represents types which have a linear part (such as a handle to a resource) and a non-linear part.
// You can often juggle these types around to make use of their resources, and sometimes even
// kind-of clone them. This allows generic code to do so.
pub trait PartLinear {
    type Left;
    type Right;

    fn split(self) -> (Self::Left, Self::Right);
    fn combine(l: Self::Left, r: Self::Right) -> Self;

    fn pull_out(self) -> (Self::Left, Self) where Self: Sized, Self::Left: Clone {
        let (l, r) = self.split();
        (l.clone(), Self::combine(l, r))
    }
}


impl<T> PartLinear for T where T: Clone {
    type Left = T;
    type Right = ();
    fn split(self) -> (Self::Left, Self::Right) {
        (self.clone(), ())
    }

    fn combine(l: Self::Left, _r: Self::Right) -> Self {
        l
    }
}