use bae_gpui_bae_kit::{
    bridge_words::SubsonicNotRunningWords,
    strings::{LocalePreferences, MessageBugs, Strings},
    BridgeSubsonicNotRunning,
};

fn strings() -> Strings {
    let locales = LocalePreferences { languages: vec!["en-US".into()], ..Default::default() };
    Strings::new(locales.resolve(), MessageBugs::new(|detail| panic!("{detail}")))
}

#[test]
fn network_gone_uses_the_system_name() {
    let failure = BridgeSubsonicNotRunning::NetworkGone { interface: "en0".into() };
    assert_eq!(
        failure.line(&strings(), |interface| (interface == "en0").then(|| "Wi-Fi".into())),
        "Wi-Fi is not connected",
    );
}

#[test]
fn unnamed_interface_keeps_its_bsd_name() {
    let failure = BridgeSubsonicNotRunning::NetworkGone { interface: "utun9".into() };
    assert_eq!(failure.line(&strings(), |_| None), "utun9 is not connected");
}

#[test]
fn failure_is_the_detail() {
    let failure = BridgeSubsonicNotRunning::Failed { detail: "Permission denied".into() };
    assert_eq!(failure.line(&strings(), |_| None), "Permission denied");
}
