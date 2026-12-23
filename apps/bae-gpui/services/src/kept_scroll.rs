use bae_gpui_bae_kit_services::ListAnchor;
use gpui::Pixels;

#[derive(Default)]
pub struct KeptScroll<Id> {
    pub anchor: Option<ListAnchor<Id>>,
    pub offset: Pixels,
}
