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

/// Where releases come from: GitHub, or a test's fixtures.
pub(super) trait ReleaseSource: Send + Sync {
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
    ) -> Result<Box<dyn Read + '_>, UpdateError>;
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
        pages(collection, cancelled, |url| Ok(self.client.get(url).send()?.error_for_status()?))
    }
}

fn pages<T: DeserializeOwned, R: Read>(
    collection: &str,
    cancelled: &AtomicBool,
    mut read_page: impl FnMut(String) -> Result<R, UpdateError>,
) -> Result<Vec<T>, UpdateError> {
    let mut result = Vec::new();
    for page in 1..=MAX_PAGES {
        check_cancelled(cancelled)?;
        let url = format!("{API}/{collection}?per_page={PAGE_SIZE}&page={page}");
        let mut body = Vec::new();
        read_page(url)?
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
    ) -> Result<Box<dyn Read + '_>, UpdateError> {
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
        Ok(Box::new(response))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_full_pages_and_stops_at_the_short_page() {
        let mut requests = Vec::new();
        let entries = pages::<usize, _>("releases", &AtomicBool::new(false), |url| {
            requests.push(url);
            let first = (requests.len() - 1) * PAGE_SIZE;
            let end = (first + PAGE_SIZE).min(2 * PAGE_SIZE + 1);
            Ok(io::Cursor::new(serde_json::to_vec(&(first..end).collect::<Vec<_>>()).unwrap()))
        })
        .unwrap();
        let expected_urls: Vec<_> = (1..=3)
            .map(|page| {
                format!("https://api.github.com/repos/bae-fm/bae/releases?per_page=100&page={page}")
            })
            .collect();
        assert_eq!(requests, expected_urls);
        assert_eq!(entries, (0..=2 * PAGE_SIZE).collect::<Vec<_>>());
    }

    #[test]
    fn an_empty_first_page_has_no_releases() {
        let result = pages::<Release, _>("releases", &AtomicBool::new(false), |url| {
            assert!(url.ends_with("&page=1"));
            Ok(b"[]".as_slice())
        })
        .unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn refuses_a_listing_that_would_need_more_than_the_page_limit() {
        let full = serde_json::to_vec(&vec![0; PAGE_SIZE]).unwrap();
        let mut requests = 0;
        let result = pages::<usize, _>("releases", &AtomicBool::new(false), |_| {
            requests += 1;
            Ok(full.as_slice())
        });
        assert!(
            matches!(result, Err(UpdateError::Release(message)) if message.contains("too many pages"))
        );
        assert_eq!(requests, MAX_PAGES);
    }

    #[test]
    fn refuses_a_page_over_the_byte_limit() {
        let result = pages::<Release, _>("releases", &AtomicBool::new(false), |_| {
            Ok(io::repeat(b' ').take(MAX_PAGE_BYTES + 1))
        });
        assert!(
            matches!(result, Err(UpdateError::Release(message)) if message.contains("oversized release listing"))
        );
    }

    #[test]
    fn cancellation_between_pages_stops_the_next_request() {
        let cancelled = AtomicBool::new(false);
        let full = serde_json::to_vec(&vec![0; PAGE_SIZE]).unwrap();
        let result = pages::<usize, _>("releases", &cancelled, |url| {
            assert!(url.ends_with("&page=1"));
            cancelled.store(true, Ordering::Relaxed);
            Ok(full.as_slice())
        });
        assert!(matches!(result, Err(UpdateError::Cancelled)));
    }
}
