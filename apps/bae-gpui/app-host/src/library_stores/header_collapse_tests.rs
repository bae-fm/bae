use bae_gpui_services::header_collapse::HeaderCollapse;
use gpui::px;

#[test]
fn tracks_offset_in_zone() {
    let mut collapse = HeaderCollapse::default();
    assert_eq!(collapse.update(px(-5.0)), None);
    assert_eq!(collapse.update(px(16.0)), Some(0.25));
    assert_eq!(collapse.update(px(32.0)), Some(0.5));
    assert_eq!(collapse.update(px(32.0)), None);
    assert_eq!(collapse.update(px(0.0)), Some(0.0));
}

#[test]
fn compact_deep() {
    let mut collapse = HeaderCollapse::default();
    assert_eq!(collapse.update(px(64.0)), Some(1.0));
    assert_eq!(collapse.update(px(240.0)), None);
    assert_eq!(collapse.progress(), 1.0);
}
