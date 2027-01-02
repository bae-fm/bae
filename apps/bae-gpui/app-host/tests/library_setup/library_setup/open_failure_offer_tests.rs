use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, BridgeError, BridgeErrorCategory, BridgeOpenError,
    BridgeStoredAt,
};
use bae_gpui_services::load_error::{LoadAction, LoadError, LoadStep};

fn damaged() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::DatabaseDamaged, "x")
}

#[test]
fn reset_offered() {
    let from = BridgeStoredAt::Computer { name: "Ana’s Mac".into() };
    let offered = BridgeOpenError::ResetOffered { from: from.clone(), error: Box::new(damaged()) };
    let failure = LoadError::open("library-1".into(), offered).unwrap();
    assert_eq!(failure.step, LoadStep::Open { library_id: "library-1".into() });
    assert_eq!(failure.action, Some(LoadAction::OfferReset(from)));
}

#[test]
fn failed() {
    let failure =
        LoadError::open("library-1".into(), BridgeOpenError::Failed { error: damaged() }).unwrap();
    assert_eq!(failure.action, None);
}

#[test]
fn busy() {
    let error = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "x");
    let failure = LoadError::open("library-1".into(), BridgeOpenError::Failed { error }).unwrap();
    assert_eq!(failure.action, Some(LoadAction::Retry));
}

#[test]
fn reset_in_place_of_retry() {
    let error = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "x");
    let offered =
        BridgeOpenError::ResetOffered { from: BridgeStoredAt::Cloud, error: Box::new(error) };
    let failure = LoadError::open("library-1".into(), offered).unwrap();
    assert_eq!(failure.action, Some(LoadAction::OfferReset(BridgeStoredAt::Cloud)));
}

#[test]
fn cancelled() {
    let open = BridgeOpenError::Failed { error: BridgeError::Cancelled };
    assert!(LoadError::open("library-1".into(), open).is_none());
}

#[test]
fn removal_failure_without_retry() {
    assert!(!damaged().offers_retry());
    assert!(BridgeError::diagnostic(BridgeErrorCategory::Network, "x").offers_retry());
}
