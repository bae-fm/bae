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
