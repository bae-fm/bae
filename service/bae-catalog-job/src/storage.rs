//! The buckets the service reads, through Cloudflare's API.

use crate::UpdateError;
use coven::ClockRef;
use reqwest::{Client, Method, StatusCode, Url};
use serde::Deserialize;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

/// How long a token the command gave is used before the command is asked
/// again, which gives a new one where the last one ran out.
const TOKEN_KEPT: Duration = Duration::from_secs(300);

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

#[derive(Deserialize)]
struct Listing {
    success: bool,
    result: Vec<Stored>,
    result_info: Option<ListingInfo>,
}

#[derive(Deserialize)]
struct ListingInfo {
    cursor: Option<String>,
    #[serde(default)]
    is_truncated: bool,
}

#[derive(Deserialize)]
struct Written {
    success: bool,
    result: Option<WrittenObject>,
}

#[derive(Deserialize)]
struct WrittenObject {
    etag: String,
}

fn failed(what: impl std::fmt::Display) -> UpdateError {
    UpdateError::Storage(what.to_string())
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

    async fn call(
        &self,
        method: Method,
        url: Url,
        body: Option<Vec<u8>>,
    ) -> Result<reqwest::Response, UpdateError> {
        let mut request = self.http.request(method, url).bearer_auth(self.token().await?);
        if let Some(body) = body {
            request = request.body(body);
        }
        request.send().await.map_err(failed)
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
            let response = self.call(Method::GET, url, None).await?;
            let status = response.status();
            let listing: Listing = response.json().await.map_err(failed)?;
            if !status.is_success() || !listing.success {
                return Err(failed(format!("listing {bucket}/{prefix} answered {status}")));
            }
            found.extend(listing.result);
            match listing.result_info {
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
        let response = self.call(Method::GET, self.objects(bucket, Some(key))?, None).await?;
        match response.status() {
            StatusCode::NOT_FOUND => Ok(None),
            status if status.is_success() => {
                Ok(Some(response.bytes().await.map_err(failed)?.to_vec()))
            }
            status => Err(failed(format!("reading {bucket}/{key} answered {status}"))),
        }
    }

    /// Store `bytes`, and check that what Cloudflare stored is them.
    pub(crate) async fn put(
        &self,
        bucket: &str,
        key: &str,
        bytes: Vec<u8>,
    ) -> Result<(), UpdateError> {
        let digest = hex::encode(<md5::Md5 as md5::Digest>::digest(&bytes));
        let url = self.objects(bucket, Some(key))?;
        let response = self.call(Method::PUT, url, Some(bytes)).await?;
        let status = response.status();
        let written: Written = response.json().await.map_err(failed)?;
        match written.result {
            Some(object) if status.is_success() && written.success => match object.etag == digest {
                true => Ok(()),
                false => Err(failed(format!(
                    "{bucket}/{key} was stored as {}, and its bytes are {digest}",
                    object.etag
                ))),
            },
            _ => Err(failed(format!("writing {bucket}/{key} answered {status}"))),
        }
    }

    /// Remove the object, which a listing just named.
    pub(crate) async fn delete(&self, bucket: &str, key: &str) -> Result<(), UpdateError> {
        let response = self.call(Method::DELETE, self.objects(bucket, Some(key))?, None).await?;
        match response.status() {
            status if status.is_success() => Ok(()),
            status => Err(failed(format!("removing {bucket}/{key} answered {status}"))),
        }
    }
}
