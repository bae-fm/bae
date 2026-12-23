use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::{
    BridgeError, BridgeErrorCategory, BridgeSaveSyncConfig, BridgeStorageFailure,
};
use bae_gpui_bae_kit_services::S3SetupFields;
use bae_gpui_settings_window::GpuiS3Form;

use super::hosted::Hosted;
use crate::layer_window::LayerWindow;

/// The endpoint, region, bucket, access key ID and secret access key of a setup.
pub(super) type Values = (Option<String>, String, String, String, String);

pub(super) fn values(config: BridgeSaveSyncConfig) -> Values {
    let BridgeSaveSyncConfig { endpoint, region, bucket, access_key, secret_key, profile: _ } =
        config;
    (endpoint, region, bucket, access_key, secret_key)
}

/// The form over its window, with what its handlers were asked.
pub(super) struct S3FormWindow {
    pub window: LayerWindow<Hosted<GpuiS3Form>>,
    pub set_up: Rc<RefCell<Vec<Values>>>,
    pub cancelled: Rc<RefCell<usize>>,
}

pub(super) fn typed() -> S3SetupFields {
    let mut fields = S3SetupFields::default();
    fields.endpoint = "https://s3.home.lan".into();
    fields.region = "us-east-1".into();
    fields.bucket = "my-bucket".into();
    fields.access_key = "a1b2c3d4e5f6".into();
    fields.secret_key = "abcdefghijkl".into();
    fields
}

pub(super) fn refusal(failure: BridgeStorageFailure) -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Storage { failure }, "The fixture refused")
}

impl S3FormWindow {
    pub(super) async fn open(fields: S3SetupFields) -> Self {
        let set_up = Rc::new(RefCell::new(Vec::new()));
        let cancelled = Rc::new(RefCell::new(0));
        let (asked, left) = (set_up.clone(), cancelled.clone());
        let window = LayerWindow::open("en-US", move |parts, window, cx| {
            Hosted::new(parts, window, cx, |parts, window, cx| {
                GpuiS3Form::new(
                    fields,
                    Rc::new(move |config, _, _| asked.borrow_mut().push(values(config))),
                    Rc::new(move |_, _| *left.borrow_mut() += 1),
                    parts.stack.clone(),
                    parts.theme.clone(),
                    parts.strings.clone(),
                    window,
                    cx,
                )
            })
        })
        .await;
        Self { window, set_up, cancelled }
    }

    pub(super) fn click(&mut self, name: &'static str, id: &'static str) {
        self.window.component.input(name, |window| window.click(id));
    }

    pub(super) fn refuse(&mut self, failure: BridgeStorageFailure) {
        let error = refusal(failure);
        self.window.component.update("Show the refusal", |hosted, _, cx| {
            hosted.view.update(cx, |form, cx| form.refuse(&error, cx));
        });
    }

    pub(super) fn words(&mut self) -> Vec<String> {
        self.window.component.input.painted_words()
    }

    pub(super) fn finish(self) {
        self.window.close();
    }
}
