use super::*;

#[test]
fn raw_release_edit_round_trips() {
    let core = bae_import::RawReleaseEdit {
        album_title: "Album Title".to_string(),
        album_person_assignments: bae_import::Credited::plain_list([
            bae_import::PersonAssignment::named("Artist Name"),
            bae_import::PersonAssignment::named("Artist Beta"),
        ]),
        album_year: "1987".to_string(),
        pressing: bae_import::RawPressingEdit {
            year: "1990".to_string(),
            labels: vec![
                bae_import::RawLabelEdit {
                    name: "Label A".to_string(),
                    catalog_number: "AB 100".to_string(),
                    ..Default::default()
                },
                bae_import::RawLabelEdit::default(),
            ],
            barcodes: vec!["012345678905".to_string(), String::new()],
            facts: every_kind_of_fact(),
        },
        tracks: vec![bae_import::RawTrackEdit {
            id: "row-1".to_string(),
            title: "Track Title".to_string(),
            person_assignments: bae_import::TrackPersonAssignments::Explicit(vec![
                bae_import::Credited::plain(bae_import::PersonAssignment::named("Track Artist")),
            ]),
            // Not a form field, so the round trip must keep it or a
            // corrected file pairing is lost before the commit.
            file: Some(bae_import::AudioFile::Standalone { file_id: "01.flac".to_string() }),
        }],
    };
    assert_eq!(core, BridgeRawReleaseEdit::from_core(core.clone()).into_core());
}

#[test]
fn a_draft_album_and_a_track_table_cross_with_what_they_hold() {
    let edit = bae_import::RawReleaseEdit {
        album_title: "Album Title".to_string(),
        album_person_assignments: bae_import::Credited::plain_list([
            bae_import::PersonAssignment::named("Artist Name"),
        ]),
        album_year: String::new(),
        pressing: bae_import::RawPressingEdit {
            year: String::new(),
            labels: Vec::new(),
            barcodes: Vec::new(),
            facts: bae_types::pressing::PressingFacts::default(),
        },
        tracks: vec![bae_import::RawTrackEdit {
            id: "track-id".to_string(),
            title: "Track Title".to_string(),
            person_assignments: bae_import::TrackPersonAssignments::AlbumPeople,
            file: None,
        }],
    };

    {
        let sides = Some(vec![bae_import::TrackTableSide {
            side: bae_types::mediums::TrackSide::Disc { disc: 2 },
            runs: vec![bae_import::TrackTableRun::Track(bae_import::TrackTableRow {
                track: edit.tracks[0].clone(),
                source: bae_import::TrackSource::File { name: "source.flac".to_string() },
                audition: bae_import::TrackAudition::LibraryTrack,
                position: "3".to_string(),
                length_ms: 123_000,
                listed_length_ms: Some(130_000),
                artist: bae_import::TrackArtistDisplay::Empty,
            })],
        }]);
        let album = bae_import::DraftAlbum::Named {
            album_id: "album-id".to_string(),
            line: bae_import::AlbumLine::TitleAndPeople {
                title: "Album Title".to_string(),
                artist_line: bae_types::credits::CreditLine::of_name("Album Artist"),
            },
        };
        assert_eq!(
            BridgeDraftAlbum::from_core(album),
            BridgeDraftAlbum::Named {
                album_id: "album-id".to_string(),
                line: BridgeAlbumLine::TitleAndPeople {
                    title: "Album Title".to_string(),
                    artist_line: bae_types::credits::CreditLine::of_name("Album Artist"),
                },
            }
        );
        let bridge_sides: Vec<_> =
            sides.into_iter().flatten().map(BridgeTrackTableSide::from_core).collect();
        let side = &bridge_sides[0];
        assert_eq!(side.side, BridgeTrackSide::Disc { disc: 2 });
        let BridgeTrackTableRun::Track { row } = &side.runs[0] else {
            panic!("the side's one run is its track");
        };
        assert_eq!(row.track.title, "Track Title");
        assert_eq!(row.track.id, "track-id");
        assert!(matches!(row.artist, BridgeTrackArtistDisplay::Empty));
        assert!(matches!(row.audition, BridgeTrackAudition::LibraryTrack));
        assert_eq!(row.source, BridgeTrackSource::File { name: "source.flac".to_string() });
        let clock = row.length;
        assert_eq!((clock.minutes, clock.seconds), (2, 3));
        let listed = row.listed_length.expect("the track keeps its listed length");
        assert_eq!((listed.minutes, listed.seconds), (2, 10));
    }
}

/// Facts stating one of every kind: a region, two media, a status, a
/// packaging and details of both wordings.
fn every_kind_of_fact() -> bae_types::pressing::PressingFacts {
    use bae_types::pressing::*;
    PressingFacts {
        area: Some(ReleaseArea::Region(Region::UkAndEurope)),
        media: vec![
            MediaCount { medium: Medium::Cd, count: 2 },
            MediaCount { medium: Medium::Dvd, count: 1 },
        ],
        status: Some(ReleaseStatus::Promotion),
        packaging: Some(Packaging::Digipak),
        discogs_details: vec![DiscogsDetail::Reissue, DiscogsDetail::Size12In],
    }
}
