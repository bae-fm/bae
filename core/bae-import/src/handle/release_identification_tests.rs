use crate::handle::tests::*;

/// A library release's re-identify session keeps its choices in core: each
/// change is made to the ones before it, a run started afterwards reads them
/// without being handed them, and ending the session forgets them.
#[tokio::test(flavor = "multi_thread")]
async fn a_release_session_keeps_its_choices_in_core() {
    use bae_identify::LookupChoiceEdit;
    let (parts, _store, _temp_dir) = setup_test_import().await;
    let handle = parts.start().await.unwrap();
    let key = crate::CandidateKey::reidentify("release-1");
    let release = "release-1".to_string();

    handle
        .edit_release_lookup_choices(
            release.clone(),
            LookupChoiceEdit::SetDiscIdExcluded { excluded: true },
        )
        .await
        .unwrap();
    handle
        .edit_release_lookup_choices(
            release.clone(),
            LookupChoiceEdit::ChooseCatalog { number: "WPCR-80001".to_string() },
        )
        .await
        .unwrap();
    handle.identify_release(release.clone()).await.unwrap();

    let held = handle.release_lookup_choices().get(&key).cloned();
    let held = held.expect("the session's choices are held");
    assert!(held.disc_id_excluded);
    assert_eq!(held.chosen_catalogs, vec!["WPCR-80001".to_string()]);

    handle.end_release_identification(&release).await.unwrap();
    assert!(handle.release_lookup_choices().get(&key).is_none());
    shut_down(handle).await;
}

/// A stop of the import service ends a library release's re-identify run,
/// which no queue runs: its lookups are gone when the stop returns, and no
/// catalog's answer is waited for.
#[tokio::test(flavor = "multi_thread")]
async fn a_stop_ends_a_release_re_identify_run() {
    let fixture = crate::identification::tests::Fixture::new("re-identify-stop").await;
    fixture.set_identify_automatically(false).await;
    fixture.provider.hold("/release?");
    fixture
        .import
        .edit_release_lookup_choices(
            "release-1".to_string(),
            bae_identify::LookupChoiceEdit::ChooseCatalog { number: "WPCR-80001".to_string() },
        )
        .await
        .unwrap();
    fixture.provider.wait_for_request("/release?", 1).await;

    let stopping = fixture.import.clone();
    bae_util::test_spawn::on_blocking_pool(move || stopping.stop_and_join()).await;

    fixture.provider.wait_for_abandoned("/release?", 1).await;
}
