use std::{
    cmp::Reverse,
    sync::{Arc, Condvar, Mutex},
    thread,
};

use bae_bridge::spawn_rust_worker;
use bae_bridge_shared::{BridgeError, BridgePictureTurnSignal};
use tokio::sync::oneshot;

enum Admission {
    Waiting,
    Started,
    Cancelled,
}

/// The last request and the worker compete to cancel or start a decode.
pub struct DecodeAdmission(Mutex<Admission>);

impl DecodeAdmission {
    /// A request that no worker has started.
    pub fn waiting() -> Self {
        Self(Mutex::new(Admission::Waiting))
    }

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

enum Jobs {
    Open {
        next_id: u64,
        waiting: Vec<Job>,
    },
    /// A worker failed, so the queue refuses work with its failure.
    Failed(BridgeError),
    /// The app dropped the queue.
    Dropped,
}

#[cfg(debug_assertions)]
type DecodeObserver = Arc<dyn Fn(bae_bridge_shared::BridgePictureTurn) + Send + Sync>;

struct Workers {
    jobs: Mutex<Jobs>,
    available: Condvar,
    #[cfg(debug_assertions)]
    observer: Mutex<Option<DecodeObserver>>,
}

impl Workers {
    fn stop(&self, failure: Option<BridgeError>) {
        let mut jobs = self.jobs.lock().unwrap();
        if matches!(*jobs, Jobs::Open { .. }) {
            *jobs = match failure {
                Some(failure) => Jobs::Failed(failure),
                None => Jobs::Dropped,
            };
            self.available.notify_all();
        }
    }

    fn run(&self) {
        loop {
            let mut jobs = self
                .available
                .wait_while(
                    self.jobs.lock().unwrap(),
                    |jobs| matches!(jobs, Jobs::Open { waiting, .. } if waiting.is_empty()),
                )
                .unwrap();
            let Jobs::Open { waiting, .. } = &mut *jobs else { return };
            let (index, _) = waiting
                .iter()
                .enumerate()
                .max_by_key(|(_, job)| (job.turn.turn(), Reverse(job.id)))
                .expect("a decode is waiting");
            let job = waiting.swap_remove(index);
            let admitted = job.admission.start();
            drop(jobs);
            #[cfg(debug_assertions)]
            if admitted {
                let observer = self.observer.lock().unwrap().clone();
                if let Some(observer) = observer {
                    observer(job.turn.turn());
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
            jobs: Mutex::new(Jobs::Open { next_id: 0, waiting: Vec::new() }),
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
        match thread::available_parallelism() {
            Ok(count) => count.get().clamp(2, 4),
            Err(error) => {
                tracing::warn!(%error, "The core count is unknown, so two workers decode images");
                2
            }
        }
    }

    #[cfg(debug_assertions)]
    pub fn observe_starts(
        &self,
        observer: impl Fn(bae_bridge_shared::BridgePictureTurn) + Send + Sync + 'static,
    ) {
        *self.0.observer.lock().unwrap() = Some(Arc::new(observer));
    }

    #[cfg(debug_assertions)]
    pub fn waiting(&self) -> usize {
        match &*self.0.jobs.lock().unwrap() {
            Jobs::Open { waiting, .. } => waiting.len(),
            Jobs::Failed(_) | Jobs::Dropped => 0,
        }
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
            let (next_id, waiting) = match &mut *jobs {
                Jobs::Open { next_id, waiting } => (next_id, waiting),
                Jobs::Failed(failure) => return Err(failure.clone()),
                Jobs::Dropped => unreachable!("a dropped queue is asked for no work"),
            };
            let id = *next_id;
            *next_id += 1;
            waiting.push(Job {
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
        let result = receive.await.map_err(|error| match &*self.0.jobs.lock().unwrap() {
            Jobs::Failed(failure) => failure.clone(),
            Jobs::Open { .. } | Jobs::Dropped => {
                BridgeError::internal(format!("image decode worker ended: {error}"))
            }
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
            // A queue that closed has dropped what waited.
            if let Jobs::Open { waiting, .. } = &mut *self.jobs.lock().unwrap() {
                if let Some(index) = waiting.iter().position(|job| job.id == self.id) {
                    waiting.swap_remove(index);
                }
            }
        }
    }
}
