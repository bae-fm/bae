use super::*;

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
                artist_editable: true,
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

#[test]
fn a_track_that_credits_no_artist_crosses_with_no_artist_line() {
    let display = BridgeTrackDisplay::from_core(bae_playback::TrackDisplay {
        title: "Track Title".to_string(),
        artist_line: bae_types::credits::CreditLine { names: Vec::new() },
        album_id: "album-id".to_string(),
        release_id: "release-id".to_string(),
        album_title: "Album Title".to_string(),
        cover_image: None,
    });

    assert_eq!(display.artist_line, None);
}
