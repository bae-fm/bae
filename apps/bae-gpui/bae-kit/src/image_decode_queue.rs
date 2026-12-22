use std::{
    cmp::Reverse,
    sync::{Arc, Condvar, Mutex},
    thread,
};

use bae_bridge::spawn_rust_worker;
use bae_bridge_shared::{BridgeError, BridgePictureTurnSignal};
use tokio::sync::oneshot;

use crate::ImageTurn;

#[derive(Default)]
enum Admission {
    #[default]
    Waiting,
    Started,
    Cancelled,
}

/// The last request and the worker compete to cancel or start a decode.
#[derive(Default)]
pub struct DecodeAdmission(Mutex<Admission>);

impl DecodeAdmission {
    pub fn cancel_before_start(&self) -> bool {
        let mut state = self.0.lock().unwrap();
        if matches!(*state, Admission::Started) {
            return false;
        }
        *state = Admission::Cancelled;
        true
    }

    fn start(&self) -> bool {
        let mut state = self.0.lock().unwrap();
        if matches!(*state, Admission::Cancelled) {
            return false;
        }
        *state = Admission::Started;
        true
    }
}

struct Job {
    id: u64,
    turn: Arc<BridgePictureTurnSignal>,
    admission: Arc<DecodeAdmission>,
    work: Box<dyn FnOnce(bool) + Send>,
}

#[derive(Default)]
struct Jobs {
    next_id: u64,
    waiting: Vec<Job>,
    closed: bool,
    failure: Option<BridgeError>,
}

#[cfg(debug_assertions)]
type DecodeObserver = Arc<dyn Fn(ImageTurn) + Send + Sync>;

struct Workers {
    jobs: Mutex<Jobs>,
    available: Condvar,
    #[cfg(debug_assertions)]
    observer: Mutex<Option<DecodeObserver>>,
}

impl Workers {
    fn stop(&self, failure: Option<BridgeError>) {
        let mut jobs = self.jobs.lock().unwrap();
        if !jobs.closed {
            jobs.closed = true;
            jobs.failure = failure;
            jobs.waiting.clear();
            self.available.notify_all();
        }
    }

    fn run(&self) {
        loop {
            let mut jobs = self.jobs.lock().unwrap();
            while jobs.waiting.is_empty() && !jobs.closed {
                jobs = self.available.wait(jobs).unwrap();
            }
            if jobs.closed {
                return;
            }
            let (index, _) = jobs
                .waiting
                .iter()
                .enumerate()
                .max_by_key(|(_, job)| (ImageTurn::from(job.turn.turn()), Reverse(job.id)))
                .expect("a decode is waiting");
            let job = jobs.waiting.swap_remove(index);
            let admitted = job.admission.start();
            drop(jobs);
            #[cfg(debug_assertions)]
            if admitted {
                let observer = self.observer.lock().unwrap().clone();
                if let Some(observer) = observer {
                    observer(job.turn.turn().into());
                }
            }
            (job.work)(admitted);
        }
    }
}

/// Dedicated workers for pixel work that could block an executor.
pub struct ImageDecodeQueue(Arc<Workers>);

impl Default for ImageDecodeQueue {
    fn default() -> Self {
        let workers = Arc::new(Workers {
            jobs: Mutex::default(),
            available: Condvar::new(),
            #[cfg(debug_assertions)]
            observer: Mutex::default(),
        });
        let width = Self::width();
        for _ in 0..width {
            let running = workers.clone();
            let failed = workers.clone();
            if let Err(error) = spawn_rust_worker(
                "bae image decode",
                move || running.run(),
                move |cause| failed.stop(Some(BridgeError::internal(cause))),
            ) {
                workers.stop(Some(BridgeError::internal(error)));
                break;
            }
        }
        Self(workers)
    }
}

impl Drop for ImageDecodeQueue {
    fn drop(&mut self) {
        self.0.stop(None);
    }
}

impl ImageDecodeQueue {
    pub fn width() -> usize {
        thread::available_parallelism().map_or(2, |count| count.get().clamp(2, 4))
    }

    #[cfg(debug_assertions)]
    pub fn observe_starts(&self, observer: impl Fn(ImageTurn) + Send + Sync + 'static) {
        *self.0.observer.lock().unwrap() = Some(Arc::new(observer));
    }

    #[cfg(debug_assertions)]
    pub fn waiting(&self) -> usize {
        self.0.jobs.lock().unwrap().waiting.len()
    }

    pub async fn run<R: Send + 'static>(
        &self,
        turn: Arc<BridgePictureTurnSignal>,
        admission: Arc<DecodeAdmission>,
        work: impl FnOnce() -> R + Send + 'static,
    ) -> Result<Option<R>, BridgeError> {
        let (send, receive) = oneshot::channel();
        let ticket = {
            let mut jobs = self.0.jobs.lock().unwrap();
            if let Some(failure) = &jobs.failure {
                return Err(failure.clone());
            }
            let id = jobs.next_id;
            jobs.next_id += 1;
            jobs.waiting.push(Job {
                id,
                turn,
                admission: admission.clone(),
                work: Box::new(move |admitted| {
                    let result = admitted.then(work);
                    // The viewer can leave after the worker starts.
                    drop(send.send(result));
                }),
            });
            DecodeTicket { jobs: &self.0.jobs, id, admission }
        };
        self.0.available.notify_one();
        let result = receive.await.map_err(|error| {
            self.0.jobs.lock().unwrap().failure.clone().unwrap_or_else(|| {
                BridgeError::internal(format!("image decode worker ended: {error}"))
            })
        });
        drop(ticket);
        result
    }
}

struct DecodeTicket<'a> {
    jobs: &'a Mutex<Jobs>,
    id: u64,
    admission: Arc<DecodeAdmission>,
}

impl Drop for DecodeTicket<'_> {
    fn drop(&mut self) {
        if self.admission.cancel_before_start() {
            let mut jobs = self.jobs.lock().unwrap();
            if let Some(index) = jobs.waiting.iter().position(|job| job.id == self.id) {
                jobs.waiting.swap_remove(index);
            }
        }
    }
}
