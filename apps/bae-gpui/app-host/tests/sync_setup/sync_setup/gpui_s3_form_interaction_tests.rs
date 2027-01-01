use bae_gpui_bae_kit::BridgeStorageFailure;
use bae_gpui_bae_kit_services::S3SetupFields;
use gpui::TestAppContext;

use super::s3_form_window::{typed, values, S3FormWindow, Values};

const REGION: &str = "The region or endpoint does not match this S3 storage.";
const BUCKET: &str = "The place where the library is stored was not found.";
const OCCUPIED: &str = "Use empty S3 storage or a folder that only this library uses.";

/// The values `fields` sets up with, under `secret_key`.
fn with_secret(fields: &S3SetupFields, secret_key: &str) -> Values {
    let (endpoint, region, bucket, access_key, _) = values(fields.config());
    (endpoint, region, bucket, access_key, secret_key.into())
}

#[gpui::test]
async fn set_up_waits_for_the_required_values(_cx: &mut TestAppContext) {
    let mut fields = typed();
    fields.secret_key.clear();
    let mut form = S3FormWindow::open(fields).await;
    form.click("Press Set up with no secret", "s3-set-up");
    assert_eq!(*form.set_up.borrow(), []);

    form.click("Focus the secret", "s3-secret-access-key");
    form.window.component.input("Type the secret", |window| window.type_text("s"));
    form.click("Press Set up", "s3-set-up");

    assert_eq!(*form.set_up.borrow(), [with_secret(&typed(), "s")]);
    form.finish();
}

#[gpui::test]
async fn enter_in_a_field_sets_up(_cx: &mut TestAppContext) {
    let mut form = S3FormWindow::open(typed()).await;
    form.click("Focus the region", "s3-region");
    form.window.component.input("Press Enter", |window| window.shortcut("enter"));
    assert_eq!(*form.set_up.borrow(), [values(typed().config())]);
    form.finish();
}

#[gpui::test]
async fn cancel_hands_back_to_the_caller(_cx: &mut TestAppContext) {
    let mut form = S3FormWindow::open(typed()).await;
    form.click("Press Cancel", "s3-cancel");
    assert_eq!(*form.cancelled.borrow(), 1);
    assert_eq!(*form.set_up.borrow(), []);
    form.finish();
}

#[gpui::test]
async fn a_refusal_keeps_the_typed_values(_cx: &mut TestAppContext) {
    let mut form = S3FormWindow::open(typed()).await;
    form.click("Focus the secret", "s3-secret-access-key");
    form.window.component.input("Change the secret", |window| window.type_text("!"));

    form.refuse(BridgeStorageFailure::RegionMismatch);
    assert!(form.words().contains(&REGION.to_owned()));
    form.click("Set up again", "s3-set-up");

    let secret = format!("{}!", typed().secret_key);
    assert_eq!(*form.set_up.borrow(), [with_secret(&typed(), &secret)]);
    assert!(!form.words().contains(&REGION.to_owned()), "a new setup clears the refusal");
    form.finish();
}

#[gpui::test]
async fn a_refused_location_is_said_under_its_field(_cx: &mut TestAppContext) {
    let mut form = S3FormWindow::open(typed()).await;
    form.refuse(BridgeStorageFailure::ContainerNotFound);
    let words = form.words();
    let at = |word: &str| words.iter().position(|painted| painted == word).expect(word);
    assert!(at("Bucket") < at(BUCKET) && at(BUCKET) < at("Key"), "{words:?}");

    form.refuse(BridgeStorageFailure::OwnLocationRequired);
    assert!(form.words().contains(&OCCUPIED.to_owned()));
    assert!(!form.words().contains(&BUCKET.to_owned()));
    form.finish();
}

#[gpui::test]
async fn a_refused_key_is_said_over_the_form(_cx: &mut TestAppContext) {
    let mut form = S3FormWindow::open(typed()).await;
    form.refuse(BridgeStorageFailure::Authentication);
    let words = form.words();
    let at = |word: &str| words.iter().position(|painted| painted == word).expect(word);
    assert!(at("Key rejected") < at("Location"), "{words:?}");
    assert!(words.contains(&"Check the access key ID and secret access key.".to_owned()));

    form.refuse(BridgeStorageFailure::PermissionDenied);
    let words = form.words();
    assert!(words.contains(&"Access denied".to_owned()));
    assert!(!words.contains(&"Key rejected".to_owned()));
    form.finish();
}
