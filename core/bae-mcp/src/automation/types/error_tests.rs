use super::*;

#[test]
fn internal_ui_diagnostics_remain_internal() {
    let error = AutomationError::from(bae_diagnostics::UiError::diagnostic(
        bae_diagnostics::UiErrorCategory::Internal,
        "admission invariant",
    ));
    assert!(matches!(
        error,
        AutomationError::Internal(detail) if detail == "admission invariant"
    ));
}

fn full_disk() -> std::io::Error {
    std::io::Error::from(std::io::ErrorKind::StorageFull)
}

/// Check that MCP answers `error` as a full disk, with the error's own text.
#[track_caller]
fn assert_answers_a_full_disk<E>(error: E)
where
    E: std::fmt::Display,
    AutomationError: From<E>,
{
    let detail = error.to_string();
    let answer = AutomationError::from(error);
    assert!(matches!(&answer, AutomationError::Unavailable(said) if *said == detail), "{answer:?}");
}

#[test]
fn a_database_call_that_met_a_full_disk_answers_as_one() {
    assert_answers_a_full_disk(bae_store::DbError::Io(full_disk()));
}

#[test]
fn a_transfer_that_met_a_full_disk_answers_as_one() {
    assert_answers_a_full_disk(bae_transfers::TransferError::Database(bae_store::DbError::Io(
        full_disk(),
    )));
}

#[test]
fn an_import_that_met_a_full_disk_answers_as_one() {
    assert_answers_a_full_disk(ImportError::Database(bae_store::DbError::Io(full_disk())));
}

#[test]
fn a_person_lookup_that_met_a_full_disk_answers_as_one() {
    use bae_catalogs::person_fill::{PersonFetchError, PersonLookupFailed, PictureFetchError};

    let picture = bae_diagnostics::CategorizedError::new(
        bae_diagnostics::UiErrorCategory::Internal,
        full_disk(),
    );
    assert_answers_a_full_disk(bae_import::ReleaseEditError::PersonLookup(PersonLookupFailed {
        name: "Test Person".to_string(),
        failure: PersonFetchError::Picture(PictureFetchError::Image(picture)),
    }));
}
