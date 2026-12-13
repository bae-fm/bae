use super::*;

#[tokio::test]
async fn a_save_refuses_a_track_carved_by_a_sheet_of_another_release() {
    use crate::test_fixtures::{ALBUM_A, RELEASE_A, RELEASE_B, TEST_SCHEMA, TRACK_A};
    let (db, folder, heard) = bae_store::test_fixtures::temp_db_hearing_bugs(TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    crate::test_fixtures::album_with_tracks(
        &records,
        (ALBUM_A, "Album"),
        RELEASE_A,
        &[(TRACK_A, "Track")],
    )
    .await;
    records.insert_release(&crate::DbRelease::new_test(ALBUM_A, RELEASE_B)).await.unwrap();
    let sheet = bae_util::test_ids::test_uuid("other-sheet");
    crate::test_fixtures::aggregate_ordering::insert_file(
        &db,
        &folder,
        crate::NewReleaseFile::new(
            RELEASE_B,
            "sheet.cue",
            bae_util::content_type::ContentType::from_mime("application/x-cue"),
            crate::ReleaseFileRole::TrackSheet,
            sheet.clone(),
            db.now_utc(),
        ),
        1,
    )
    .await;
    let misplaced = sheet.clone();
    db.call(move |sql| {
        super::super::file_writes::insert_carved_track_row(sql, TRACK_A, &misplaced, "image.flac")
    })
    .await
    .unwrap();

    let statement = SaveInputsForTestParams {
        release: RELEASE_A.to_string(),
        relinked: false,
        records: "[]".to_string(),
        edits: UNEDITED.to_string(),
    };
    let error = db
        .read(move |sql| Ok(bae_store::statement_row(&sql, &statement)?.saved))
        .process_db_result(ReleaseSaveRows::decoded)
        .await
        .unwrap_err();

    assert!(error.to_string().contains(&sheet), "{error}");
    assert_eq!(heard.take().len(), 1);
}

/// A stored value playback can't use is an error naming the track, never a
/// number wrapped into a different one.
#[test]
fn an_unusable_audio_format_value_is_an_error_naming_the_track() {
    for (column, value) in [
        ("sample_rate", 4_294_967_296_i64),
        ("sample_rate", -1),
        ("channels", 0),
        ("bits_per_sample", 33),
    ] {
        let mut stored = serde_json::json!({
            "id": "format-1", "track_id": "track-1", "content_type": "audio/flac",
            "pregap_samples": null, "generated_pregap_samples": null,
            "sample_rate": 44100, "bits_per_sample": 16, "channels": 2,
            "track_loudness_lufs": null, "track_peak_linear": null,
            "created_at": "2026-01-01T00:00:00Z"
        });
        stored[column] = value.into();
        let format: FormatJson = serde_json::from_value(stored).expect("a format's object");

        let message = format.decoded().expect_err(column).to_string();

        assert!(
            message.contains("track-1") && message.contains(column),
            "{column} = {value}: {message}"
        );
    }
}
