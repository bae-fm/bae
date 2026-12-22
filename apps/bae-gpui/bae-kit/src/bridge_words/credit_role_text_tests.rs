use bae_bridge_shared::{BridgeCreditRole, BridgeTermLabel};

use super::{strings, BridgeText};

fn verbatim(text: &str) -> BridgeTermLabel {
    BridgeTermLabel::Verbatim { text: text.into() }
}

fn localized(key: &str) -> BridgeTermLabel {
    BridgeTermLabel::Localized { key: key.into() }
}

#[test]
fn plain_role() {
    let role = BridgeCreditRole { role: verbatim("Arranger"), qualifiers: vec![] };
    assert_eq!(role.text(&strings("en-US")), "Arranger");
}

#[test]
fn qualified_role() {
    let role = BridgeCreditRole {
        role: verbatim("Engineer"),
        qualifiers: vec![verbatim("assistant"), verbatim("Strings"), verbatim("Album Design")],
    };
    assert_eq!(role.text(&strings("en-US")), "Engineer (assistant, Strings, and Album Design)");
}

#[test]
fn named_role() {
    let role = BridgeCreditRole {
        role: localized("core.credit.role.engineer"),
        qualifiers: vec![localized("core.credit.qualifier.assistant")],
    };
    assert_eq!(role.text(&strings("en-US")), "Engineer (assistant)");
}

#[test]
fn performed_part() {
    let strings = strings("en-US");
    let bass = BridgeCreditRole {
        role: localized("core.credit.instrument.17f9f065-2312-4a24-8309-6f6dd63e2e33"),
        qualifiers: vec![localized("core.credit.qualifier.guest")],
    };
    let lead = BridgeCreditRole {
        role: localized("core.credit.voice.8e2a3255-87c2-4809-a174-98cb3704f1a5"),
        qualifiers: vec![],
    };
    assert_eq!(bass.text(&strings), "Bass guitar (guest)");
    assert_eq!(lead.text(&strings), "Lead vocals");
}
