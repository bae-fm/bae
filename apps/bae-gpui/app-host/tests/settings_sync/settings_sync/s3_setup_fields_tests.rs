use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs, Strings},
    BridgeError, BridgeErrorCategory, BridgeStorageFailure,
};
use bae_gpui_bae_kit_services::{S3SetupField, S3SetupFields, S3SetupKeyRejection};

fn failure(failure: BridgeStorageFailure) -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Storage { failure }, "")
}

#[test]
fn places_by_reason() {
    for (reason, field) in [
        (BridgeStorageFailure::RegionMismatch, S3SetupField::Region),
        (BridgeStorageFailure::ContainerNotFound, S3SetupField::Bucket),
        (BridgeStorageFailure::OwnLocationRequired, S3SetupField::Bucket),
    ] {
        let mut fields = S3SetupFields::default();
        let error = failure(reason);
        assert!(fields.place(&error));
        assert_eq!(fields.field_failure(), Some(&(field, error)));
        fields.clear_failure();
        assert_eq!(fields.field_failure(), None);
    }
}

#[test]
fn leaves_the_rest() {
    let mut fields = S3SetupFields::default();
    assert!(!fields.place(&failure(BridgeStorageFailure::Authentication)));
    assert!(!fields.place(&failure(BridgeStorageFailure::PermissionDenied)));
    assert_eq!(fields.field_failure(), None);
}

#[test]
fn words_refused_keys() {
    let locales = LocalePreferences { languages: vec!["en-US".into()], ..Default::default() };
    let strings = Strings::new(locales.resolve(), MessageBugs::new(|detail| panic!("{detail}")));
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
