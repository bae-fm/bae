use std::{
    io::{self, Read},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use reqwest::{blocking::Client, redirect::Policy, Url};
use serde::de::DeserializeOwned;

use super::{
    release::{GithubAsset, Release},
    UpdateError,
};

const API: &str = "https://api.github.com/repos/bae-fm/bae";
const DOWNLOAD: &str = "https://github.com/bae-fm/bae/releases/download";
const PAGE_SIZE: usize = 100;
const MAX_PAGES: usize = 40;
const MAX_PAGE_BYTES: u64 = 8 * 1024 * 1024;

pub(super) trait ReleaseSource {
    fn releases(&self, cancelled: &AtomicBool) -> Result<Vec<Release>, UpdateError>;
    fn assets(
        &self,
        release: &Release,
        cancelled: &AtomicBool,
    ) -> Result<Vec<GithubAsset>, UpdateError>;
    fn download(
        &self,
        release: &Release,
        asset: &GithubAsset,
        cancelled: &AtomicBool,
    ) -> Result<impl Read, UpdateError>;
}

#[derive(Clone)]
pub(super) struct Github {
    client: Client,
}

impl Github {
    pub(super) fn new() -> Result<Self, UpdateError> {
        let client = Client::builder()
            .user_agent("bae-desktop-updater")
            .https_only(true)
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(120))
            .redirect(Policy::custom(|attempt| {
                let from_download = attempt
                    .previous()
                    .first()
                    .is_some_and(|url| url.as_str().starts_with(DOWNLOAD));
                if from_download && attempt.previous().len() <= 3 && asset_delivery(attempt.url()) {
                    attempt.follow()
                } else {
                    attempt.error("GitHub redirected an update request outside asset delivery")
                }
            }))
            .build()?;
        Ok(Self { client })
    }

    fn pages<T: DeserializeOwned>(
        &self,
        collection: &str,
        cancelled: &AtomicBool,
    ) -> Result<Vec<T>, UpdateError> {
        let mut result = Vec::new();
        for page in 1..=MAX_PAGES {
            check_cancelled(cancelled)?;
            let url = format!("{API}/{collection}?per_page={PAGE_SIZE}&page={page}");
            let response = self.client.get(url).send()?.error_for_status()?;
            let mut body = Vec::new();
            response
                .take(MAX_PAGE_BYTES + 1)
                .read_to_end(&mut body)
                .map_err(UpdateError::NetworkBody)?;
            if body.len() as u64 > MAX_PAGE_BYTES {
                return Err(UpdateError::Release(
                    "GitHub returned an oversized release listing".into(),
                ));
            }
            let entries: Vec<T> = serde_json::from_slice(&body).map_err(UpdateError::Listing)?;
            let last = entries.len() < PAGE_SIZE;
            result.extend(entries);
            if last {
                return Ok(result);
            }
        }
        Err(UpdateError::Release("GitHub returned too many pages of release data".into()))
    }
}

impl ReleaseSource for Github {
    fn releases(&self, cancelled: &AtomicBool) -> Result<Vec<Release>, UpdateError> {
        self.pages("releases", cancelled)
    }

    fn assets(
        &self,
        release: &Release,
        cancelled: &AtomicBool,
    ) -> Result<Vec<GithubAsset>, UpdateError> {
        self.pages(&format!("releases/{}/assets", release.id), cancelled)
    }

    fn download(
        &self,
        release: &Release,
        asset: &GithubAsset,
        cancelled: &AtomicBool,
    ) -> Result<impl Read, UpdateError> {
        check_cancelled(cancelled)?;
        let response = self
            .client
            .get(format!("{DOWNLOAD}/{}/{}", release.tag_name, asset.name))
            .send()?
            .error_for_status()?;
        if !response.status().is_success() {
            return Err(UpdateError::Release(format!(
                "GitHub returned HTTP {} for {}",
                response.status(),
                asset.name
            )));
        }
        if response.content_length().is_some_and(|length| length != asset.size) {
            return Err(UpdateError::Release(format!(
                "GitHub returned the wrong byte count for {}",
                asset.name
            )));
        }
        Ok(response)
    }
}

fn asset_delivery(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port_or_known_default() == Some(443)
        && url.username().is_empty()
        && url.password().is_none()
        && matches!(
            url.host_str(),
            Some("release-assets.githubusercontent.com" | "objects.githubusercontent.com")
        )
}

pub(super) fn check_cancelled(cancelled: &AtomicBool) -> Result<(), UpdateError> {
    if cancelled.load(Ordering::Relaxed) {
        Err(UpdateError::Cancelled)
    } else {
        Ok(())
    }
}

pub(super) fn read_asset(reader: impl Read, asset: &GithubAsset) -> Result<Vec<u8>, UpdateError> {
    let mut bytes = Vec::new();
    reader.take(asset.size + 1).read_to_end(&mut bytes).map_err(UpdateError::NetworkBody)?;
    if bytes.len() as u64 != asset.size {
        return Err(UpdateError::Release(format!(
            "GitHub returned the wrong byte count for {}",
            asset.name
        )));
    }
    Ok(bytes)
}

pub(super) fn download_chunk(
    reader: &mut impl Read,
    buffer: &mut [u8],
) -> Result<usize, UpdateError> {
    loop {
        match reader.read(buffer) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            result => return result.map_err(UpdateError::NetworkBody),
        }
    }
}
