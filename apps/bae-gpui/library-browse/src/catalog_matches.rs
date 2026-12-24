//! The artists a catalog's search found, for the person to pick the one to link.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::CatalogSaysLine,
    strings::Strings,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    BridgeCatalogArtistMatch,
};
use bae_gpui_bae_kit_views::{
    control::Control,
    focus::kept_focus,
    shot_elements::{shot_selected, shot_text},
    spoken_row_name,
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, ElementId, Entity, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

/// Picks the match with a record id.
pub type PickMatch = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// Each match as its name over what the catalog says of it, with the catalog's id at the end.
/// The picked one is filled with the accent.
#[derive(IntoElement)]
pub struct GpuiCatalogMatches {
    pub matches: Vec<BridgeCatalogArtistMatch>,
    /// The record id of the picked match.
    pub selected: Option<String>,
    pub pick: PickMatch,
    pub strings: Entity<Strings>,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiCatalogMatches {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { matches, selected, pick, strings, theme } = self;
        let rows: Vec<_> = matches
            .into_iter()
            .map(|found| {
                let selected = selected.as_deref() == Some(&found.record_id);
                row(found, selected, pick.clone(), &strings, theme, window, cx)
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .mt(ThemeSpace::FIELD_INSET)
            .mb(ThemeSpace::INLINE)
            .children(rows)
    }
}

fn row(
    found: BridgeCatalogArtistMatch,
    selected: bool,
    pick: PickMatch,
    strings: &Entity<Strings>,
    theme: GpuiTheme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let ink = |plain, filled| theme.color(if selected { filled } else { plain });
    let name_ink = ink(GpuiThemeColor::TEXT_PRIMARY, GpuiThemeColor::ON_FILL);
    let says_ink = ink(GpuiThemeColor::TEXT_SECONDARY, GpuiThemeColor::ON_FILL_SECONDARY);
    let id_ink = ink(GpuiThemeColor::TEXT_TERTIARY, GpuiThemeColor::ON_FILL_SECONDARY);
    let name: SharedString = found.name.clone().into();
    let says: Option<SharedString> = found.says.line(strings.read(cx)).map(Into::into);
    let record_id: SharedString = found.record_id.clone().into();
    let spoken = spoken_row_name([Some(&name), says.as_ref(), Some(&record_id)], strings.read(cx));
    let id = ElementId::Name(format!("catalog-match-{record_id}").into());
    let view = GpuiThemeTextStyle::DETAIL
        .styled_div(true)
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(ThemeSpace::RELATED)
        .px(ThemeSpace::FIELD_INSET)
        .py(ThemeSpace::RELATED)
        .rounded(ThemeRadius::CONTROL)
        .when(selected, |row| row.bg(theme.accent_colors().selection))
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .gap(ThemeSpace::LINE)
                .child(
                    div()
                        .font_weight(GpuiThemeTextStyle::ROW_TITLE.weight)
                        .text_color(name_ink)
                        .child(shot_text(name, cx)),
                )
                .children(says.map(|says| div().text_color(says_ink).child(shot_text(says, cx)))),
        )
        .child(
            // GPUI rounds a text's box up to a whole point, so the id ends its glyphs at the
            // box's end, which is the row's trailing edge.
            div().flex_none().text_right().text_color(id_ink).child(shot_text(record_id, cx)),
        );
    let focus = kept_focus(id.clone(), window, cx);
    let control = Control::new(id, spoken, &focus);
    let mut view = control.element(view, Role::Button, theme);
    if selected {
        view = view.aria_selected(true);
    }
    let record_id = found.record_id;
    let button =
        control.pressed_button(view, false, move |window, cx| pick(&record_id, window, cx), cx);
    if selected {
        shot_selected(button, cx)
    } else {
        button
    }
}
