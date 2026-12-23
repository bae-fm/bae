use bae_gpui_album_grid::{GpuiLibraryHeading, GpuiLibraryViewTitle};
use bae_gpui_bae_kit::text;
use bae_gpui_bae_kit_views::control::Control;
use bae_gpui_components::GpuiBackButton;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, ParentElement, Styled, Window};

use crate::scenes::{component, preview, preview_slot, ComponentDraw};

#[derive(Clone, Copy)]
enum Row {
    Top,
    Scrolled,
    Controls,
    BackBesideAList,
    BackAlone,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.library-heading.top", |window, cx| draw(Row::Top, window, cx)),
    component("gpui.component.library-heading.scrolled", |window, cx| {
        draw(Row::Scrolled, window, cx)
    }),
    component("gpui.component.library-heading.controls", |window, cx| {
        draw(Row::Controls, window, cx)
    }),
    component("gpui.component.library-heading.back-beside-a-list", |window, cx| {
        draw(Row::BackBesideAList, window, cx)
    }),
    component("gpui.component.library-heading.back-alone", |window, cx| {
        draw(Row::BackAlone, window, cx)
    }),
];

fn draw(row: Row, _: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let strings = look.strings();
    let back = match row {
        Row::BackBesideAList => Some("Artists"),
        Row::BackAlone => Some("Low Tide Hours"),
        Row::Top | Row::Scrolled | Row::Controls => None,
    }
    .map(|to| {
        GpuiBackButton::element(
            "back",
            Some(to),
            &cx.focus_handle(),
            theme,
            &strings,
            |_, _| {},
            cx,
        )
    });
    let name = match row {
        Row::BackBesideAList => Some(text!(&strings, Localizable, "Artists")),
        Row::BackAlone => None,
        Row::Top | Row::Scrolled | Row::Controls => Some(text!(&strings, Localizable, "Albums")),
    };
    let title = name.map(|name| GpuiLibraryViewTitle {
        control: Control::new("library-view", name, &cx.focus_handle()),
        menu_open: false,
        open_menu: Box::new(|_, _| {}),
    });
    let controls = matches!(row, Row::Controls).then(|| preview_slot("Group and sort", cx));
    preview(
        div().w_full().child(
            GpuiLibraryHeading {
                back,
                title,
                controls,
                collapse: if matches!(row, Row::Top) { 0. } else { 1. },
                theme,
            }
            .element(cx),
        ),
    )
}
