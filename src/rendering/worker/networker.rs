use crate::rendering::worker::WorkerPool;
use flume::{Receiver, RecvTimeoutError, Sender, TrySendError, bounded};
use rmp_serde::{decode, encode};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use std::io::{BufWriter, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{JoinHandle, sleep};
use std::time::{Duration, Instant};
use std::{io, thread};

pub struct NetWorker<T, J, R> {
    outstanding: u32,

    jobs_outgoing: Sender<(T, J)>,
    results: Receiver<(T, R)>,

    listener_thread: JoinHandle<()>,
    die: Arc<AtomicBool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct ClientInfo {
    enqueue_size_hint: u32,
    name: String,
}

pub fn run_worker_client<W, J>(name: String, address: SocketAddr, mut worker: W)
where
    J: DeserializeOwned + Send + 'static,
    W::Result: Serialize + Send + 'static,
    W: WorkerPool<u64, J>,
{
    let mut stream = TcpStream::connect(address).unwrap();

    let client_info = ClientInfo {
        enqueue_size_hint: worker.enqueue_size_hint(),
        name,
    };
    encode::write(&mut stream, &client_info).unwrap();

    eprintln!(
        "Connected to {address}. Reported name {}, reported enqueue size hint {}.",
        client_info.name, client_info.enqueue_size_hint
    );

    let (jobs_tx, jobs_rx) = bounded(128);
    let (results_tx, results_rx) = bounded(128);

    let stream2 = stream.try_clone().unwrap();
    thread::spawn(move || {
        let mut writer = BufWriter::new(stream2);
        let mut total_sent = 0;
        let start_t = Instant::now();
        let mut last_t = start_t;

        loop {
            match results_rx.recv_timeout(Duration::from_millis(100)) {
                Ok(r) => {
                    if encode::write(&mut writer, &r).is_err() {
                        break;
                    }
                    total_sent += 1;
                    let now = Instant::now();
                    if now - last_t > Duration::from_secs(1) {
                        last_t = now;
                        eprintln!(
                            "Completed {} jobs -- total avg rate {:.2}/s",
                            total_sent,
                            total_sent as f64 / (now - start_t).as_secs() as f64
                        );
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    writer.flush().unwrap();
                }
                Err(RecvTimeoutError::Disconnected) => {
                    return;
                }
            }
        }
    });
    thread::spawn(move || {
        while let Ok(j) = decode::from_read(&mut stream) {
            let Ok(()) = jobs_tx.send(j) else { break };
        }
    });

    loop {
        while worker.poll_result_available() || worker.outstanding() >= worker.enqueue_size_hint() {
            let Ok(()) = results_tx.send(worker.result().expect("One is outstanding")) else {
                eprintln!("Sender died?");
                return;
            };
        }

        if worker.outstanding() < worker.enqueue_size_hint() {
            match jobs_rx.recv_timeout(Duration::from_millis(100)) {
                Ok((t, j)) => worker.submit(t, j),
                Err(RecvTimeoutError::Timeout) => {}
                Err(_e) => {
                    eprintln!("Receiver died?");
                    return;
                }
            };
        }
    }
}

fn client_thread<T, J, R>(
    mut stream: TcpStream,
    jobs: Receiver<(T, J)>,
    jobs_return: Sender<(T, J)>,
    results: Sender<(T, R)>,
) where
    T: Send + 'static,
    J: Serialize + Send + 'static,
    R: DeserializeOwned + Send + 'static,
{
    stream.set_nodelay(true).unwrap();
    let client_info: ClientInfo = decode::from_read(&mut stream).unwrap();

    eprintln!(
        "Connected client at addr {} has name {} and enqueue_hint {}",
        stream.peer_addr().unwrap(),
        client_info.name,
        client_info.enqueue_size_hint
    );

    let tagged_jobs: Arc<Mutex<BTreeMap<u64, (T, J)>>> = Arc::new(Mutex::new(BTreeMap::new()));
    let mut job_index = 0;
    let jobs_outstanding = Arc::new(AtomicU32::new(0));

    let mut stream2 = stream.try_clone().unwrap();
    let jobs_outstanding2 = jobs_outstanding.clone();
    let tagged_jobs2 = tagged_jobs.clone();
    let (flag_tx, flag_rx) = bounded(1);

    thread::Builder::new()
        .name(format!("{} Recv", client_info.name))
        .spawn(move || {
            while let Ok((i, r)) = decode::from_read(&mut stream2) {
                let Some((t, _)) = tagged_jobs2.lock().unwrap().remove(&i) else {
                    eprintln!("Client sent a result for unknown job {i}; disconnecting");
                    break;
                };
                let Ok(()) = results.send((t, r)) else { break };
                if jobs_outstanding2.fetch_sub(1, Ordering::Relaxed) == 0 {
                    panic!("Client misbehaving! More results than jobs given"); // TODO
                }
                let (Ok(()) | Err(TrySendError::Full(()))) = flag_tx.try_send(()) else {
                    break;
                };
            }
        })
        .unwrap();

    'client: loop {
        while jobs_outstanding.load(Ordering::Relaxed) >= client_info.enqueue_size_hint * 2 {
            let Ok(()) = flag_rx.recv() else { break 'client };
        }

        let (t, j) = match jobs.recv_timeout(Duration::from_millis(100)) {
            Ok(job) => job,
            Err(RecvTimeoutError::Timeout) if !flag_rx.is_disconnected() => continue,
            Err(_) => break 'client,
        };

        let mut encoded_job = Vec::new();
        if encode::write(&mut encoded_job, &(job_index, &j)).is_err() {
            let _ = jobs_return.send((t, j));
            break 'client;
        }

        let Ok(mut m) = tagged_jobs.lock() else {
            break 'client;
        };
        let None = m.insert(job_index, (t, j)) else {
            panic!("Internal job tag already in use!?")
        };
        jobs_outstanding.fetch_add(1, Ordering::Relaxed);
        drop(m);

        if stream.write_all(&encoded_job).is_err() {
            break 'client;
        }

        job_index += 1;
    }

    if let Ok(mut remaining_jobs) = tagged_jobs.lock() {
        for (_, job) in remaining_jobs.extract_if(.., |_, _| true) {
            let Ok(()) = jobs_return.send(job) else {
                break;
            };
        }
    }
}

impl<T, J, R> NetWorker<T, J, R>
where
    T: Send + 'static,
    J: Serialize + Send + 'static,
    R: DeserializeOwned + Send + 'static,
{
    pub fn new(bind: SocketAddr) -> io::Result<Self> {
        let (job_tx, job_rx) = flume::unbounded();
        let (results_tx, results_rx) = flume::unbounded();
        let die = Arc::new(AtomicBool::new(false));

        let job_tx2 = job_tx.clone();
        let die2 = die.clone();
        let sock = TcpListener::bind(bind)?;
        sock.set_nonblocking(true)?;

        let listener = thread::Builder::new()
            .name("Server listener".to_string())
            .spawn(move || {
                loop {
                    if die2.load(Ordering::Relaxed) {
                        break;
                    }
                    match sock.accept() {
                        Ok((stream, addr)) => {
                            eprintln!("Accepted connection from {}", addr);
                            let job_tx2 = job_tx2.clone();
                            let job_rx = job_rx.clone();
                            let results_tx = results_tx.clone();
                            thread::spawn(move || {
                                client_thread(stream, job_rx, job_tx2, results_tx)
                            });
                        }
                        Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                            sleep(Duration::from_millis(100));
                        }
                        Err(e) => eprintln!("Error accepting connection: {e}"),
                    }
                }
            })?;

        Ok(Self {
            outstanding: 0,
            jobs_outgoing: job_tx,
            results: results_rx,
            listener_thread: listener,
            die,
        })
    }

    pub fn join(self) {
        self.die.store(true, Ordering::Relaxed);
        self.listener_thread.join().unwrap();
    }
}

impl<T, J, R> WorkerPool<T, J> for NetWorker<T, J, R> {
    type Result = R;

    fn submit(&mut self, tag: T, job: J) {
        self.outstanding += 1;
        self.jobs_outgoing.send((tag, job)).unwrap();
    }

    fn result(&mut self) -> Option<(T, Self::Result)> {
        if self.outstanding > 0 {
            self.outstanding -= 1;
            Some(self.results.recv().unwrap())
        } else {
            None
        }
    }

    fn enqueue_size_hint(&self) -> u32 {
        128 // TODO: Arbitrary value, should probably be determined by sum of clients?
    }

    fn outstanding(&self) -> u32 {
        self.outstanding
    }

    fn poll_result_available(&self) -> bool {
        !self.results.is_empty()
    }
}
