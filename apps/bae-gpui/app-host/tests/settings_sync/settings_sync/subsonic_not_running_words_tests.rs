use bae_gpui_bae_kit::{bridge_words::SubsonicNotRunningWords, BridgeSubsonicNotRunning};

use crate::test_strings::english;

#[test]
fn network_gone_uses_the_system_name() {
    let failure = BridgeSubsonicNotRunning::NetworkGone { interface: "en0".into() };
    assert_eq!(
        failure.line(&english(), |interface| (interface == "en0").then(|| "Wi-Fi".into())),
        "Wi-Fi is not connected",
    );
}

#[test]
fn unnamed_interface_keeps_its_bsd_name() {
    let failure = BridgeSubsonicNotRunning::NetworkGone { interface: "utun9".into() };
    assert_eq!(failure.line(&english(), |_| None), "utun9 is not connected");
}

#[test]
fn failure_is_the_detail() {
    let failure = BridgeSubsonicNotRunning::Failed { detail: "Permission denied".into() };
    assert_eq!(failure.line(&english(), |_| None), "Permission denied");
}
