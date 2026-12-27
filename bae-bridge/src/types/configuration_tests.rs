use super::super::*;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::CatalogError;
use bae_import::ImportError;

#[test]
fn unexpected_import_data_is_distinct_from_domain_refusals() {
    let error = ImportError::CoverArt { detail: "unsupported image decoder".into() };
    let expected_detail = error.to_string();
    let BridgeError::Diagnostic { category, detail, .. } = BridgeError::from(error) else {
        panic!("unexpected data must retain a diagnostic");
    };
    assert_eq!(detail, expected_detail);
    assert_eq!(category, BridgeErrorCategory::ImportData);
}

#[test]
fn a_catalog_answer_bae_cannot_read_names_the_catalog() {
    for error in [
        ImportError::Catalog(CatalogError::SourceData {
            catalog: Catalog::MusicBrainz,
            detail: "missing track title".into(),
        }),
        ImportError::from(bae_catalogs::musicbrainz::MusicBrainzError::Other(
            "invalid release JSON".into(),
        )),
    ] {
        let expected_detail = error.to_string();
        let BridgeError::Diagnostic { category, detail, .. } = BridgeError::from(error) else {
            panic!("an unreadable answer must retain a diagnostic");
        };
        assert_eq!(detail, expected_detail);
        assert_eq!(
            category,
            BridgeErrorCategory::CatalogAnswerUnreadable { catalog: "MusicBrainz".into() }
        );
    }
}

#[test]
fn internal_import_failure_retains_its_category() {
    let error = ImportError::Internal { detail: "missing prepared bytes".into() };
    assert!(matches!(BridgeError::from(error), BridgeError::Diagnostic {
        category: BridgeErrorCategory::Internal, detail, ..
    } if detail.contains("missing prepared bytes")));
}

/// A store failure, an internal fault or a refusal crosses with its class,
/// whether the library or import met it: a stored value nothing writes as
/// damage, coven's work under way as busy.
#[test]
fn store_internal_and_refused_failures_keep_their_category() {
    use bae_app_base::LibraryError;
    let busy = || bae_store::DbError::from(coven::DbError::ClaimPending);
    let cases: [(BridgeError, BridgeErrorCategory); 6] = [
        (
            LibraryError::Database(bae_store::DbError::unreadable("a column", "a value")).into(),
            BridgeErrorCategory::DatabaseDamaged,
        ),
        (
            ImportError::Database(bae_store::DbError::unreadable("a column", "a value")).into(),
            BridgeErrorCategory::DatabaseDamaged,
        ),
        (LibraryError::Database(busy()).into(), BridgeErrorCategory::DatabaseBusy),
        (ImportError::Database(busy()).into(), BridgeErrorCategory::DatabaseBusy),
        (
            LibraryError::Internal("prepared state missing".into()).into(),
            BridgeErrorCategory::Internal,
        ),
        (
            ImportError::Internal { detail: "prepared state missing".into() }.into(),
            BridgeErrorCategory::Internal,
        ),
    ];
    for (error, category) in cases {
        assert!(
            matches!(&error, BridgeError::Diagnostic { category: actual, .. } if *actual == category),
            "{error:?}"
        );
    }
}

/// A library operation that ran an import step (the release editor's
/// catalog apply) crosses with the import refusal's own category, so every
/// app words that refusal rather than a generic import failure.
#[test]
fn an_import_refusal_inside_a_library_error_crosses_as_itself() {
    use bae_app_base::LibraryError;
    let cases = [
        (
            ImportError::MetadataTrackCount { folder_tracks: 10, release_tracks: 12 },
            BridgeErrorCategory::MetadataTrackCount { folder_tracks: 10, release_tracks: 12 },
        ),
        (
            ImportError::TiedMediums {
                sides: vec![bae_types::mediums::SideHeading::Disc { disc: 1 }],
            },
            BridgeErrorCategory::TiedMediums {
                sides: vec![bae_bridge_shared::BridgeSideHeading::Disc { disc: 1 }],
            },
        ),
    ];
    for (error, category) in cases {
        assert!(matches!(
            BridgeError::from(LibraryError::from(error)),
            BridgeError::Diagnostic { category: actual, .. } if actual == category
        ));
    }
}

#[test]
fn a_failed_catalog_lookup_crosses_with_its_catalog_and_status() {
    let error = ImportError::from(bae_catalogs::discogs::client::DiscogsError::Provider {
        status: 500u16.try_into().unwrap(),
        told_wait: None,
    });
    let BridgeError::Diagnostic { category, .. } = BridgeError::from(error) else {
        panic!("a failed lookup is a diagnostic");
    };
    assert_eq!(
        category,
        BridgeErrorCategory::CatalogLookupFailed {
            catalog: "Discogs".into(),
            failure: bae_bridge_shared::BridgeLookupFailure::Provider { status: Some(500) },
        }
    );
}

#[test]
fn expected_local_and_draft_failures_keep_their_presentation() {
    for (error, expected) in [
        (
            ImportError::LocalCover { detail: "selected image disappeared".into() },
            BridgeErrorCategory::Import,
        ),
        (
            ImportError::LocalCover { detail: "permission denied reading selected image".into() },
            BridgeErrorCategory::Import,
        ),
        (
            ImportError::MetadataTrackCount { folder_tracks: 14, release_tracks: 15 },
            BridgeErrorCategory::MetadataTrackCount { folder_tracks: 14, release_tracks: 15 },
        ),
        (ImportError::CandidateImportInProgress, BridgeErrorCategory::CandidateImportInProgress),
        (ImportError::CandidateBeingIdentified, BridgeErrorCategory::CandidateBeingIdentified),
        (
            ImportError::FilesAlreadyImported { release_id: "release-1".into() },
            BridgeErrorCategory::FilesAlreadyImported,
        ),
        (ImportError::AlbumGone { album_id: "album-1".into() }, BridgeErrorCategory::AlbumGone),
        (
            ImportError::from(bae_import::DiscogsKeyError::Keyring(coven::KeyError::StoreClosed)),
            BridgeErrorCategory::Config,
        ),
    ] {
        assert!(
            matches!(BridgeError::from(error), BridgeError::Diagnostic {category, ..} if category == expected)
        );
    }
    assert_eq!(
        bridge_error_category_key(BridgeErrorCategory::ImportData),
        bridge_error_category_key(BridgeErrorCategory::Import)
    );
}

#[test]
fn a_search_without_catalogs_has_its_own_localized_settings_notice() {
    let BridgeError::Diagnostic { category, .. } = BridgeError::from(ImportError::NoCatalogAsked)
    else {
        panic!("a search without catalogs returns a diagnostic");
    };
    assert!(!category.detail_adds_to_line());
    assert_eq!(bridge_error_category_key(category), "core.import.error.no_catalog_asked");
}

#[test]
fn artwork_request_conditions_remain_expected_at_the_bridge() {
    for status in [403, 500] {
        let error = ImportError::from(bae_catalogs::remote_image::RemoteImageError::at(
            "https://coverartarchive.org/release/release-1/front",
            bae_catalogs::remote_image::RemoteImageFailure::Status {
                status,
                detail: "artwork request failed".into(),
            },
        ));
        assert!(matches!(
            BridgeError::from(error),
            BridgeError::Diagnostic {
                category: BridgeErrorCategory::CatalogLookupFailed { catalog, .. },
                ..
            } if catalog == "Cover Art Archive"
        ));
    }
}

#[tokio::test]
async fn actual_artwork_data_failure_reaches_the_bridge_with_its_detail() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let server = bae_util::test_spawn::task(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut request = [0; 4096];
        let received = stream.read(&mut request).await.unwrap();
        assert!(received > 0, "client must send a request before the response");
        let body = "invalid image ".repeat(30);
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(response.as_bytes()).await.unwrap();
        stream.shutdown().await.unwrap();
    });
    let (store, _store_dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let error = ImportError::from(
        bae_local_cache::images::RemoteImageCache::for_test(
            bae_util::http::Http::for_test().serve("images.example", &origin),
            store,
            bae_diagnostics::Diagnostics::noop(),
        )
        .fetch("https://images.example/cover")
        .await
        .unwrap_err(),
    );
    let detail = error.to_string();
    assert!(detail.contains("not a valid image"), "{detail}");
    let BridgeError::Diagnostic { category, detail: crossed, .. } = BridgeError::from(error) else {
        panic!("diagnostic")
    };
    assert_eq!(
        category,
        BridgeErrorCategory::CatalogAnswerUnreadable { catalog: "images.example".to_string() }
    );
    assert_eq!(crossed, detail);
    server.await.unwrap();
}

/// Retry is worth offering for a busy database and never for a damaged one,
/// a cancellation or a library that isn't there.
#[test]
fn retry_helps_only_where_core_says_it_can() {
    let diagnostic = |category| BridgeError::diagnostic(category, "the database's fault");
    assert!(bridge_error_retry_can_help(&diagnostic(BridgeErrorCategory::DatabaseBusy)));
    assert!(!bridge_error_retry_can_help(&diagnostic(BridgeErrorCategory::DatabaseDamaged)));
    assert!(bridge_error_retry_can_help(&diagnostic(BridgeErrorCategory::Storage {
        failure: BridgeStorageFailure::Network
    })));
    assert!(!bridge_error_retry_can_help(&diagnostic(BridgeErrorCategory::Storage {
        failure: BridgeStorageFailure::Authentication
    })));
    assert!(!bridge_error_retry_can_help(&BridgeError::Cancelled));
    assert!(!bridge_error_retry_can_help(&BridgeError::NotFound {
        entity: BridgeEntityKind::Library,
        id: "a library".into()
    }));
}
