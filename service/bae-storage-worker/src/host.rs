//! What coven's rules take from the program that runs them, from the Worker's
//! JavaScript.

use crate::framing;
use coven_service::{
    BucketRequest, BucketSettings, Host, PermitKey, RecordChange, Region, SecretText,
    ServiceSettings,
};
use serde::Deserialize;
use std::cell::RefCell;
use std::future::{poll_fn, Future};
use std::task::Poll;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uuid::Uuid;

/// The functions of the Worker's JavaScript (worker.js), which the module
/// imports. Each pointer and length is of bytes that the function reads before
/// it writes the input.
mod js {
    #[cfg_attr(target_arch = "wasm32", link(wasm_import_module = "env"))]
    extern "C" {
        /// The Unix millisecond.
        pub(super) fn bae_now() -> f64;
        /// Write random bytes.
        pub(super) fn bae_random(at: *mut u8, length: usize);
        /// Write the record at a key as the input.
        pub(super) fn bae_read(key: *const u8, length: usize) -> i32;
        /// Write at most `limit` records as the input, or with `limit` 0 each
        /// one: each key and its bytes, each after its length. The bytes name a
        /// prefix, and after it the last key of the listing so far if there is
        /// one.
        pub(super) fn bae_list(asked: *const u8, length: usize, limit: i32) -> i32;
        /// Make the changes together. Each is a key and, after a byte 1, the
        /// bytes to put there; after a byte 0 the key goes.
        pub(super) fn bae_commit(changes: *const u8, length: usize) -> i32;
        /// Ask for [`crate::bae_tidy`] at a Unix millisecond.
        pub(super) fn bae_tidy_at(time: f64) -> i32;
        /// Keep what failed in the service.
        pub(super) fn bae_failed(text: *const u8, length: usize);
    }
}

/// What a function of the JavaScript returns: it did it, there is nothing
/// there, or it failed and its text is the input.
const DONE: i32 = 1;
const NOTHING: i32 = 0;

/// The limit of a listing that asks for each record.
const NO_LIMIT: i32 = 0;

/// The JavaScript's text of what failed.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub(crate) struct JsError(String);

/// The text that the JavaScript gave of what failed.
pub(crate) fn text(bytes: Vec<u8>) -> JsError {
    JsError(String::from_utf8_lossy(&bytes).into_owned())
}

/// Whether a function of the JavaScript did it, or there was nothing there.
fn called(returned: i32) -> Result<bool, JsError> {
    match returned {
        DONE => Ok(true),
        NOTHING => Ok(false),
        _ => Err(text(crate::input())),
    }
}

/// A bucket as the Worker's secrets state it.
#[derive(Deserialize)]
struct Bucket {
    endpoint: String,
    region: String,
    bucket: String,
    access_key_id: String,
    secret_access_key: String,
}

/// The service's settings as the Worker's JavaScript states them.
#[derive(Deserialize)]
pub(crate) struct Settings {
    address: String,
    permit_key: String,
    europe: Option<Bucket>,
    united_states: Option<Bucket>,
}

impl Settings {
    pub(crate) fn read(self) -> Result<(WorkerHost, ServiceSettings), Box<dyn std::error::Error>> {
        let bucket = |bucket: Bucket| BucketSettings {
            endpoint: bucket.endpoint,
            region: bucket.region,
            bucket: bucket.bucket,
            access_key_id: bucket.access_key_id,
            secret: SecretText::new(bucket.secret_access_key),
        };
        let host = WorkerHost {
            europe: self.europe.map(bucket),
            united_states: self.united_states.map(bucket),
        };
        let permits = PermitKey::parse(&self.permit_key)?;
        let settings = ServiceSettings {
            address: self.address,
            permits,
            listing_page: 500,
            link_bytes: 32 * 1024 * 1024,
        };
        Ok((host, settings))
    }
}

/// The supplier's response as the JavaScript states it, before its body.
#[derive(Deserialize)]
struct Head {
    status: u16,
    headers: Vec<(String, String)>,
}

/// The supplier's response.
pub(crate) struct BucketResponse(coven_service::BucketResponse);

impl BucketResponse {
    pub(crate) fn read(input: &[u8]) -> Self {
        let (Head { status, headers }, body) = framing::read(input);
        Self(coven_service::BucketResponse { status, headers, body: body.to_vec() })
    }
}

thread_local! {
    /// The request that the run being polled makes of the supplier.
    static ASKED: RefCell<Option<BucketRequest>> = const { RefCell::new(None) };
    /// The response to the request of the run being polled.
    static RESPONSE: RefCell<Option<Result<BucketResponse, JsError>>> = const { RefCell::new(None) };
}

/// The request that the run just polled waits for.
pub(crate) fn asked() -> Option<BucketRequest> {
    ASKED.take()
}

/// Give the run that is polled next the response it waits for.
pub(crate) fn respond(response: Result<BucketResponse, JsError>) {
    RESPONSE.set(Some(response));
}

/// The records, the clock and the supplier of one library.
pub(crate) struct WorkerHost {
    europe: Option<BucketSettings>,
    united_states: Option<BucketSettings>,
}

// Safety of each call below: the JavaScript reads or writes the bytes that the
// call names before it returns, and the module's memory has them until then.
impl Host for WorkerHost {
    type Error = JsError;

    fn now(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_millis(unsafe { js::bae_now() } as u64)
    }

    fn new_id(&self) -> Uuid {
        let mut bytes = [0; 16];
        unsafe { js::bae_random(bytes.as_mut_ptr(), bytes.len()) };
        uuid::Builder::from_random_bytes(bytes).into_uuid()
    }

    fn read(&self, key: &str) -> Result<Option<Vec<u8>>, JsError> {
        let found = called(unsafe { js::bae_read(key.as_ptr(), key.len()) })?;
        Ok(found.then(crate::input))
    }

    fn list(
        &self,
        prefix: &str,
        after: Option<&str>,
        limit: usize,
    ) -> Result<Vec<(String, Vec<u8>)>, JsError> {
        let mut asked = Vec::new();
        framing::put(&mut asked, prefix.as_bytes());
        if let Some(after) = after {
            framing::put(&mut asked, after.as_bytes());
        }
        // The JavaScript gets a number of 32 bits with a sign, and a library has
        // fewer records than the most that it can state.
        let limit = i32::try_from(limit).unwrap_or(NO_LIMIT);
        called(unsafe { js::bae_list(asked.as_ptr(), asked.len(), limit) })?;
        let input = crate::input();
        let (mut listed, mut left) = (Vec::new(), input.as_slice());
        while !left.is_empty() {
            let key = std::str::from_utf8(framing::take(&mut left)).expect("a key is text");
            listed.push((key.to_owned(), framing::take(&mut left).to_vec()));
        }
        Ok(listed)
    }

    fn commit(&self, changes: Vec<RecordChange>) -> Result<(), JsError> {
        let mut stated = Vec::new();
        for change in changes {
            match change {
                RecordChange::Put(key, bytes) => {
                    framing::put(&mut stated, key.as_bytes());
                    stated.push(1);
                    framing::put(&mut stated, &bytes);
                }
                RecordChange::Remove(key) => {
                    framing::put(&mut stated, key.as_bytes());
                    stated.push(0);
                }
            }
        }
        called(unsafe { js::bae_commit(stated.as_ptr(), stated.len()) }).map(drop)
    }

    fn tidy_at(&self, time: SystemTime) -> Result<(), JsError> {
        let since = time.duration_since(UNIX_EPOCH).expect("a time to tidy is past 1970");
        called(unsafe { js::bae_tidy_at(since.as_millis() as f64) }).map(drop)
    }

    fn bucket(&self, region: Region) -> Option<&BucketSettings> {
        match region {
            Region::Europe => self.europe.as_ref(),
            Region::UnitedStates => self.united_states.as_ref(),
        }
    }

    fn send(
        &self,
        request: BucketRequest,
    ) -> impl Future<Output = Result<coven_service::BucketResponse, JsError>> {
        let mut request = Some(request);
        poll_fn(move |_| match request.take() {
            Some(request) => {
                ASKED.set(Some(request));
                Poll::Pending
            }
            None => {
                let response = RESPONSE.take().expect("the run goes on with its response");
                Poll::Ready(response.map(|BucketResponse(response)| response))
            }
        })
    }

    fn failed(&self, doing: &str, error: &dyn std::error::Error) {
        let mut text = format!("{doing}: {error}");
        let mut source = error.source();
        while let Some(cause) = source {
            text.push_str(": ");
            text.push_str(&kept(cause));
            source = cause.source();
        }
        unsafe { js::bae_failed(text.as_ptr(), text.len()) };
    }
}

/// What the service keeps of a cause. The message of a JSON error quotes the
/// request, so the service keeps what kind of error it is and where it is.
fn kept(cause: &(dyn std::error::Error + 'static)) -> String {
    match cause.downcast_ref::<serde_json::Error>() {
        Some(json) => {
            let (kind, line, column) = (json.classify(), json.line(), json.column());
            format!("a JSON error ({kind:?}) at line {line}, column {column}")
        }
        None => cause.to_string(),
    }
}

#[cfg(test)]
#[path = "host_tests.rs"]
pub(crate) mod tests;
