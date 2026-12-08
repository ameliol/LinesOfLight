use flume::{Receiver, Sender};
use std::thread;
use std::thread::JoinHandle;

pub trait WorkerPool<Job> {
    type Result;

    fn submit(&mut self, job: Job);

    fn result(&mut self) -> Option<Self::Result>;

    fn enqueue_size_hint(&self) -> u32 {
        1
    }
    
    fn outstanding(&self) -> u32;
}

pub struct ThreadPool<J, R> {
    workers: Vec<JoinHandle<()>>,
    outstanding: u32,
    jobs: Sender<J>,
    results: Receiver<R>,
}

impl<J, R> ThreadPool<J, R>
where
    J: Send + 'static,
    R: Send + 'static,
{
    pub fn new<F>(count: u32, thread_op: F) -> Self
    where
        F: Clone + Send + FnMut(J) -> R + 'static,
    {
        let (job_tx, job_rx) = flume::bounded(4 * count as usize);
        let (result_tx, result_rx) = flume::bounded(4 * count as usize);
        let workers = (0..count)
            .map(move |_| {
                let mut thread_op = thread_op.clone();
                let job_rx = job_rx.clone();
                let result_tx = result_tx.clone();

                thread::spawn(move || {
                    while let Ok(x) = job_rx.recv() {
                        match result_tx.send(thread_op(x)) {
                            Ok(()) => {}
                            Err(_) => break,
                        }
                    }
                })
            })
            .collect();

        Self {
            workers,
            outstanding: 0,
            jobs: job_tx,
            results: result_rx,
        }
    }
}

impl<J, R> WorkerPool<J> for ThreadPool<J, R> {
    type Result = R;

    fn submit(&mut self, job: J) {
        self.jobs.send(job).unwrap();
        self.outstanding += 1;
    }

    fn result(&mut self) -> Option<Self::Result> {
        if self.outstanding > 0 {
            self.outstanding -= 1;
            Some(self.results.recv().unwrap())
        } else {
            None
        }
    }

    fn enqueue_size_hint(&self) -> u32 {
        self.workers.len() as u32 * 2
    }
    
    fn outstanding(&self) -> u32 {
        self.outstanding
    }
}

