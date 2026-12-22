use bae_gpui_bae_kit::{
    BridgeError, BridgeErrorCategory, BridgeSaveSyncConfig, BridgeStorageFailure,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum S3SetupField {
    Region,
    Bucket,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum S3SetupKeyRejection {
    NotAccepted,
    CannotUseBucket,
}

impl S3SetupKeyRejection {
    pub fn words(self, strings: &bae_gpui_bae_kit::strings::Strings) -> (String, String) {
        use bae_gpui_bae_kit::text;

        let (title, detail) = match self {
            Self::NotAccepted => (
                text!(strings, Core, "ui.gpui.s3.key_rejected"),
                text!(strings, Localizable, "This key was not accepted. Check the access key ID and secret access key."),
            ),
            Self::CannotUseBucket => (
                text!(strings, Core, "ui.gpui.s3.access_denied"),
                text!(strings, Localizable, "This key cannot use this S3 storage. Give it read and write access, or use another key."),
            ),
        };
        (title.into_owned(), detail.into_owned())
    }
}

#[derive(Default)]
pub struct S3SetupFields {
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key: String,
    pub secret_key: String,
    field_failure: Option<(S3SetupField, BridgeError)>,
}

impl S3SetupFields {
    pub fn ready(&self) -> bool {
        !self.region.is_empty()
            && !self.bucket.is_empty()
            && !self.access_key.is_empty()
            && !self.secret_key.is_empty()
    }

    pub fn config(&self) -> BridgeSaveSyncConfig {
        BridgeSaveSyncConfig {
            endpoint: (!self.endpoint.is_empty()).then(|| self.endpoint.clone()),
            region: self.region.clone(),
            bucket: self.bucket.clone(),
            access_key: self.access_key.clone(),
            secret_key: self.secret_key.clone(),
            profile: None,
        }
    }

    pub fn place(&mut self, error: &BridgeError) -> bool {
        let field = match storage_failure(error) {
            Some(BridgeStorageFailure::RegionMismatch) => S3SetupField::Region,
            Some(
                BridgeStorageFailure::ContainerNotFound | BridgeStorageFailure::OwnLocationRequired,
            ) => S3SetupField::Bucket,
            _ => return false,
        };
        self.field_failure = Some((field, error.clone()));
        true
    }

    pub fn field_failure(&self) -> Option<&(S3SetupField, BridgeError)> {
        self.field_failure.as_ref()
    }

    pub fn clear_failure(&mut self) {
        self.field_failure = None;
    }

    pub fn key_rejection(error: &BridgeError) -> Option<S3SetupKeyRejection> {
        match storage_failure(error) {
            Some(BridgeStorageFailure::Authentication) => Some(S3SetupKeyRejection::NotAccepted),
            Some(BridgeStorageFailure::PermissionDenied) => {
                Some(S3SetupKeyRejection::CannotUseBucket)
            }
            _ => None,
        }
    }
}

fn storage_failure(error: &BridgeError) -> Option<&BridgeStorageFailure> {
    match error {
        BridgeError::Diagnostic { category: BridgeErrorCategory::Storage { failure }, .. } => {
            Some(failure)
        }
        _ => None,
    }
}
