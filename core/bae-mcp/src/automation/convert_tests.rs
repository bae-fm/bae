use super::*;

#[test]
fn album_identity_is_exposed_without_a_pressing_or_draft_claim() {
    let record = bae_catalogs::records::ReleaseRecord::album(
        &MetadataRef::new(Catalog::MusicBrainz, "group-1").unwrap(),
    );
    let value = serde_json::to_value(AutomationReleaseRecord::from_core(record)).unwrap();
    assert_eq!(
        value,
        serde_json::json!({
            "kind": "album",
            "album": { "catalog": "music_brainz", "key": "group-1" },
            "url": "https://musicbrainz.org/release-group/group-1"
        })
    );
}

#[test]
fn pressing_identity_keeps_its_known_parent() {
    let record = bae_catalogs::records::ReleaseRecord::stored(
        &MetadataRef::new(Catalog::Discogs, "42").unwrap(),
        Some("73".into()),
    );
    let value = serde_json::to_value(AutomationReleaseRecord::from_core(record)).unwrap();
    assert_eq!(
        value,
        serde_json::json!({
            "kind": "pressing",
            "release": { "catalog": "discogs", "key": "42" },
            "album_key": "73",
            "url": "https://www.discogs.com/release/42"
        })
    );
}

#[test]
fn a_form_an_import_takes_reads_with_no_error() {
    let form = bae_import::RawReleaseEdit::from_user_edit(
        bae_import::ReleaseUserEdit {
            metadata: bae_import::ReleaseMetadataEdit {
                album_title: "Album Alpha".to_string(),
                album_person_assignments: bae_import::Credited::plain_list([
                    bae_import::PersonAssignment::named("Artist Alpha"),
                ]),
                album_year: Some(1987),
                pressing: Default::default(),
                tracks: Vec::new(),
            },
            facts: Default::default(),
        },
        "track",
    );

    let value = serde_json::to_value(AutomationCandidateEdit::from_core(form)).unwrap();

    assert_eq!(value["error"], serde_json::Value::Null);
    assert_eq!(value["album_year"], "1987");
}

/// `release_metadata_update` enforces the same rule as the desktop editor's
/// Save, so it can't write what the editor would refuse.
mod release_metadata_update_input {
    use super::*;

    fn edit(
        album_title: &str,
        album_person_credit_names: &[&str],
    ) -> AutomationReleaseMetadataEdit {
        AutomationReleaseMetadataEdit {
            album_title: album_title.to_string(),
            album_person_assignments: album_person_credit_names
                .iter()
                .map(|name| AutomationCredited {
                    artist: AutomationPersonAssignment::Credit {
                        credit: AutomationArtistCredit {
                            name: (*name).to_string(),
                            sort_name: None,
                            musicbrainz_artist_id: None,
                            discogs_artist_id: None,
                            credited_as: None,
                        },
                    },
                    join: None,
                })
                .collect(),
            album_year: None,
            pressing: AutomationTypedPressing {
                year: None,
                labels: Vec::new(),
                barcodes: Vec::new(),
            },
            tracks: Vec::new(),
        }
    }

    /// No metadata edit replaces what the pressing is.
    #[test]
    fn an_edit_naming_the_pressing_facts_is_refused() {
        let mut request = serde_json::to_value(edit("Album Alpha", &["Artist Alpha"])).unwrap();
        request["pressing"]["facts"] = serde_json::json!({ "media": [] });

        assert!(serde_json::from_value::<AutomationReleaseMetadataEdit>(request).is_err());
    }

    #[test]
    fn an_empty_album_title_fails_the_edit_rule() {
        let wire = edit("", &["Artist Alpha"]).into_core();
        assert_eq!(wire.validate(), Err(bae_import::EditValidationError::EmptyAlbumTitle),);
    }

    #[test]
    fn an_artist_less_edit_fails_the_edit_rule() {
        let wire = edit("Album Alpha", &[]).into_core();
        assert_eq!(wire.validate(), Err(bae_import::EditValidationError::NoAlbumPerson),);
    }

    /// An untrimmed title is trimmed, as the desktop editor does, not refused.
    #[test]
    fn an_untrimmed_album_title_normalizes() {
        let wire = edit("  Album Alpha  ", &["  Artist Alpha  "]).into_core().normalized();
        assert_eq!(wire.validate(), Ok(()));
        assert_eq!(wire.album_title, "Album Alpha");
        assert_eq!(
            wire.album_person_assignments,
            bae_import::Credited::plain_list([bae_import::PersonAssignment::named("Artist Alpha")])
        );
    }

    #[test]
    fn an_existing_artist_keeps_its_library_identity() {
        let artist = AutomationExistingPerson {
            person_id: "00000000-0000-0000-0000-000000000001".to_string(),
            name: "Artist Alpha".to_string(),
            sort_name: Some("Alpha, Artist".to_string()),
            musicbrainz_artist_id: Some("musicbrainz-artist".to_string()),
            discogs_artist_id: Some("discogs-artist".to_string()),
        };
        let mut edit = edit("Album Alpha", &[]);
        edit.album_person_assignments = vec![AutomationCredited {
            artist: AutomationPersonAssignment::Picked {
                credit_name: None,
                artist: artist.clone(),
            },
            join: None,
        }];

        let round_trip =
            AutomationCredited::from_core(edit.into_core().album_person_assignments.remove(0));
        let AutomationPersonAssignment::Picked { credit_name: None, artist: round_trip_person } =
            &round_trip.artist
        else {
            panic!("the existing artist remains an existing artist");
        };
        assert_eq!(round_trip_person.person_id, artist.person_id);
        assert_eq!(round_trip_person.name, artist.name);
        assert_eq!(round_trip_person.sort_name, artist.sort_name);
        assert_eq!(round_trip_person.musicbrainz_artist_id, artist.musicbrainz_artist_id);
        assert_eq!(round_trip_person.discogs_artist_id, artist.discogs_artist_id);
    }

    /// A refused edit reaches the client as `validation`, not `import`.
    #[test]
    fn a_refused_edit_crosses_as_a_validation_error() {
        let error = AutomationError::from(bae_import::ReleaseEditError::Edit(
            bae_import::EditValidationError::EmptyAlbumTitle,
        ));
        assert_eq!(error.kind(), "validation");
        assert_eq!(error.message(), "Album title is required");
    }
}

/// The storage state and actions serialize as snake_case strings.
#[test]
fn release_storage_state_and_actions_serialize_snake_case() {
    let summary = AutomationReleaseSummary {
        id: "rel-1".to_string(),
        album_id: "alb-1".to_string(),
        media: vec![bae_types::pressing::MediaCount {
            medium: bae_types::pressing::Medium::Digital,
            count: 1,
        }],
        storage_state: AutomationReleaseStorageState::InStorage { pinned: true },
        storage_actions: vec![
            AutomationReleaseStorageAction::Unpin,
            AutomationReleaseStorageAction::MoveToThisDevice,
            AutomationReleaseStorageAction::Upload,
            AutomationReleaseStorageAction::Pin,
        ],
        upload: None,
        transitioning: true,
        move_failure: None,
        file_count: 2,
        total_size: 100,
        cover: None,
    };
    let json = serde_json::to_value(summary).unwrap();

    assert_eq!(json["storage_state"], serde_json::json!({"place": "in_storage", "pinned": true}));
    assert_eq!(
        json["storage_actions"],
        serde_json::json!(["unpin", "move_to_this_device", "upload", "pin"]),
    );
}

#[test]
fn a_local_release_serializes_its_state_and_absent_transfer() {
    let summary = AutomationReleaseSummary {
        id: "rel-2".to_string(),
        album_id: "alb-1".to_string(),
        media: Vec::new(),
        storage_state: AutomationReleaseStorageState::OnOneDevice,
        storage_actions: Vec::new(),
        upload: None,
        transitioning: false,
        move_failure: None,
        file_count: 0,
        total_size: 0,
        cover: None,
    };
    let json = serde_json::to_value(summary).unwrap();

    assert_eq!(json["storage_state"], serde_json::json!({"place": "on_one_device"}));
}

/// `import_candidate_pressing_fact_set` as an MCP client sends it.
mod pressing_fact_input {
    use super::*;
    use bae_types::pressing::{MediaCount, Medium, PressingFacts};

    fn request(fact: serde_json::Value) -> Result<CandidatePressingFactInput, serde_json::Error> {
        serde_json::from_value(serde_json::json!({ "candidate_key": "key", "fact": fact }))
    }

    fn facts(media: &[(Medium, u32)]) -> PressingFacts {
        PressingFacts {
            media: media.iter().map(|&(medium, count)| MediaCount { medium, count }).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn a_medium_count_request_changes_only_that_medium() {
        let mut held = facts(&[(Medium::Cd, 1), (Medium::Dvd, 1)]);
        request(serde_json::json!({ "kind": "medium_count", "medium": "dvd", "count": 3 }))
            .unwrap()
            .fact
            .into_core()
            .apply(&mut held);
        assert_eq!(held, facts(&[(Medium::Cd, 1), (Medium::Dvd, 3)]));
    }

    #[test]
    fn detail_requests_add_and_remove_one_detail() {
        use bae_types::pressing::DiscogsDetail;
        let mut held =
            PressingFacts { discogs_details: vec![DiscogsDetail::Reissue], ..Default::default() };
        for (kind, detail) in [
            ("add_discogs_detail", DiscogsDetail::Stereo),
            ("remove_discogs_detail", DiscogsDetail::Reissue),
        ] {
            let detail = serde_json::to_value(detail).unwrap();
            request(serde_json::json!({ "kind": kind, "detail": detail }))
                .unwrap()
                .fact
                .into_core()
                .apply(&mut held);
        }
        assert_eq!(held.discogs_details, vec![DiscogsDetail::Stereo]);
    }

    /// No request replaces the whole detail list.
    #[test]
    fn a_whole_detail_list_is_refused() {
        let refused = request(serde_json::json!({
            "kind": "discogs_details",
            "discogs_details": [],
        }));
        assert!(refused.is_err());
    }

    /// No request replaces the whole media list.
    #[test]
    fn a_whole_media_list_is_refused() {
        let refused = request(serde_json::json!({
            "kind": "media",
            "media": [{ "medium": "cd", "count": 1 }],
        }));
        assert!(refused.is_err());
    }
}

mod pressing_row_change_input {
    use super::*;

    #[test]
    fn a_label_change_request_is_cores_change() {
        let input: CandidateLabelChangeInput = serde_json::from_value(serde_json::json!({
            "candidate_key": "key",
            "change": { "kind": "catalog_number", "id": "row", "catalog_number": "CAT-1" },
        }))
        .unwrap();
        assert_eq!(
            input.change.into_core(),
            bae_import::LabelChange::CatalogNumber {
                id: "row".to_string(),
                catalog_number: "CAT-1".to_string(),
            }
        );
    }

    #[test]
    fn a_barcode_change_request_is_cores_change() {
        let input: CandidateBarcodeChangeInput = serde_json::from_value(serde_json::json!({
            "candidate_key": "key",
            "change": { "kind": "code", "id": "row", "code": "0123456789012" },
        }))
        .unwrap();
        assert_eq!(
            input.change.into_core(),
            bae_import::BarcodeChange::Code {
                id: "row".to_string(),
                code: "0123456789012".to_string(),
            }
        );
    }
}
