//! The buckets the service reads, through Cloudflare's API.

use crate::UpdateError;
use bae_util::error_text::CauseChain;
use bae_util::http::told_wait;
use bae_util::retry::{
    is_transient_status, retry_classified, ClassifiedAttempt, Repeat, RetryPolicy,
};
use coven::{Clock, ClockRef};
use reqwest::{Client, Method, RequestBuilder, StatusCode, Url};
use serde::de::IgnoredAny;
use serde::Deserialize;
use std::future::Future;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

/// How long a token the command gave is used before the command is asked
/// again, which gives a new one where the last one ran out.
const TOKEN_KEPT: Duration = Duration::from_secs(300);

/// Each request the job sends to storage or to the service is safe to send
/// again: it reads, or writes or removes what a key names. One that broke off,
/// or that Cloudflare had no room for, is sent again before the update fails.
pub(crate) const RETRY: RetryPolicy =
    RetryPolicy::exponential(5, Duration::from_secs(2), Duration::from_secs(30));

/// Send what `request` builds, again while it fails in passing, and give the
/// status and whole answer. A wait the answer asks for is kept. `failed` makes
/// the error from what went wrong.
pub(crate) async fn send_repeating<F, Built>(
    clock: &dyn Clock,
    label: &str,
    failed: fn(String) -> UpdateError,
    request: F,
) -> Result<(StatusCode, Vec<u8>), UpdateError>
where
    F: Fn() -> Built,
    Built: Future<Output = Result<RequestBuilder, UpdateError>>,
{
    retry_classified(clock, RETRY, label, || {
        let built = request();
        async move {
            let request = match built.await {
                Ok(request) => request,
                Err(error) => return ClassifiedAttempt::Failed(error, Repeat::Never),
            };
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

pub(crate) struct Buckets {
    http: Client,
    /// Cloudflare's API, without a final `/`.
    api: Url,
    account: String,
    token_command: Vec<String>,
    /// Tells how old the kept token is.
    clock: ClockRef,
    /// The token, and when the command gave it.
    token: Mutex<Option<(String, Duration)>>,
}

/// An object as a listing states it.
#[derive(Debug, Deserialize)]
pub(crate) struct Stored {
    pub(crate) key: String,
}

/// What Cloudflare's API answers a call with.
#[derive(Deserialize)]
struct Answered<T> {
    success: bool,
    #[serde(default)]
    errors: Vec<ApiError>,
    /// Null where the call failed.
    result: Option<T>,
    result_info: Option<ListingInfo>,
}

#[derive(Deserialize)]
struct ApiError {
    code: i64,
    message: String,
}

#[derive(Deserialize)]
struct ListingInfo {
    cursor: Option<String>,
    #[serde(default)]
    is_truncated: bool,
}

#[derive(Deserialize)]
struct WrittenObject {
    etag: String,
}

fn failed(what: impl std::fmt::Display) -> UpdateError {
    UpdateError::Storage(what.to_string())
}

/// What a failed call answered: its status, and what Cloudflare says of it, or
/// the whole answer where it names no error.
fn refusal(status: StatusCode, answer: &[u8]) -> String {
    let said = match serde_json::from_slice::<Answered<IgnoredAny>>(answer) {
        Ok(answered) if !answered.errors.is_empty() => answered
            .errors
            .iter()
            .map(|error| format!("{} ({})", error.message, error.code))
            .collect::<Vec<_>>()
            .join(", "),
        _ => String::from_utf8_lossy(answer).into_owned(),
    };
    format!("answered {status}: {said}")
}

/// The answer of a call that Cloudflare says succeeded, with its result.
fn result_of<T: serde::de::DeserializeOwned>(
    what: &str,
    status: StatusCode,
    answer: &[u8],
) -> Result<(T, Option<ListingInfo>), UpdateError> {
    if !status.is_success() {
        return Err(failed(format!("{what} {}", refusal(status, answer))));
    }
    let answered: Answered<T> = serde_json::from_slice(answer)
        .map_err(|error| failed(format!("{what} answered {status}: {error}")))?;
    let why = match answered.result {
        Some(result) if answered.success => return Ok((result, answered.result_info)),
        Some(_) => "success is false",
        None => "the result is null",
    };
    Err(failed(format!("{what} {}, and {why}", refusal(status, answer))))
}

impl Buckets {
    pub(crate) fn new(
        http: Client,
        api: Url,
        account: String,
        token_command: Vec<String>,
        clock: ClockRef,
    ) -> Self {
        Self { http, api, account, token_command, clock, token: Mutex::default() }
    }

    fn kept(&self) -> MutexGuard<'_, Option<(String, Duration)>> {
        self.token.lock().expect("the token's lock is poisoned")
    }

    async fn token(&self) -> Result<String, UpdateError> {
        if let Some((token, at)) = &*self.kept() {
            if self.clock.elapsed() - *at < TOKEN_KEPT {
                return Ok(token.clone());
            }
        }
        let output = crate::run(&self.token_command).await?;
        let token = output
            .lines()
            .map(str::trim)
            .rfind(|line| !line.is_empty())
            .ok_or_else(|| failed("the token command printed no token"))?
            .to_string();
        *self.kept() = Some((token.clone(), self.clock.elapsed()));
        Ok(token)
    }

    fn objects(&self, bucket: &str, key: Option<&str>) -> Result<Url, UpdateError> {
        let mut url = format!(
            "{}/accounts/{}/r2/buckets/{bucket}/objects",
            self.api.as_str().trim_end_matches('/'),
            self.account
        );
        if let Some(key) = key {
            url.push('/');
            url.push_str(key);
        }
        Url::parse(&url).map_err(failed)
    }

    /// Cloudflare's status and whole answer to one call. A token it refuses
    /// is one that ran out or was revoked, so the token command is asked for a
    /// new one and the call is made once more.
    async fn call(
        &self,
        method: Method,
        url: Url,
        body: Option<&[u8]>,
    ) -> Result<(StatusCode, Vec<u8>), UpdateError> {
        let answered = self.send(method.clone(), url.clone(), body).await?;
        match answered.0 {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                *self.kept() = None;
                self.send(method, url, body).await
            }
            _ => Ok(answered),
        }
    }

    async fn send(
        &self,
        method: Method,
        url: Url,
        body: Option<&[u8]>,
    ) -> Result<(StatusCode, Vec<u8>), UpdateError> {
        let label = format!("{method} {}", url.path());
        send_repeating(self.clock.as_ref(), &label, UpdateError::Storage, || async {
            // Asked for each try, as one may start long after the last and the
            // token have run out.
            let token = self.token().await?;
            let request = self.http.request(method.clone(), url.clone()).bearer_auth(token);
            Ok(match body {
                Some(body) => request.body(body.to_vec()),
                None => request,
            })
        })
        .await
    }

    /// Every object of `bucket` whose key starts with `prefix`.
    pub(crate) async fn list(
        &self,
        bucket: &str,
        prefix: &str,
    ) -> Result<Vec<Stored>, UpdateError> {
        let mut found = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let mut url = self.objects(bucket, None)?;
            url.query_pairs_mut().append_pair("prefix", prefix);
            if let Some(cursor) = &cursor {
                url.query_pairs_mut().append_pair("cursor", cursor);
            }
            let (status, answer) = self.call(Method::GET, url, None).await?;
            let what = format!("listing {bucket}/{prefix}");
            // A null list is a failure, never an empty one, which would leave
            // uploads behind.
            let (result, info) = result_of::<Vec<Stored>>(&what, status, &answer)?;
            found.extend(result);
            match info {
                Some(ListingInfo { cursor: Some(next), is_truncated: true }) => cursor = Some(next),
                Some(ListingInfo { cursor: None, is_truncated: true }) => {
                    return Err(failed("a listing is cut short and names no cursor"))
                }
                Some(ListingInfo { is_truncated: false, .. }) | None => return Ok(found),
            }
        }
    }

    /// The object's bytes, or `None` when there is no such object.
    pub(crate) async fn get(
        &self,
        bucket: &str,
        key: &str,
    ) -> Result<Option<Vec<u8>>, UpdateError> {
        match self.call(Method::GET, self.objects(bucket, Some(key))?, None).await? {
            (StatusCode::NOT_FOUND, _) => Ok(None),
            (status, bytes) if status.is_success() => Ok(Some(bytes)),
            (status, answer) => {
                Err(failed(format!("reading {bucket}/{key} {}", refusal(status, &answer))))
            }
        }
    }

    /// Store `bytes`, and check that what Cloudflare stored is them.
    pub(crate) async fn put(
        &self,
        bucket: &str,
        key: &str,
        bytes: &[u8],
    ) -> Result<(), UpdateError> {
        let digest = hex::encode(<md5::Md5 as md5::Digest>::digest(bytes));
        let url = self.objects(bucket, Some(key))?;
        let (status, answer) = self.call(Method::PUT, url, Some(bytes)).await?;
        let what = format!("writing {bucket}/{key}");
        let (object, _) = result_of::<WrittenObject>(&what, status, &answer)?;
        match object.etag == digest {
            true => Ok(()),
            false => Err(failed(format!(
                "{bucket}/{key} was stored as {}, and its bytes are {digest}",
                object.etag
            ))),
        }
    }

    /// Remove the object, which is done when there is none: a removal made
    /// again after its answer was lost finds nothing.
    pub(crate) async fn delete(&self, bucket: &str, key: &str) -> Result<(), UpdateError> {
        let (status, answer) =
            self.call(Method::DELETE, self.objects(bucket, Some(key))?, None).await?;
        if status == StatusCode::NOT_FOUND {
            return Ok(());
        }
        let what = format!("removing {bucket}/{key}");
        let refused = || failed(format!("{what} {}", refusal(status, &answer)));
        if !status.is_success() {
            return Err(refused());
        }
        let answered: Answered<IgnoredAny> = serde_json::from_slice(&answer)
            .map_err(|error| failed(format!("{what} answered {status}: {error}")))?;
        match answered.success {
            true => Ok(()),
            false => Err(refused()),
        }
    }
}
