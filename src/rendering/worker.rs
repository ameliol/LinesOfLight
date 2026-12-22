pub mod networker;
pub mod threadpool;


pub trait WorkerPool<Tag, Job> {
    type Result;

    fn submit(&mut self, ta: Tag, job: Job);

    fn result(&mut self) -> Option<(Tag, Self::Result)>;

    fn enqueue_size_hint(&self) -> u32;

    fn outstanding(&self) -> u32;

    fn poll_result_available(&self) -> bool;
}

impl<W, Tag, Job> WorkerPool<Tag, Job> for &mut W
where
    W: WorkerPool<Tag, Job>,
{
    type Result = W::Result;

    fn submit(&mut self, tag: Tag, job: Job) {
        W::submit(*self, tag, job)
    }

    fn result(&mut self) -> Option<(Tag, Self::Result)> {
        W::result(*self)
    }

    fn enqueue_size_hint(&self) -> u32 {
        W::enqueue_size_hint(*self)
    }

    fn outstanding(&self) -> u32 {
        W::outstanding(*self)
    }

    fn poll_result_available(&self) -> bool {
        W::poll_result_available(*self)
    }
}
