use super::*;

#[test]
fn an_editor_head_with_nothing_to_show_crosses_empty() {
    let head = BridgeReleaseEditHead::from_core(bae_import::ReleaseEditHead {
        cover: None,
        source_audio: None,
        records: None,
        discogs_page: None,
    });
    assert!(head.cover.is_none() && head.source_audio.is_none() && head.records.is_none());
    assert_eq!(head.discogs_page, None);
}
