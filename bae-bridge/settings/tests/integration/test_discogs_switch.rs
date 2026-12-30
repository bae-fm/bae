use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::sources::{BuildSources, CatalogService};
use bae_preferences::{DiscogsValidation, SourceAvailability};

const OFFICIAL: CatalogService = CatalogService::Official;

/// A library at `dir` holding a Discogs key Discogs accepted.
fn library_with_a_key(
    runtime: &tokio::runtime::Runtime,
    dir: &std::path::Path,
) -> (bae_app_base::test_libraries::TestLibrary, bae_bridge_settings::SettingsServices) {
    let library = runtime.block_on(bae_app_base::test_libraries::open_test_library(dir));
    runtime
        .block_on(library.catalogs().store_discogs_key("the-key", DiscogsValidation::Valid))
        .unwrap();
    let (_, services) = crate::start_services(runtime, &library);
    (library, services)
}

/// Switching Search Discogs off takes its key with it: the switch is how a
/// key goes.
#[test]
fn switching_discogs_off_clears_its_key() {
    let runtime = bae_app_base::test_libraries::multi_thread_runtime();
    let dir = bae_util::test_files::TestFolder::new();
    let (library, services) = library_with_a_key(&runtime, dir.path());

    runtime.block_on(async {
        services
            .set_metadata_source_enabled(LookupCatalog::Discogs, OFFICIAL, false)
            .await
            .unwrap();

        let preferences = library.manager().preferences().await.unwrap();
        assert_eq!(preferences.discogs, None, "the key's state is gone");
        assert_eq!(
            library.catalogs().stored_discogs_key().await.unwrap(),
            None,
            "so are its bytes"
        );
        let catalogs = preferences.catalog_availability(BuildSources::Official);
        assert_eq!(catalogs[1].state, SourceAvailability::Off);
    });
}

/// A switch the library refuses to move leaves the key where it is.
#[test]
fn a_refused_switch_keeps_the_key() {
    let runtime = bae_app_base::test_libraries::multi_thread_runtime();
    let dir = bae_util::test_files::TestFolder::new();
    let (library, services) = library_with_a_key(&runtime, dir.path());

    runtime.block_on(async {
        services
            .set_metadata_source_enabled(LookupCatalog::MusicBrainz, OFFICIAL, false)
            .await
            .unwrap();

        services
            .set_metadata_source_enabled(LookupCatalog::Discogs, OFFICIAL, false)
            .await
            .expect_err("Discogs is the only source left to search");

        assert_eq!(
            library.catalogs().stored_discogs_key().await.unwrap().as_deref(),
            Some("the-key")
        );
    });
}

/// Switching Search Discogs on needs no key: it waits for one.
#[test]
fn switching_discogs_on_without_a_key_waits_for_one() {
    let runtime = bae_app_base::test_libraries::multi_thread_runtime();
    let dir = bae_util::test_files::TestFolder::new();
    let library = runtime.block_on(bae_app_base::test_libraries::open_test_library(dir.path()));
    let (_, services) = crate::start_services(&runtime, &library);

    runtime.block_on(async {
        services
            .set_metadata_source_enabled(LookupCatalog::Discogs, OFFICIAL, false)
            .await
            .unwrap();

        services.set_metadata_source_enabled(LookupCatalog::Discogs, OFFICIAL, true).await.unwrap();

        let preferences = library.manager().preferences().await.unwrap();
        let catalogs = preferences.catalog_availability(BuildSources::Official);
        assert_eq!(catalogs[1].state, SourceAvailability::NotConfigured);
    });
}
