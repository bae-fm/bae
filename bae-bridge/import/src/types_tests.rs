use super::*;

/// A candidate waiting on the identification queue crosses as queued, so
/// its pane says so rather than offering to start.
#[test]
fn a_queued_candidate_crosses_as_queued() {
    let queued = BridgeCandidateRuntimeSnapshot::from_core(bae_import::CandidateRuntimeView {
        has_cards: false,
        identify_state: bae_import::ShownIdentifyState::Queued,
        musicbrainz_busy: false,
    });
    assert!(matches!(queued.identify_state, BridgeShownIdentifyState::Queued));
}

/// A release read from several folders crosses as its folders, in play order,
/// each with the name the source list shows.
#[test]
fn a_release_read_from_several_folders_crosses_as_its_folders() {
    let parts = [
        bae_import::ReleasePart {
            folder: std::path::PathBuf::from("/music/Album/Disc 1"),
            prefix: "Disc 1/".into(),
        },
        bae_import::ReleasePart {
            folder: std::path::PathBuf::from("/music/Album/Disc 2"),
            prefix: "Disc 2/".into(),
        },
    ];
    let crossed: Vec<BridgeReleasePart> = parts.iter().map(BridgeReleasePart::from_core).collect();
    assert_eq!(
        crossed,
        vec![
            BridgeReleasePart { folder_path: "/music/Album/Disc 1".into(), name: "Disc 1".into() },
            BridgeReleasePart { folder_path: "/music/Album/Disc 2".into(), name: "Disc 2".into() },
        ]
    );
}

/// A candidate key whose name isn't UTF-8 shows as its escape.
#[cfg(unix)]
#[test]
fn a_candidate_key_whose_name_is_not_utf8_shows_as_its_escape() {
    use std::os::unix::ffi::OsStrExt;

    let path = std::path::Path::new("/music").join(std::ffi::OsStr::from_bytes(b"Caf\xE9"));
    let key = bae_import::CandidateKey::folder(&path);
    assert_eq!(bridge_candidate_key_text(Vec::<u8>::from(key)), "/music/Caf\\xE9");
    let grouping = bae_import::CandidateKey::grouping("g1");
    assert_eq!(bridge_candidate_key_text(Vec::<u8>::from(grouping)), "grouping:g1");
}

/// The text pools the search head carries cross for the search form's
/// autocomplete; a head with none crosses with none.
#[test]
fn a_search_head_s_signals_cross_with_it() {
    let head = |signals: Option<bae_identify::signals::TextSignal>| {
        crate::types::BridgeSearchHead::from_core(bae_import::SearchHead {
            typed: None,
            signals,
            artwork_image: None,
        })
    };
    let crossed = head(Some(bae_identify::signals::TextSignal::Settled {
        catalogs: vec!["CAT-1".to_string()],
        free_text: vec!["Album Title".to_string()],
    }))
    .signals
    .expect("the head's signals cross with it");
    let crate::types::BridgeTextSignal::Settled { catalogs, free_text } = crossed.text else {
        panic!("a settled text signal crosses as settled, got {:?}", crossed.text);
    };
    assert_eq!(free_text, vec!["Album Title".to_string()]);
    assert_eq!(catalogs, vec!["CAT-1".to_string()]);
    assert!(head(None).signals.is_none(), "a head with no signals carries none");
}
