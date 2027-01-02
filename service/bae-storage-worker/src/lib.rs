//! bae's storage service as a WebAssembly module that a Cloudflare Worker runs
//! (spec/bae.md §10.2). coven has the service's rules; this module gives them
//! what they take from the program that runs them, and the Worker's JavaScript
//! (worker.js) gives this module the records, the clock and the way to the
//! storage supplier.
//!
//! An instance of the module has one library, in one Durable Object. The
//! JavaScript writes its input where [`bae_input`] says. It opens the library
//! with [`bae_open`], and begins a run with [`bae_answer`] or [`bae_tidy`]. The
//! output of a run is its result, or a request to the supplier whose response
//! the JavaScript gives back with [`bae_go_on`]. The module calls the
//! JavaScript for the records, which a Durable Object reads and writes at once.
//!
//! An output, and the supplier's response, is a length in 4 bytes, little end
//! first, then JSON of that length, then a body.

mod framing;
mod host;

use coven_service::{Library, Region, StoreId};
use framing::framed;
use host::{BucketResponse, Settings, WorkerHost};
use serde::{Deserialize, Serialize};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Once;
use std::task::{Context, Poll, Waker};
use uuid::Uuid;

type Run = Pin<Box<dyn Future<Output = (Done, Vec<u8>)>>>;

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static LIBRARY: OnceCell<&'static Library<WorkerHost>> = const { OnceCell::new() };
    /// The runs that wait for the supplier, by their numbers.
    static RUNNING: RefCell<BTreeMap<u32, Run>> = const { RefCell::new(BTreeMap::new()) };
    static STARTED: Cell<u32> = const { Cell::new(0) };
    /// Where the module panicked, which the JavaScript reads after the trap.
    static PANICKED: RefCell<String> = const { RefCell::new(String::new()) };
}

/// What opens the library.
#[derive(Deserialize)]
struct Opened {
    store: Uuid,
    #[serde(flatten)]
    settings: Settings,
}

/// The result of a run.
#[derive(Serialize)]
struct Done {
    /// Whether the run did its work. An answer that refuses a device did.
    succeeded: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Output {
    /// The run ended.
    Done(Done),
    /// The run waits for the supplier's response to this request, whose body
    /// follows.
    Send { run: u32, method: &'static str, url: String },
}

/// The input, which the JavaScript wrote.
fn input() -> Vec<u8> {
    INPUT.with_borrow_mut(std::mem::take)
}

/// Keep the output, and give where it is.
fn output(output: &Output, body: &[u8]) -> *const u8 {
    let framed = framed(output, body);
    OUTPUT.with_borrow_mut(|out| {
        *out = framed;
        out.as_ptr()
    })
}

fn library() -> &'static Library<WorkerHost> {
    LIBRARY.with(|library| *library.get().expect("the JavaScript opened the library"))
}

/// Keep where a panic was, and not its message, which may quote a request.
fn keep_panics() {
    static HOOKED: Once = Once::new();
    HOOKED.call_once(|| {
        // The module's hook before this one has nowhere to print. A native
        // test's prints what failed.
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            let at = panic.location().map(ToString::to_string).unwrap_or_default();
            PANICKED.set(format!("the module panicked at {at}"));
            before(panic);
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
/// next call, or before it returns to the module's.
#[no_mangle]
pub extern "C" fn bae_input(length: usize) -> *mut u8 {
    keep_panics();
    INPUT.with_borrow_mut(|input| {
        input.clear();
        input.resize(length, 0);
        input.as_mut_ptr()
    })
}

/// The length of the last output.
#[no_mangle]
pub extern "C" fn bae_output_length() -> usize {
    OUTPUT.with_borrow(Vec::len)
}

/// Open the library that the input names, with the service's settings.
#[no_mangle]
pub extern "C" fn bae_open() {
    let Opened { store, settings } =
        serde_json::from_slice(&input()).expect("the JavaScript states the settings");
    let (host, service) = settings.read().expect("the service's settings");
    // The instance has the library until it ends, and each run borrows it.
    let library = Box::leak(Box::new(Library::new(host, service, StoreId(store))));
    LIBRARY.with(|opened| assert!(opened.set(library).is_ok(), "an instance opens one library"));
}

/// Answer the request whose body is the input. `in_europe` is 1 for a request
/// that came from Europe. The result's body is the answer's.
#[no_mangle]
pub extern "C" fn bae_answer(in_europe: u32) -> *const u8 {
    let (library, body) = (library(), input());
    let region = if in_europe == 1 { Region::Europe } else { Region::UnitedStates };
    begin(Box::pin(async move { (Done { succeeded: true }, library.answer(region, &body).await) }))
}

/// Remove from the supplier what the library no longer has there.
#[no_mangle]
pub extern "C" fn bae_tidy() -> *const u8 {
    let library = library();
    begin(Box::pin(async move { (Done { succeeded: library.tidy().await.is_ok() }, Vec::new()) }))
}

fn begin(run: Run) -> *const u8 {
    let number = STARTED.get().wrapping_add(1);
    STARTED.set(number);
    poll(number, run)
}

/// Go on with the run, whose request to the supplier has its response in the
/// input. With `succeeded` 0 the input is the text of what failed.
#[no_mangle]
pub extern "C" fn bae_go_on(run: u32, succeeded: u32) -> *const u8 {
    let input = input();
    host::respond(match succeeded {
        0 => Err(host::text(input)),
        _ => Ok(BucketResponse::read(&input)),
    });
    let waiting = RUNNING.with_borrow_mut(|running| running.remove(&run));
    poll(run, waiting.expect("the run waits for the supplier"))
}

/// Run until the run ends or asks for a request to the supplier.
fn poll(number: u32, mut run: Run) -> *const u8 {
    match run.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready((done, body)) => output(&Output::Done(done), &body),
        Poll::Pending => {
            let request = host::asked().expect("a run that waits asked the supplier");
            RUNNING.with_borrow_mut(|running| running.insert(number, run));
            let (method, url) = (request.method, request.url);
            output(&Output::Send { run: number, method, url }, &request.body)
        }
    }
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
