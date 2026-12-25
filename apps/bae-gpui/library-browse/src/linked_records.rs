//! The catalog records a person is linked to, in the person editor.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::SourceNamed,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
    },
    BridgeLinkedRecord, BridgeLookupCatalog,
};
use bae_gpui_bae_kit_views::{control::symbol, shot_elements::shown_text};
use bae_gpui_components::{GpuiActionText, LinkControl};
use gpui::{
    div, px, App, ElementId, Entity, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window,
};

/// Opens a linked record's catalog page.
pub type OpenLinkedRecord = Rc<dyn Fn(&BridgeLinkedRecord, &mut Window, &mut App)>;

/// Starts linking the person to a record of a catalog.
pub type LinkCatalog = Rc<dyn Fn(BridgeLookupCatalog, &mut Window, &mut App)>;

/// A chip for each record the person is linked to, with its catalog's name and id, which opens
/// the record's catalog page, *Link <catalog>…* for each catalog without one, and a line that
/// says where a wrong link comes from.
#[derive(IntoElement)]
pub struct GpuiLinkedRecords {
    pub linked: Vec<BridgeLinkedRecord>,
    pub unlinked: Vec<BridgeLookupCatalog>,
    pub open: OpenLinkedRecord,
    pub link: LinkCatalog,
    pub strings: Entity<Strings>,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiLinkedRecords {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let quiet = theme.color(GpuiThemeColor::TEXT_TERTIARY);
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let note: SharedString = text!(
            strings,
            Localizable,
            "A wrong link comes from a release’s credit, to be fixed on Discogs or MusicBrainz."
        )
        .into_owned()
        .into();
        let unlinked: Vec<(BridgeLookupCatalog, SharedString, SharedString)> = self
            .unlinked
            .into_iter()
            .map(|catalog| {
                let name = catalog.name(strings);
                let words = text!(strings, Localizable, "Link %@…", name).into_owned().into();
                (catalog, name.into_owned().into(), words)
            })
            .collect();
        let linked: Vec<(BridgeLinkedRecord, SharedString)> = self
            .linked
            .into_iter()
            .map(|record| {
                let name = record.catalog.name(strings).into_owned().into();
                (record, name)
            })
            .collect();
        let mut row = div().flex().flex_wrap().items_center().gap(ThemeSpace::RELATED);
        for (record, name) in linked {
            let chip = div().flex().items_center().gap(ThemeSpace::COMPACT);
            let view = direction
                .pad(chip, ThemeSpace::FIELD_INSET, ThemeSpace::RELATED)
                .py(ThemeSpace::COMPACT)
                .rounded(ThemeRadius::CHIP)
                .bg(theme.surfaces().well)
                .child(
                    div()
                        .font_weight(GpuiThemeTextStyle::ROW_TITLE.weight)
                        .child(shown_text(name.clone(), cx)),
                )
                .child(div().text_color(quiet).child(shown_text(record.record_id.clone(), cx)))
                .child(symbol("north_east.svg", GpuiThemeIcon::CHIP.symbol_size(), quiet));
            let open = self.open.clone();
            let chip = LinkControl {
                id: ElementId::Name(format!("person-linked-{name}").into()),
                name: format!("{name} {}", record.record_id).into(),
                help: None,
                view,
                theme,
                open: Rc::new(move |window, cx| open(&record, window, cx)),
            };
            row = row.child(chip.element(window, cx));
        }
        for (catalog, name, words) in unlinked {
            let link = self.link.clone();
            let place = direction.margin(div(), ThemeSpace::INLINE, px(0.));
            row = row.child(place.child(GpuiActionText {
                id: ElementId::Name(format!("person-link-{name}").into()),
                text: words,
                theme,
                act: Rc::new(move |window, cx| link(catalog, window, cx)),
            }));
        }
        GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(row)
            .child(div().text_color(quiet).child(shown_text(note, cx)))
    }
}
