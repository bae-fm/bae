//! The job's Worker as the job calls it: the buckets that have the data, the
//! run's log, and what the run says when it ends. Only the run's container
//! reaches the Worker at this address (service/bae-catalog-job/worker.js).

use crate::UpdateError;
use bae_util::error_text::CauseChain;
use bae_util::http::told_wait;
use bae_util::retry::{
    is_transient_status, retry_classified, ClassifiedAttempt, Repeat, RetryPolicy,
};
use coven::{Clock, ClockRef};
use reqwest::{Client, Method, RequestBuilder, StatusCode, Url};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Each request the job sends to storage or to the service is safe to send
/// again: it reads, or writes or removes what a key names. One that broke off,
/// or that Cloudflare had no room for, is sent again before the update fails.
pub(crate) const RETRY: RetryPolicy =
    RetryPolicy::exponential(5, Duration::from_secs(2), Duration::from_secs(30));

/// Send what `request` builds, again while it fails in passing, and give the
/// status and whole answer. A wait the answer asks for is kept. `failed` makes
/// the error from what went wrong.
pub(crate) async fn send_repeating<F>(
    clock: &dyn Clock,
    label: &str,
    failed: fn(String) -> UpdateError,
    request: F,
) -> Result<(StatusCode, Vec<u8>), UpdateError>
where
    F: Fn() -> RequestBuilder,
{
    retry_classified(clock, RETRY, label, || {
        let request = request();
        async move {
            let answer = async {
                let response = request.send().await?;
                let status = response.status();
                let told = told_wait(response.headers(), clock.now());
                Ok::<_, reqwest::Error>((status, told, response.bytes().await?.to_vec()))
            };
            match answer.await {
                Ok((status, told, body)) if is_transient_status(status) => {
                    let body = String::from_utf8_lossy(&body);
                    let failure = failed(format!("{label} answered {status}: {body}"));
                    ClassifiedAttempt::Failed(failure, Repeat::transient(told))
                }
                Ok((status, _, body)) => ClassifiedAttempt::Done((status, body)),
                // The label says which request this was. Its address may
                // name an artist, which no report of a failure states.
                Err(error) => ClassifiedAttempt::Failed(
                    failed(format!("{label}: {}", CauseChain(&error.without_url()))),
                    Repeat::AfterBackoff,
                ),
            }
        }
    })
    .await
}

/// What the Worker lists of a bucket at a time.
#[derive(Deserialize)]
struct Listing {
    keys: Vec<String>,
    /// Where the next part starts, when this isn't the last.
    cursor: Option<String>,
}

#[derive(Deserialize)]
struct Written {
    etag: String,
}

/// One catalog's failed update, as the email about the run tells it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failed {
    pub title: String,
    pub text: String,
}

fn failed(what: impl std::fmt::Display) -> UpdateError {
    UpdateError::Storage(what.to_string())
}

/// The JSON of the answer to a call that has to succeed.
fn parsed<T: serde::de::DeserializeOwned>(
    what: &str,
    answered: (StatusCode, Vec<u8>),
) -> Result<T, UpdateError> {
    serde_json::from_slice(&succeeded(what, answered)?)
        .map_err(|error| failed(format!("{what}: the answer doesn't parse: {error}")))
}

fn succeeded(what: &str, answered: (StatusCode, Vec<u8>)) -> Result<Vec<u8>, UpdateError> {
    match answered {
        (status, answer) if status.is_success() => Ok(answer),
        (status, answer) => {
            Err(failed(format!("{what} answered {status}: {}", String::from_utf8_lossy(&answer))))
        }
    }
}

pub struct Worker {
    http: Client,
    address: Url,
    clock: ClockRef,
}

impl Worker {
    pub fn new(address: &str, clock: ClockRef) -> Result<Self, UpdateError> {
        let address = Url::parse(address)
            .map_err(|error| UpdateError::Settings(format!("the Worker's address: {error}")))?;
        Ok(Self { http: crate::client()?, address, clock })
    }

    /// The Worker's address of the object at `key` of the bucket `copy`, or of
    /// the bucket.
    fn objects(&self, copy: &str, key: Option<&str>) -> Result<Url, UpdateError> {
        let path = match key {
            Some(key) => format!("objects/{copy}/{key}"),
            None => format!("objects/{copy}"),
        };
        self.address.join(&path).map_err(failed)
    }

    async fn call(
        &self,
        method: Method,
        url: Url,
        body: &[u8],
    ) -> Result<(StatusCode, Vec<u8>), UpdateError> {
        let label = format!("{method} {}", url.path());
        send_repeating(self.clock.as_ref(), &label, UpdateError::Storage, || {
            self.http.request(method.clone(), url.clone()).body(body.to_vec())
        })
        .await
    }

    /// The key of every object of `copy` that starts with `prefix`.
    pub(crate) async fn list(&self, copy: &str, prefix: &str) -> Result<Vec<String>, UpdateError> {
        let mut found = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let mut url = self.objects(copy, None)?;
            url.query_pairs_mut().append_pair("prefix", prefix);
            if let Some(cursor) = &cursor {
                url.query_pairs_mut().append_pair("cursor", cursor);
            }
            let answered = self.call(Method::GET, url, &[]).await?;
            let listing: Listing = parsed(&format!("listing {copy}/{prefix}"), answered)?;
            found.extend(listing.keys);
            match listing.cursor {
                Some(next) => cursor = Some(next),
                None => return Ok(found),
            }
        }
    }

    /// The object's bytes, or `None` when there is no such object.
    pub(crate) async fn get(&self, copy: &str, key: &str) -> Result<Option<Vec<u8>>, UpdateError> {
        match self.call(Method::GET, self.objects(copy, Some(key))?, &[]).await? {
            (StatusCode::NOT_FOUND, _) => Ok(None),
            answered => succeeded(&format!("reading {copy}/{key}"), answered).map(Some),
        }
    }

    /// Store `bytes`, and check that what Cloudflare stored is them.
    pub(crate) async fn put(&self, copy: &str, key: &str, bytes: &[u8]) -> Result<(), UpdateError> {
        let digest = hex::encode(<md5::Md5 as md5::Digest>::digest(bytes));
        let answered = self.call(Method::PUT, self.objects(copy, Some(key))?, bytes).await?;
        let object: Written = parsed(&format!("writing {copy}/{key}"), answered)?;
        match object.etag == digest {
            true => Ok(()),
            false => Err(failed(format!(
                "{copy}/{key} was stored as {}, and its bytes are {digest}",
                object.etag
            ))),
        }
    }

    /// Remove the object, which is done when there is none.
    pub(crate) async fn delete(&self, copy: &str, key: &str) -> Result<(), UpdateError> {
        let answered = self.call(Method::DELETE, self.objects(copy, Some(key))?, &[]).await?;
        succeeded(&format!("removing {copy}/{key}"), answered).map(drop)
    }

    /// Keep `log` as the run's log, in place of what was kept before.
    pub(crate) async fn keep_log(&self, log: &[u8]) -> Result<(), UpdateError> {
        let url = self.address.join("log").map_err(failed)?;
        succeeded("keeping the log", self.call(Method::PUT, url, log).await?).map(drop)
    }

    /// Say that the run has ended, and what failed in it.
    pub(crate) async fn end(&self, failures: &[Failed]) -> Result<(), UpdateError> {
        let url = self.address.join("ended").map_err(failed)?;
        let body = serde_json::to_vec(failures).map_err(crate::BuildError::Json)?;
        succeeded("ending the run", self.call(Method::PUT, url, &body).await?).map(drop)
    }
}
