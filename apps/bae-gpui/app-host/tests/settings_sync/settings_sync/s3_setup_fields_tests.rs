use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BridgeStorageFailure};
use bae_gpui_bae_kit_services::{S3SetupField, S3SetupFields, S3SetupKeyRejection};
use bae_gpui_test_support::for_each_case;

use crate::test_strings::english;

fn failure(failure: BridgeStorageFailure) -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Storage { failure }, "")
}

fn places_by_reason((reason, field): (BridgeStorageFailure, S3SetupField)) {
    let mut fields = S3SetupFields::default();
    let error = failure(reason);
    assert!(fields.place(&error));
    assert_eq!(fields.field_failure(), Some(&(field, error)));
    fields.clear_failure();
    assert_eq!(fields.field_failure(), None);
}

for_each_case!(places_by_reason:
    region_mismatch => (BridgeStorageFailure::RegionMismatch, S3SetupField::Region),
    container_not_found => (BridgeStorageFailure::ContainerNotFound, S3SetupField::Bucket),
    own_location_required => (BridgeStorageFailure::OwnLocationRequired, S3SetupField::Bucket),
);

#[test]
fn leaves_the_rest() {
    let mut fields = S3SetupFields::default();
    assert!(!fields.place(&failure(BridgeStorageFailure::Authentication)));
    assert!(!fields.place(&failure(BridgeStorageFailure::PermissionDenied)));
    assert_eq!(fields.field_failure(), None);
}

#[test]
fn words_refused_keys() {
    let strings = english();
    let rejected = S3SetupFields::key_rejection(&failure(BridgeStorageFailure::Authentication));
    let denied = S3SetupFields::key_rejection(&failure(BridgeStorageFailure::PermissionDenied));

    assert_eq!(rejected, Some(S3SetupKeyRejection::NotAccepted));
    assert_eq!(denied, Some(S3SetupKeyRejection::CannotUseBucket));
    assert_eq!(S3SetupFields::key_rejection(&failure(BridgeStorageFailure::RegionMismatch)), None);
    assert_eq!(
        rejected.unwrap().words(&strings),
        ("Key rejected".to_owned(), "Check the access key ID and secret access key.".to_owned()),
    );
    assert_eq!(
        denied.unwrap().words(&strings),
        (
            "Access denied".to_owned(),
            "Give this key read and write access to this S3 storage, or use another key."
                .to_owned(),
        ),
    );
}
