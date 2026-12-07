use super::*;

/// The settings that set S3 storage up on the manager's memory storage.
pub(super) fn memory_s3_config(manager: &TestManager) -> crate::sync::S3ConfigData {
    let coven::StorageConfig::S3 { bucket, region, endpoint, profile } = manager.storage.config()
    else {
        panic!("the memory provider uses S3 configuration");
    };
    crate::sync::S3ConfigData {
        bucket,
        region,
        endpoint: endpoint.map(|url| url.to_string()),
        profile,
        access_key: "test-key".into(),
        secret_key: "test-secret".into(),
    }
}

/// A setup call that fails returns why itself, and the setup it undid
/// stays listed for the status, which repeats that error until the person
/// dismisses it or a later setup call begins and supersedes it.
#[tokio::test]
async fn a_failed_setup_call_leaves_its_undone_row_until_the_next_call() {
    let (test, _temp) = setup_test_manager().await;
    let manager = test.library.manager();
    test.storage.set_online(false);

    manager
        .save_s3_config(memory_s3_config(&test), &|_| ())
        .await
        .expect_err("offline storage cannot be set up");
    assert!(matches!(
        manager.sync_status().await.unwrap().storage_setup,
        Some(bae_sync_status::StorageSetupState::Undone { .. })
    ));

    test.storage.set_online(true);
    manager.save_s3_config(memory_s3_config(&test), &|_| ()).await.expect("online storage sets up");
    assert_eq!(manager.sync_status().await.unwrap().storage_setup, None);
}

/// A setup call acknowledges the setups that ended before it first. When
/// that fails the setup is refused before it starts: nothing is set up, and
/// no step is reported.
#[tokio::test]
async fn a_failed_acknowledgement_refuses_the_setup_before_it_runs() {
    let (test, temp) = setup_test_manager().await;
    let manager = test.library.manager();
    bae_sync_status::test_fixtures::lose_operations_view_for_test(temp.path());
    let steps = std::sync::Mutex::new(0usize);

    manager
        .save_s3_config(memory_s3_config(&test), &|_| {
            *steps.lock().unwrap() += 1;
        })
        .await
        .expect_err("a setup whose earlier setups cannot be acknowledged is refused");

    assert_eq!(*steps.lock().unwrap(), 0, "the setup reported no step, so it never ran");
    assert!(!manager.is_sync_configured().await.unwrap());
}

/// Setting S3 up as the library's storage tells the caller the steps coven
/// reports as it runs them, in order, the last its creating the store.
#[tokio::test]
async fn setting_up_s3_storage_tells_each_step_coven_reports() {
    use coven::StorageSetupStep::*;
    let (test, _temp) = setup_test_manager().await;
    let manager = test.library.manager();
    let told = std::sync::Mutex::new(Vec::new());

    manager
        .save_s3_config(memory_s3_config(&test), &|progress| told.lock().unwrap().push(progress))
        .await
        .unwrap();

    let told = told.into_inner().unwrap();
    let order = [CheckingLocation, DetectingSettings, Connecting, CreatingStore];
    let positions: Vec<usize> = told
        .iter()
        .map(|progress| {
            order
                .iter()
                .position(|step| *step == progress.step)
                .unwrap_or_else(|| panic!("a step S3 setup doesn't run: {progress:?}"))
        })
        .collect();
    assert!(positions.windows(2).all(|pair| pair[0] <= pair[1]), "{told:?}");
    assert_eq!(
        told.last(),
        Some(&coven::Progress { step: CreatingStore, done: 1, total: 1 }),
        "{told:?}"
    );
}

/// The steps `storage_setup_finishing` names are past setup's point of no
/// return: a cancel there answers `Finishing` and the setup lands, so the
/// screen that hides Cancel at them hides it where it could no longer undo.
/// Every step before is not finishing. coven hands the caller its steps
/// from a watch as the setup runs, so the caller can hear the last step
/// after the setup has ended, when a cancel answers `NoSetup`.
#[tokio::test]
async fn a_finishing_step_is_past_the_point_of_no_return() {
    let (test, _temp) = setup_test_manager().await;
    let manager = test.library.manager();
    let told = std::sync::Mutex::new(Vec::new());

    manager
        .save_s3_config(memory_s3_config(&test), &|progress| {
            let finishing = crate::storage_setup_finishing(&progress.step);
            let answer = finishing.then(|| manager.store.cancel_storage_setup());
            told.lock().unwrap().push((progress.step, answer));
        })
        .await
        .expect("a setup cancelled past its point of no return finishes");

    let told = told.into_inner().unwrap();
    let first_finishing =
        told.iter().position(|(_, answer)| answer.is_some()).expect("setup reached creating");
    let (before, finishing) = told.split_at(first_finishing);
    assert!(before.iter().all(|(_, answer)| answer.is_none()), "{told:?}");
    assert!(
        finishing.iter().all(|(step, answer)| *step == coven::StorageSetupStep::CreatingStore
            && matches!(
                answer,
                Some(coven::SetupCancellation::Finishing | coven::SetupCancellation::NoSetup)
            )),
        "{told:?}"
    );
    assert!(manager.is_sync_configured().await.unwrap());
}

/// Leaving a setup's screen drops its call, which cancels the setup: coven
/// alone would run it to its end with nobody waiting. The cancelled setup
/// shows nothing, and the library stays unconfigured.
#[tokio::test]
async fn a_dropped_setup_call_cancels_its_setup() {
    let (test, _temp) = setup_test_manager().await;
    let manager = test.library.manager();
    // Every write to storage waits, so setup can't pass its point of no
    // return while the call runs.
    let writes = Arc::new(tokio::sync::Semaphore::new(0));
    test.storage.gate_creations(writes.clone()).await;
    let mut setup = Box::pin(manager.save_s3_config(memory_s3_config(&test), &|_| ()));
    let running = |status: &bae_sync_status::SyncStatusSnapshot| {
        status.storage_setup == Some(bae_sync_status::StorageSetupState::Running)
    };
    tokio::select! {
        returned = setup.as_mut() => panic!("a setup whose writes wait returned: {returned:?}"),
        _ = status_until(&test, running) => {}
    }

    drop(setup);
    writes.add_permits(usize::MAX >> 4);
    status_until(&test, |status| status.storage_setup.is_none()).await;
    let outcomes: Vec<_> = manager
        .store
        .read_rows(crate::manager::sync::StorageSetupOutcomesParams {})
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.outcome)
        .collect();
    assert_eq!(outcomes, vec![Some(coven::StorageSetupOutcome::Cancelled)]);
    assert!(!manager.is_sync_configured().await.unwrap());
}

/// A storage setup's loading step fills its bar to the share of its units
/// done. Every other step is one unit, so its bar has no share and moves
/// without a count.
#[test]
fn only_a_loading_step_of_storage_setup_has_a_share() {
    let progress = |step, done, total| coven::Progress { step, done, total };
    assert_eq!(
        crate::storage_setup_share(&progress(
            coven::StorageSetupStep::Loading(coven::LoadStep::Reading),
            2,
            4
        )),
        Some(0.5)
    );
    assert_eq!(
        crate::storage_setup_share(&progress(coven::StorageSetupStep::Connecting, 0, 1)),
        None
    );
}
