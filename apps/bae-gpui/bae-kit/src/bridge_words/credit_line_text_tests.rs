use bae_bridge_shared::{BridgeCreditJoin, BridgeCreditLine, BridgeCreditedName, BridgePersonLink};

use super::{strings, BridgeText, CreditLineText};

fn line(names: &[(&str, Option<BridgeCreditJoin>)]) -> BridgeCreditLine {
    BridgeCreditLine {
        names: names
            .iter()
            .map(|(name, join)| BridgeCreditedName {
                name: (*name).into(),
                join: join.clone(),
                link: None,
            })
            .collect(),
    }
}

#[test]
fn recognized_join_then_plain_run() {
    let credits = line(&[
        ("Artist A", Some(BridgeCreditJoin::Featuring)),
        ("Artist B", None),
        ("Artist C", None),
        ("Artist D", Some(BridgeCreditJoin::Unrecognized { text: " / ".into() })),
        ("Artist E", None),
    ]);
    assert_eq!(
        credits.text(&strings("en-US")),
        "Artist A feat. Artist B, Artist C, and Artist D / Artist E"
    );
}

#[test]
fn plain_names() {
    let credits = line(&[("Artist A", None), ("Artist B", None)]);
    assert_eq!(credits.text(&strings("en-US")), "Artist A and Artist B");
}

#[test]
fn written_join() {
    let credits = line(&[
        ("Artist A", Some(BridgeCreditJoin::Unrecognized { text: " / ".into() })),
        ("Artist B", None),
    ]);
    assert_eq!(credits.text(&strings("en-US")), "Artist A / Artist B");
}

mod every_recognized_join {
    use super::*;

    macro_rules! cases {
        ($($name:ident: $join:ident => $expected:literal),+ $(,)?) => {
            $(
                #[test]
                fn $name() {
                    let credits = line(&[("Artist A", Some(BridgeCreditJoin::$join)), ("Artist B", None)]);
                    assert_eq!(credits.text(&strings("en-US")), $expected);
                }
            )+
        };
    }

    cases! {
        featuring: Featuring => "Artist A feat. Artist B",
        ampersand: Ampersand => "Artist A & Artist B",
        and: And => "Artist A and Artist B",
        with: With => "Artist A with Artist B",
        versus: Versus => "Artist A vs. Artist B",
    }
}

#[test]
fn edges() {
    let strings = strings("en-US");
    assert_eq!(line(&[("Artist A", Some(BridgeCreditJoin::With))]).text(&strings), "Artist A");
    assert_eq!(line(&[]).text(&strings), "");
}

#[test]
fn linked_runs_keep_each_names_page() {
    let strings = strings("en-US");
    let first = BridgePersonLink::Artist { id: "a".into() };
    let last = BridgePersonLink::Artist { id: "b".into() };
    let mut credits = line(&[("Artist A", Some(BridgeCreditJoin::Featuring)), ("Artist A", None)]);
    credits.names[0].link = Some(first.clone());
    credits.names[1].link = Some(last.clone());
    let sentence = credits.name_sentence(&strings);
    assert_eq!(sentence.text(), credits.text(&strings));
    assert_eq!(sentence.runs[0].text, "Artist A");
    assert_eq!(sentence.runs[0].page, Some(first));
    assert_eq!(sentence.runs[1].text, " feat. ");
    assert_eq!(sentence.runs[1].page, None);
    assert_eq!(sentence.runs[2].text, "Artist A");
    assert_eq!(sentence.runs[2].page, Some(last));
    let unlinked = line(&[("Artist B", None)]).name_sentence(&strings);
    assert_eq!(unlinked.runs[0].page, None);
}

#[test]
fn reordered_join_moves_each_name_with_its_page() {
    use super::{credits::assemble_join, NameRun};
    use crate::strings::CreditJoinPart;

    let first = BridgePersonLink::Artist { id: "a".into() };
    let last = BridgePersonLink::Artist { id: "b".into() };
    let runs = assemble_join(
        vec![NameRun { text: "Artist A".into(), page: Some(first.clone()) }],
        vec![NameRun { text: "Artist A".into(), page: Some(last.clone()) }],
        vec![CreditJoinPart::After, CreditJoinPart::Literal(" with "), CreditJoinPart::Before],
    );
    assert_eq!(runs[0].page, Some(last));
    assert_eq!(runs[1].page, None);
    assert_eq!(runs[2].page, Some(first));
}
