//! The catalog service as a WebAssembly module that a Cloudflare Worker runs.
//! The Worker's JavaScript (worker.js) reads storage and counts requests
//! against the limit, and this module decides what to read and answers.
//!
//! The JavaScript writes its input where [`bae_input`] says, starts a request
//! with [`bae_start`] and then calls [`bae_step`] until a step's output is the
//! response. A step that isn't done names the reads it newly wants, and the
//! JavaScript gives each one's bytes back with [`bae_fulfill`]. A step of a
//! long answer may instead give a part of the body, of a response whose status
//! is 200, and the next step goes on after it. [`bae_cancel`] gives up a
//! request whose caller left.
//!
//! An output is a length in 4 bytes, little end first, then JSON of that
//! length, then the body of a response.
//!
//! Each request is a future of its own, and requests share only what the
//! service keeps: Cloudflare lets no request wait on a read another one
//! started.

use bae_catalog_service::serve::{Bucket, Host, Read, ReadError, Request, Response, Service};
use bae_catalog_service::CatalogName;
use serde::{Deserialize, Serialize};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, Once};
use std::task::{Context, Poll, Waker};

/// What the service keeps between requests.
static SERVICE: Service = Service::new();

/// The requests being answered, by their numbers.
static RUNNING: Mutex<BTreeMap<u32, Running>> = Mutex::new(BTreeMap::new());

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static STARTED: Cell<u32> = const { Cell::new(0) };
    /// Where the module panicked, which the JavaScript reads after the trap.
    static PANICKED: RefCell<String> = const { RefCell::new(String::new()) };
}

/// One request being answered.
struct Running {
    exchange: Arc<Mutex<Exchange>>,
    answer: Pin<Box<dyn Future<Output = Response> + Send>>,
}

/// What passes between one request's future and the JavaScript.
struct Exchange {
    now_ms: u64,
    /// The reads wanted and not yet named to the JavaScript.
    wanted: Vec<Wanted>,
    /// Each read that hasn't been taken by the future, by its id.
    reads: HashMap<u32, Slot>,
    /// A part of the body not yet given to the JavaScript.
    part: Option<Vec<u8>>,
    asked: u32,
}

#[derive(Default)]
struct Slot {
    result: Option<Result<Vec<u8>, ReadError>>,
    waker: Option<Waker>,
}

/// One read the JavaScript does.
#[derive(Serialize)]
struct Wanted {
    id: u32,
    #[serde(flatten)]
    what: What,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum What {
    /// The bytes of a stored object.
    Object { bucket: String, key: String, range: Option<(u64, u64)> },
    /// Whether a request is within the limit: one byte, 1 or 0.
    Limit { catalog: &'static str, address: String },
}

fn lock(exchange: &Mutex<Exchange>) -> MutexGuard<'_, Exchange> {
    // The module has one thread, and nothing panics while it holds the lock.
    exchange.lock().expect("the exchange's lock is poisoned")
}

fn running() -> MutexGuard<'static, BTreeMap<u32, Running>> {
    // The module has one thread, and a panic ends the instance with its lock.
    RUNNING.lock().expect("the running requests' lock is poisoned")
}

struct WorkerHost(Arc<Mutex<Exchange>>);

impl WorkerHost {
    fn ask(&self, what: What) -> Answer {
        let mut exchange = lock(&self.0);
        exchange.asked += 1;
        let id = exchange.asked;
        exchange.wanted.push(Wanted { id, what });
        exchange.reads.insert(id, Slot::default());
        Answer { exchange: Arc::clone(&self.0), id }
    }
}

/// The bytes of one read, once the JavaScript gives them.
struct Answer {
    exchange: Arc<Mutex<Exchange>>,
    id: u32,
}

impl Future for Answer {
    type Output = Result<Vec<u8>, ReadError>;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        let mut exchange = lock(&self.exchange);
        let slot = exchange.reads.get_mut(&self.id).expect("a read is taken once");
        match slot.result.take() {
            Some(result) => {
                exchange.reads.remove(&self.id);
                Poll::Ready(result)
            }
            None => {
                slot.waker = Some(context.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// A part of the body on its way to the JavaScript.
struct Sent {
    exchange: Arc<Mutex<Exchange>>,
    part: Option<Vec<u8>>,
}

impl Future for Sent {
    type Output = Result<(), ReadError>;

    /// Waits until the step after this one, which finds the part taken.
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Self::Output> {
        let part = self.part.take();
        let mut exchange = lock(&self.exchange);
        if let Some(part) = part {
            exchange.part = Some(part);
        }
        match exchange.part {
            Some(_) => Poll::Pending,
            None => Poll::Ready(Ok(())),
        }
    }
}

impl Host for WorkerHost {
    fn read(&self, read: Read) -> impl Future<Output = Result<Vec<u8>, ReadError>> + Send {
        let bucket = match read.bucket {
            Bucket::Primary => "primary".to_string(),
            Bucket::Named(copy) => copy,
        };
        self.ask(What::Object { bucket, key: read.key, range: read.range })
    }

    fn send(&self, part: Vec<u8>) -> impl Future<Output = Result<(), ReadError>> + Send {
        Sent { exchange: Arc::clone(&self.0), part: Some(part) }
    }

    fn admits(
        &self,
        catalog: CatalogName,
        address: &str,
    ) -> impl Future<Output = Result<bool, ReadError>> + Send {
        let answer =
            self.ask(What::Limit { catalog: catalog.as_str(), address: address.to_string() });
        async move { Ok(answer.await? == [1]) }
    }

    fn now_ms(&self) -> u64 {
        lock(&self.0).now_ms
    }
}

/// A request as the JavaScript gives it.
#[derive(Deserialize)]
struct Asked {
    method: String,
    path: String,
    query: String,
    address: String,
    near: Option<String>,
    check: Option<String>,
    now_ms: u64,
}

#[derive(Serialize)]
struct Head {
    status: u16,
    headers: Vec<(&'static str, String)>,
    fault: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Step {
    Reads(Vec<Wanted>),
    /// The body is a part of the response.
    Part(bool),
    Response(Head),
}

/// Keep `step` and `body` as the output, and give where it is.
fn output(step: &Step, body: &[u8]) -> *const u8 {
    let json = serde_json::to_vec(step).expect("a step is JSON");
    let length = u32::try_from(json.len()).expect("a step is short").to_le_bytes();
    OUTPUT.with_borrow_mut(|out| {
        out.clear();
        out.extend_from_slice(&length);
        out.extend_from_slice(&json);
        out.extend_from_slice(body);
        out.as_ptr()
    })
}

/// Keep where a panic was, and not its message, which may quote a request.
fn keep_panics() {
    static HOOKED: Once = Once::new();
    HOOKED.call_once(|| {
        std::panic::set_hook(Box::new(|panic| {
            let at = panic.location().map(ToString::to_string).unwrap_or_default();
            PANICKED.set(format!("the module panicked at {at}"));
        }));
    });
}

/// Where the module panicked, as the output; empty when a trap was no panic.
#[no_mangle]
pub extern "C" fn bae_panic() -> *const u8 {
    let panicked = PANICKED.with_borrow(|panicked| panicked.clone().into_bytes());
    OUTPUT.with_borrow_mut(|out| {
        *out = panicked;
        out.as_ptr()
    })
}

/// Room for `length` bytes of input, which the JavaScript writes before its
/// next call.
#[no_mangle]
pub extern "C" fn bae_input(length: usize) -> *mut u8 {
    keep_panics();
    INPUT.with_borrow_mut(|input| {
        input.clear();
        input.resize(length, 0);
        input.as_mut_ptr()
    })
}

/// Start answering the request the input states, and give its number.
#[no_mangle]
pub extern "C" fn bae_start() -> u32 {
    let asked: Asked = INPUT
        .with_borrow(|input| serde_json::from_slice(input))
        .expect("the JavaScript states a request");
    let exchange = Arc::new(Mutex::new(Exchange {
        now_ms: asked.now_ms,
        wanted: Vec::new(),
        reads: HashMap::new(),
        part: None,
        asked: 0,
    }));
    let host = WorkerHost(Arc::clone(&exchange));
    let answer = Box::pin(async move {
        let request = Request {
            method: &asked.method,
            path: &asked.path,
            query: &asked.query,
            address: &asked.address,
            near: asked.near.as_deref(),
            check: asked.check.as_deref(),
        };
        SERVICE.handle(&host, request).await
    });
    let request = STARTED.get().wrapping_add(1);
    STARTED.set(request);
    running().insert(request, Running { exchange, answer });
    request
}

/// Go on with the request until it waits for a read, has a part of its body or
/// has its response, and give the output that says which.
#[no_mangle]
pub extern "C" fn bae_step(request: u32) -> *const u8 {
    let mut running = running();
    let state = running.get_mut(&request).expect("the request is running");
    let mut context = Context::from_waker(Waker::noop());
    match state.answer.as_mut().poll(&mut context) {
        Poll::Ready(response) => {
            running.remove(&request);
            let Response { status, headers, body, fault } = response;
            output(&Step::Response(Head { status, headers, fault }), &body)
        }
        Poll::Pending => {
            let mut exchange = lock(&state.exchange);
            match exchange.part.take() {
                Some(part) => output(&Step::Part(true), &part),
                None => output(&Step::Reads(std::mem::take(&mut exchange.wanted)), &[]),
            }
        }
    }
}

/// Give up the request, whose caller left before its body's end.
#[no_mangle]
pub extern "C" fn bae_cancel(request: u32) {
    running().remove(&request);
}

/// The length of the last output.
#[no_mangle]
pub extern "C" fn bae_output_length() -> usize {
    OUTPUT.with_borrow(Vec::len)
}

/// Give the request a read it wanted: its bytes, or with `succeeded` 0 what
/// failed, as the input.
#[no_mangle]
pub extern "C" fn bae_fulfill(request: u32, read: u32, succeeded: u32, now_ms: f64) {
    let bytes = INPUT.with_borrow_mut(std::mem::take);
    let result = match succeeded {
        0 => Err(ReadError(String::from_utf8_lossy(&bytes).into_owned())),
        _ => Ok(bytes),
    };
    let running = running();
    let state = running.get(&request).expect("the request is running");
    let mut exchange = lock(&state.exchange);
    exchange.now_ms = now_ms as u64;
    let slot = exchange.reads.get_mut(&read).expect("the read is wanted");
    slot.result = Some(result);
    if let Some(waker) = slot.waker.take() {
        drop(exchange);
        waker.wake();
    }
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
