use bae_gpui_bae_kit_views::Pasteboard;
use gpui::TestAppContext;

#[gpui::test]
fn clipboard_preserves_one_token_plain_text_round_trip(cx: &mut TestAppContext) {
    let text = "  Example file\nCafé  ";
    cx.update(|cx| Pasteboard::copy(text, cx));
    let item = cx.read(|cx| cx.read_from_clipboard()).expect("copy writes to the clipboard");
    assert_eq!(item.entries().len(), 1);
    assert_eq!(item.text().as_deref(), Some(text));
    assert!(item.metadata().is_none());
}
