use bae_gpui_bae_kit::{BridgeCloudProvider, BridgeError, BridgeErrorCategory};
use bae_gpui_services::load_error::{LoadAction, LoadError, LoadStep};

fn reset(category: BridgeErrorCategory) -> LoadError {
    LoadError::reset("library".into(), BridgeError::diagnostic(category, "x")).unwrap()
}

#[test]
fn signed_out() {
    let failure = reset(BridgeErrorCategory::SignedOut { provider: BridgeCloudProvider::Dropbox });
    assert_eq!(failure.step, LoadStep::Reset { library_id: "library".into() });
    assert_eq!(failure.action, Some(LoadAction::SignIn(BridgeCloudProvider::Dropbox)));
}

#[test]
fn network() {
    assert!(!matches!(reset(BridgeErrorCategory::Network).action, Some(LoadAction::SignIn(_))));
}

#[test]
fn retries_network() {
    assert_eq!(reset(BridgeErrorCategory::Network).action, Some(LoadAction::Retry));
}

#[test]
fn damaged_offers_no_retry() {
    assert_eq!(reset(BridgeErrorCategory::DatabaseDamaged).action, None);
}
