use super::*;

/// Storage refusing the key, as a key it doesn't know or one that can't
/// write, is a refused key wherever in the check storage refused it; any
/// other failure of the check is a failure in its own line.
#[test]
fn storage_refusing_the_key_is_a_refused_key() {
    use coven::{StorageCheckError as Check, StorageFailure as F, UseAccessKeyError as E};
    let storage = |failure| E::Check(Check::Storage(coven::StorageError::from(failure)));
    let check = |failure| {
        E::Check(Check::ProviderCheck {
            check: coven::StorageCheck::Create,
            source: coven::StorageError::from(failure),
        })
    };
    for refused in [
        storage(F::Authentication),
        storage(F::PermissionDenied),
        check(F::Authentication),
        check(F::PermissionDenied),
    ] {
        assert_eq!(AccessKeyOutcome::of(Err(refused)), AccessKeyOutcome::Refused);
    }
    for failed in [storage(F::Network), check(F::ClockSkew)] {
        assert!(matches!(AccessKeyOutcome::of(Err(failed)), AccessKeyOutcome::Failed(_)));
    }
    assert_eq!(AccessKeyOutcome::of(Err(E::Cancelled)), AccessKeyOutcome::Cancelled);
}

/// A storage setup's loading step fills its bar to the share of its units
/// done. Every other step is one unit, so its bar has no share and moves
/// without a count.
#[test]
fn only_a_loading_step_of_storage_setup_has_a_share() {
    let progress = |step, done, total| coven::Progress { step, done, total };
    assert_eq!(
        storage_setup_share(&progress(
            coven::StorageSetupStep::Loading(coven::LoadStep::Reading),
            2,
            4
        )),
        Some(0.5)
    );
    assert_eq!(storage_setup_share(&progress(coven::StorageSetupStep::Connecting, 0, 1)), None);
}

#[cfg(feature = "oauth-providers")]
mod sign_in {
    use bae_store::Store;
    use bae_util::test_files::TestFolder;
    use coven::{MemoryStorage, Storage as _};
    use std::sync::Arc;

    /// Records each authorization URL coven presents, then cancels the sign-in.
    #[derive(Default)]
    struct RecordingPresenter {
        presented: std::sync::Mutex<Vec<String>>,
    }

    #[async_trait::async_trait]
    impl coven::OAuthPresenter for RecordingPresenter {
        fn redirect_uri(&self, _: coven::CloudProvider) -> &str {
            "bae-test:/oauth"
        }

        async fn present(
            &self,
            authorization_url: &str,
        ) -> Result<coven::SecretText, coven::OAuthError> {
            self.presented.lock().unwrap().push(authorization_url.to_owned());
            Err(coven::OAuthError::Cancelled)
        }
    }

    /// A store on `storage` whose sign-in goes through `presenter`, with Full
    /// Dropbox and OneDrive applications registered as the apps register them.
    async fn store_signing_in_with(
        presenter: Arc<RecordingPresenter>,
        storage: coven::MemoryStorageBuilder,
    ) -> (Store, Arc<MemoryStorage>, TestFolder) {
        let temp_dir = TestFolder::new();
        let clock: coven::ClockRef = Arc::new(coven::SystemClock);
        let storage = Arc::new(storage.clock(clock.clone()).build().unwrap());
        let sources = bae_store::TestSources::on(&clock);
        let (_installation, handle) = bae_store::test_fixtures::kept_store::blank_store_in(
            crate::test_fixtures::TEST_SCHEMA,
            temp_dir.path(),
            &sources,
            |builder| {
                builder
                    .oauth_clients(coven::OAuthClients::new(
                        Some(coven::DropboxClients::FullDropbox { app_key: "dropbox-key".into() }),
                        Some("onedrive-id".into()),
                    ))
                    .oauth_presenter(presenter)
                    .storage_connector(storage.clone())
            },
        )
        .await;
        (sources.store(handle), storage, temp_dir)
    }

    #[tokio::test]
    async fn signing_in_to_dropbox_asks_for_the_shared_folder_access_households_need() {
        let presenter = Arc::new(RecordingPresenter::default());
        let (store, _storage, _temp) =
            store_signing_in_with(presenter.clone(), MemoryStorage::builder()).await;

        crate::test_fixtures::test_sync_status(&store)
            .sign_in(coven::CloudProvider::Dropbox)
            .await
            .expect_err("the presenter cancels");

        let presented = presenter.presented.lock().unwrap().clone();
        assert_eq!(presented.len(), 1);
        let url = reqwest::Url::parse(&presented[0]).unwrap();
        let scope = url
            .query_pairs()
            .find(|(name, _)| name == "scope")
            .expect("the request names its scope")
            .1
            .into_owned();
        assert!(scope.split(' ').any(|s| s == "sharing.read"), "{scope}");
    }

    #[tokio::test]
    async fn signing_in_again_to_s3_storage_presents_no_sign_in() {
        let presenter = Arc::new(RecordingPresenter::default());
        let (store, storage, _temp) =
            store_signing_in_with(presenter.clone(), MemoryStorage::builder()).await;
        store
            .setup_s3_storage(
                storage.config(),
                "test-key".into(),
                coven::SecretText::new("test-secret".into()),
                &|_| (),
            )
            .await
            .unwrap();

        let error = crate::test_fixtures::test_sync_status(&store)
            .sign_in_again(&|_| ())
            .await
            .expect_err("an S3 library takes a new access key instead");

        assert!(matches!(error, super::SetupCallError::Unsupported(_)), "{error}");
        assert!(presenter.presented.lock().unwrap().is_empty());
    }

    /// iCloud's account signs in with the system, so signing in again to
    /// iCloud storage presents nothing and sets the recorded location up.
    #[tokio::test]
    async fn signing_in_again_to_icloud_storage_sets_its_location_up() {
        let presenter = Arc::new(RecordingPresenter::default());
        let location = coven::StorageConfig::CloudKit {
            container: "iCloud.fm.bae.desktop".into(),
            owner: "owner".into(),
            zone: "store".into(),
        };
        let (store, _storage, _temp) = store_signing_in_with(
            presenter.clone(),
            MemoryStorage::builder().location(location.clone()),
        )
        .await;
        store.setup_cloudkit_storage(&|_| ()).await.unwrap();

        crate::test_fixtures::test_sync_status(&store).sign_in_again(&|_| ()).await.unwrap();

        assert_eq!(store.storage_config().await.unwrap(), Some(location));
        assert!(presenter.presented.lock().unwrap().is_empty());
    }
}
