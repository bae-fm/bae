//! MusicBrainz release → stored tracklist, and stored tracklist → the values
//! a draft holds and picker rows. The records a pick commits are extracted with the release
//! by `ReleasePayloads::extract`, not built here.
//!
//! MB → Discogs cross-link: MB releases carry url-rels that routinely include a
//! Discogs release URL, which is what the Discogs document alongside an MB one
//! was fetched from. The reverse (Discogs → MB) is less reliable — the Discogs
//! API exposes no MBID field — so it is resolved through MB's URL endpoint
//! instead.

use crate::catalog::Catalog;
use crate::credits::{ArtistCredit, CreditedRole, SourceCredit};
use crate::medium_coverage::MediumCoverage;
use crate::musicbrainz::{
    release_labels, MbArtistRef, MbRelation, MbReleaseResponse, MbTrack, MbWork,
};
use crate::release_values::{
    position_number, ReleaseValues, TrackCredits, TrackValues, WorkGraphBuilder,
};
use crate::source_release::{
    DisplayCredit, EntryKind, PartDirection, PerformedWork, RoleCredit, SourceMedium,
    SourceRelease, SourceWork, SourceWorkEvent, TracklistEntry,
};
use crate::CatalogError;
use bae_types::pressing::{Pressing, StatedMedia};
use std::collections::HashSet;
use tracing::{debug, warn};

mod credits;
use bae_types::credit_role::musicbrainz::Subject;
pub(crate) use credits::artist_credits;
use credits::*;

/// A work as MusicBrainz states it on its own, as a lacked work's page reads it.
pub(crate) fn source_work_alone(work: &MbWork) -> SourceWork {
    source_work(work, &mut HashSet::new())
}

/// The pressing a MusicBrainz release describes — its own release date's
/// year, every label's name and catalog number, its barcode, and what it
/// is: its country, every medium, its status and packaging — and its media
/// in the document's own shape.
///
/// The one MB → pressing projection. The committed release, the picker's detail,
/// and a search result all read it, so a pressing shown is the pressing stored.
pub(crate) fn pressing(response: &MbReleaseResponse) -> (Pressing, StatedMedia) {
    let (facts, media) = crate::musicbrainz::pressing::read(crate::musicbrainz::pressing::Stated {
        release_id: &response.id,
        country: response.country.as_deref(),
        status: response.status.as_deref(),
        packaging: response.packaging.as_deref(),
        media: response.media.iter().map(|medium| medium.format.as_deref()),
    });
    let pressing = Pressing {
        typed: bae_types::pressing::TypedPressing {
            year: super::parse_year(response.date.as_deref()),
            labels: release_labels(&response.label_info),
            // MusicBrainz writes an empty barcode for a release it knows has none.
            barcodes: response
                .barcode
                .iter()
                .filter(|barcode| !barcode.trim().is_empty())
                .cloned()
                .collect(),
        },
        facts,
    };
    (pressing, media)
}

/// A track's title: the one the release gives the track, else its recording's.
/// A blank title counts as none. What a stored tracklist keeps for the row.
fn stated_title(track: &MbTrack) -> Option<String> {
    let recording = track.recording.as_ref().and_then(|r| r.title.as_deref());
    [track.title.as_deref(), recording]
        .into_iter()
        .flatten()
        .find(|title| !title.trim().is_empty())
        .map(str::to_string)
}

/// A stored track's title.
///
/// Errors when the track carries no non-blank title: there is no title to
/// show, and an empty string in its place is a lie the user can't see
/// through.
fn track_title(release_id: &str, track: &TracklistEntry) -> Result<String, CatalogError> {
    track.title.clone().ok_or_else(|| CatalogError::SourceData {
        catalog: Catalog::MusicBrainz,
        detail: format!(
            "MusicBrainz release {} track {:?} has no track title",
            release_id, track.position
        ),
    })
}

/// The sides of one medium's tracks, as
/// [`crate::release_values::medium_sides`] counts them from its carrier and
/// its positions' letters.
///
/// An empty medium has no playable tracks and is rejected.
pub(crate) fn medium_sides(
    release_id: &str,
    medium: &SourceMedium,
) -> Result<crate::release_values::MediumSides, CatalogError> {
    if medium.entries.is_empty() {
        return Err(CatalogError::SourceData {
            catalog: Catalog::MusicBrainz,
            detail: format!("MusicBrainz release {} has a medium with no tracks", release_id),
        });
    }
    Ok(crate::release_values::medium_sides(medium.medium, &medium.side_letters()))
}

pub(crate) fn metadata(
    response: &MbReleaseResponse,
) -> Result<super::release_metadata::ReleaseMetadata, CatalogError> {
    let release_refs = artist_credits(&response.artist_credit, &response.id)?;
    let album_year = super::parse_year(
        response.release_group.as_ref().and_then(|group| group.first_release_date.as_deref()),
    );
    Ok(super::release_metadata::ReleaseMetadata {
        album: super::release_metadata::AlbumMetadata {
            title: response.title.clone(),
            artists: release_refs,
            year: album_year,
            first_year: album_year,
        },
        pressing: pressing(response).0,
    })
}

/// A MusicBrainz release's mediums as bae keeps them: every medium with the
/// carrier its format names and every track with its position, title, length, display credits,
/// composer credits and performed works.
pub(crate) fn mediums(response: &MbReleaseResponse) -> Vec<SourceMedium> {
    let mut reported = HashSet::new();
    response
        .media
        .iter()
        .map(|medium| SourceMedium {
            medium: crate::musicbrainz::pressing::medium(&response.id, medium.format.as_deref()),
            disc_ids: medium.discs.iter().fold(Vec::new(), |mut held, disc| {
                if !held.contains(&disc.id) {
                    held.push(disc.id.clone());
                }
                held
            }),
            entries: medium
                .tracks
                .iter()
                .map(|track| tracklist_entry(track, &mut reported))
                .collect(),
        })
        .collect()
}

fn tracklist_entry(track: &MbTrack, reported: &mut HashSet<String>) -> TracklistEntry {
    let title = stated_title(track);
    let credits = track
        .artist_credit
        .iter()
        .enumerate()
        .map(|(position, credit)| DisplayCredit {
            position: position as i32,
            credited_name: credit.name.clone(),
            artist: credit.artist.as_ref().and_then(|artist| {
                // A credit with no resolvable name (empty credit, no artist
                // payload name) is malformed sub-data: its artist is dropped
                // and the track kept rather than the whole release refused.
                let credited = mb_credited_artist(artist, &credit.name);
                if credited.is_none() {
                    warn!(
                        musicbrainz_artist_id = ?artist.id,
                        track_number = ?track.number,
                        track_title = ?title,
                        "Skipping MusicBrainz track artist credit with unresolvable artist name"
                    );
                }
                credited
            }),
            join: bae_types::credits::stated_join(credit.joinphrase.as_deref()),
        })
        .collect();
    let mut roles = Vec::new();
    let mut works = Vec::new();
    if let Some(recording) = track.recording.as_ref() {
        for (relation_pos, relation) in recording.relations.iter().enumerate() {
            if mb_relation_is(relation, "work", "performance") {
                let Some(work) = relation.work.as_ref() else {
                    warn!(
                        track_title = ?title,
                        relation_type = ?relation.relation_type,
                        "Skipping MusicBrainz recording work relation without work payload"
                    );
                    continue;
                };
                works.push(PerformedWork {
                    position: relation_pos as i32,
                    work: source_work(work, reported),
                });
            } else if relation.target_type.as_deref() == Some("artist") {
                for (artist, role) in artist_relation_credits(
                    Subject::Recording,
                    title.as_deref().unwrap_or_default(),
                    relation,
                    true,
                ) {
                    push_role(&mut roles, artist, role);
                }
            }
        }
    }
    TracklistEntry {
        kind: EntryKind::Track,
        position: track.number.clone(),
        title,
        duration_ms: track.length,
        credits,
        roles,
        works,
        children: Vec::new(),
    }
}

/// The credits a MusicBrainz release states for itself rather than for one
/// track: its artist relations, in relation order.
pub(crate) fn release_roles(response: &MbReleaseResponse) -> Vec<RoleCredit> {
    let mut roles = Vec::new();
    for relation in &response.relations {
        if relation.target_type.as_deref() == Some("artist") {
            for (artist, role) in
                artist_relation_credits(Subject::Release, &response.id, relation, true)
            {
                push_role(&mut roles, artist, role);
            }
        }
    }
    roles
}

/// What the covered mediums of a release say the audio's tracks are: their
/// tracks in release order, sides numbered from the first covered medium,
/// each with its own credits, composers and works.
pub(crate) fn values(
    release: &SourceRelease,
    coverage: &MediumCoverage,
) -> Result<ReleaseValues, CatalogError> {
    let release_id = release.release.key();
    let metadata = release.metadata.clone();
    metadata.album.require_artists(Catalog::MusicBrainz, release_id)?;

    let mut tracks: Vec<TrackValues> = Vec::new();
    let mut mediums = Vec::new();
    let mut placer = bae_types::mediums::Placer::default();
    let mut works = WorkGraphBuilder::default();
    for (index, medium) in release.covered_mediums(coverage).enumerate() {
        let sides = medium_sides(release_id, medium)?;
        mediums
            .push(bae_types::mediums::ReleaseMedium { carrier: medium.medium, sides: sides.count });
        let position = bae_types::mediums::medium_position(index);

        for (track, &side) in medium.entries.iter().zip(&sides.sides) {
            let credits = crate::source_release::stated_credits(&track.credits);
            tracks.push(TrackValues {
                title: track_title(release_id, track)?,
                place: placer.place(
                    position,
                    side,
                    track.position.as_deref().and_then(position_number),
                ),
                stated_length_ms: track.duration_ms,
                credits: if credits.is_empty() {
                    TrackCredits::AlbumArtists
                } else {
                    TrackCredits::Own(credits)
                },
                roles: track
                    .roles
                    .iter()
                    .map(|role| CreditedRole {
                        artist: role.artist.clone(),
                        source: Catalog::MusicBrainz,
                        role: role.role.clone(),
                    })
                    .collect(),
                works: track.works.iter().map(|performed| works.performed(&performed.work)).fold(
                    Vec::new(),
                    |mut performed, work| {
                        // A recording can relate to one work more than once.
                        if !performed.contains(&work) {
                            performed.push(work);
                        }
                        performed
                    },
                ),
            });
        }
    }

    Ok(ReleaseValues {
        album_title: metadata.album.title,
        album_credits: metadata.album.artists,
        album_year: metadata.album.year,
        pressing: metadata.pressing,
        mediums,
        release_roles: release
            .release_roles
            .iter()
            .map(|role| CreditedRole {
                artist: role.artist.clone(),
                source: Catalog::MusicBrainz,
                role: role.role.clone(),
            })
            .collect(),
        works: works.finish(),
        tracks,
    })
}

#[cfg(test)]
#[path = "musicbrainz_mapper_tests.rs"]
mod tests;
