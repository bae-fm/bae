use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_catalog_name,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace},
    BridgeReleaseRecord,
};
use bae_gpui_bae_kit_views::{control::symbol, shot_elements::shown_text};
use gpui::{
    div, px, App, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window,
};

use crate::link_text::LinkControl;

/// The arrow after a link's name: the Mac's 8.3 points at the desktop's symbol
/// scale.
const ARROW: GpuiThemeIcon = GpuiThemeIcon { size: px(8.3), weight: FontWeight::NORMAL };

/// Opens a catalog record's page.
pub type OpenRecord = Rc<dyn Fn(&BridgeReleaseRecord, &mut Window, &mut App)>;

/// Every catalog that describes a release, as a wrapped row of links to each
/// catalog's page, in the order core lists them.
#[derive(IntoElement)]
pub struct GpuiRecordLinks {
    pub records: Vec<BridgeReleaseRecord>,
    pub theme: GpuiTheme,
    pub open: OpenRecord,
}

impl RenderOnce for GpuiRecordLinks {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let color = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let links = self
            .records
            .into_iter()
            .map(|record| {
                let name: SharedString = bridge_catalog_name(record.catalog).into();
                let view = GpuiThemeTextStyle::CHIP
                    .styled_div(true)
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(ThemeSpace::INLINE)
                    .whitespace_nowrap()
                    .text_color(color)
                    .child(shown_text(name.clone(), cx))
                    .child(symbol("north_east.svg", ARROW.symbol_size(), color));
                let open = self.open.clone();
                let id = ElementId::from((ElementId::from("release-record"), name.clone()));
                let link = LinkControl {
                    id,
                    name,
                    help: None,
                    view,
                    theme,
                    open: Rc::new(move |window, cx| open(&record, window, cx)),
                };
                link.element(window, cx)
            })
            .collect::<Vec<_>>();
        div().flex().flex_wrap().min_w_0().gap_x(px(12.)).gap_y(px(4.)).children(links)
    }
}
