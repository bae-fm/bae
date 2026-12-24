//! Where the pressing was released: no answer, a country, or a region.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_country_codes, bridge_regions, bridge_words::BridgeText, strings::Strings, text,
    BridgePressingFactEdit, BridgeReleaseArea,
};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry};
use gpui::{ElementId, IntoElement, RenderOnce};

use crate::fact_button::{FactPickerSetup, PressingFactWrite, EMPTY_MARK};

#[derive(IntoElement)]
pub(crate) struct GpuiReleaseAreaPicker {
    pub id: ElementId,
    /// What a screen reader calls the picker.
    pub name: String,
    pub area: Option<BridgeReleaseArea>,
    pub setup: FactPickerSetup,
}

impl RenderOnce for GpuiReleaseAreaPicker {
    fn render(self, window: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let Self { id, name, area, setup } = self;
        let shown = area.as_ref().map(|area| area.text(setup.strings.read(cx)).into());
        let strings = setup.strings.clone();
        let write = setup.write.clone();
        let lines =
            Rc::new(move |cx: &mut gpui::App| Self::lines(area.as_ref(), strings.read(cx), &write));
        setup.button(id, name, shown, lines, window, cx)
    }
}

impl GpuiReleaseAreaPicker {
    /// The lines of the picker's menu: no answer, the countries, the regions, each of the two
    /// sorted by its name in the person's language, which is the order a person looks one up in.
    fn lines(
        chosen: Option<&BridgeReleaseArea>,
        strings: &Strings,
        write: &PressingFactWrite,
    ) -> Vec<MenuEntry> {
        let line = |title: String, area: Option<BridgeReleaseArea>| {
            let checked = area.as_ref() == chosen;
            let write = write.clone();
            MenuEntry::Item(
                GpuiMenuItem::new(title, move |window, cx| {
                    write(BridgePressingFactEdit::Area { area: area.clone() }, window, cx)
                })
                .checked(checked),
            )
        };
        let sorted = |areas: Vec<BridgeReleaseArea>| {
            let mut named: Vec<(String, BridgeReleaseArea)> =
                areas.into_iter().map(|area| (area.text(strings), area)).collect();
            named.sort_by(|left, right| strings.compare_names(&left.0, &right.0));
            named.into_iter().map(|(name, area)| line(name, Some(area)))
        };
        let countries =
            bridge_country_codes().into_iter().map(|code| BridgeReleaseArea::Country { code });
        let regions =
            bridge_regions().into_iter().map(|region| BridgeReleaseArea::Region { region });
        let mut lines = vec![line(EMPTY_MARK.into(), None)];
        lines
            .push(MenuEntry::Heading(text!(strings, Localizable, "Countries").into_owned().into()));
        lines.extend(sorted(countries.collect()));
        lines.push(MenuEntry::Heading(text!(strings, Localizable, "Regions").into_owned().into()));
        lines.extend(sorted(regions.collect()));
        lines
    }
}
