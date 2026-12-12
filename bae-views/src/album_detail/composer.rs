//! Resolved composer/work types and their pure projections from DB aggregates.

use super::*;
use crate::{DbWorkReleaseSummary, DbWorkSummary};

/// One child of a work as a media browser lists it: its parts, then the
/// releases that perform it.
#[derive(Debug, Clone, PartialEq)]
pub enum WorkChild {
    /// A work that is part of it.
    Part(DbWorkSummary),
    /// A release that performs it.
    Release(WorkReleaseSummary),
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkReleaseSummary {
    pub release_id: String,
    pub album_id: String,
    pub album_title: String,
    pub name: ReleaseName,
    pub media: Vec<bae_types::pressing::MediaCount>,
    pub cover: Option<ImageRef>,
}

impl WorkReleaseSummary {
    pub(crate) fn from_raw(raw: DbWorkReleaseSummary) -> Self {
        let cover = cover_ref(&raw.release_id, raw.cover_version);
        let name =
            ReleaseName::of(raw.release_name.as_deref(), raw.year, &raw.media, raw.release_number);
        Self {
            release_id: raw.release_id,
            album_id: raw.album_id,
            album_title: raw.album_title,
            name,
            media: raw.media,
            cover,
        }
    }
}
