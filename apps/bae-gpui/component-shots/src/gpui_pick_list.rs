use std::rc::Rc;

use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiThemeIcon, GpuiWindowTheme, ThemeRadius, ThemeSize, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shown_text, ButtonAction, GpuiItem, GpuiPopover, PopoverArrow,
};
use bae_gpui_components::{
    Artwork, ArtworkMask, GpuiIconButton, GpuiPickList, GpuiPlaceholderLine, GpuiSearchSection,
    IconButtonLook, PickListContent,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, px, size, AnyElement, App, AppContext, Focusable, InteractiveElement, IntoElement,
    ParentElement, Styled, Window,
};

use crate::scenes::{board_picture, component, preview, ComponentDraw};

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    PickedAndSearch,
    Focused,
    Suggested,
    Searching,
    LoadingAndANote,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.pick-list.picked-and-search", |w, cx| {
        draw(State::PickedAndSearch, w, cx)
    }),
    component("gpui.component.pick-list.focused", |w, cx| draw(State::Focused, w, cx)),
    component("gpui.component.pick-list.suggested", |w, cx| draw(State::Suggested, w, cx)),
    component("gpui.component.pick-list.searching", |w, cx| draw(State::Searching, w, cx)),
    component("gpui.component.pick-list.loading-and-a-note", |w, cx| {
        draw(State::LoadingAndANote, w, cx)
    }),
];

/// What a row of the preview's list ends in.
#[derive(Clone, Copy)]
enum Trail {
    Remove,
    Pick,
}

fn draw(state: State, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::theme();
    let searched = matches!(state, State::Searching | State::LoadingAndANote);
    let list = window.use_keyed_state("pick-list", cx, |window, cx| {
        let list = GpuiPickList::new(
            "Find a thing, or type a new name".into(),
            "Thing".into(),
            |_, _| (),
            cx.new(|_| BaeShotLook::strings()),
            GpuiWindowTheme::fixed(theme, cx),
            window,
            cx,
        );
        list.found.reset(if searched { 2 } else { 0 });
        list.query.update(cx, |editor, cx| {
            editor.freeze_caret();
            if state == State::Focused {
                editor.focus_handle(cx).focus(window, cx);
            }
            if searched {
                editor.set_text("Mara".to_owned(), window, cx);
            }
        });
        Rc::new(list)
    });
    let list = list.read(cx).clone();

    let picked = vec![row("picked", "Mara Quill", true, Trail::Remove, window, cx)];
    let suggested = if state == State::Suggested {
        vec![
            GpuiSearchSection("Suggested".into()).element(theme, cx).into_any_element(),
            row("suggested", "Mara Quill", true, Trail::Pick, window, cx),
            row("suggested-unpictured", "Mara Quill", false, Trail::Pick, window, cx),
        ]
    } else {
        Vec::new()
    };
    let content = PickListContent {
        picked,
        suggested,
        found_row: Box::new(move |index, window, cx| match (state, index) {
            (State::LoadingAndANote, 1) => loading_row(),
            (_, 0) => row("found", "Mara Quill", true, Trail::Pick, window, cx),
            _ => row("found-second", "Mara Quill Quartet", true, Trail::Pick, window, cx),
        }),
        found_in_view: Rc::new(|_, _| ()),
        note: (state == State::LoadingAndANote).then(|| "bae cannot reach Discogs.".into()),
        add: searched.then(|| "Add Mara as a new one".into()),
    };
    let popover = GpuiPopover {
        theme,
        width: GpuiPickList::WIDTH,
        flush: true,
        arrow: PopoverArrow::Middle,
        content: list.element(content, &BaeShotLook::strings(), theme, cx).into_any_element(),
    };
    // The preview's control is 22 high, and the dropdown hangs from the middle of its bottom.
    preview(
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .pt(px(22.) + ThemeSpace::RELATED)
            .child(popover),
    )
}

fn row(
    id: &'static str,
    title: &'static str,
    pictured: bool,
    trail: Trail,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = BaeShotLook::theme();
    let artwork = Artwork {
        mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
        ..Artwork::square(ThemeSize::LEAD, theme)
    };
    let image = pictured.then(|| board_picture(title, artwork.side, window, cx));
    let (verb, icon, icon_size, look) = match trail {
        Trail::Remove => (
            "Remove",
            "close.svg",
            GpuiThemeIcon::BADGE,
            IconButtonLook::Hover { active: false, faint: false },
        ),
        Trail::Pick => (
            "Pick",
            TextDirection::LeftToRight.forward_symbol(),
            GpuiThemeIcon::SMALL,
            IconButtonLook::Hover { active: false, faint: true },
        ),
    };
    let button = GpuiIconButton {
        control: Control::new((id, 0usize), format!("{verb} {title}"), &cx.focus_handle()),
        icon,
        icon_size,
        help: None,
        value: None,
        look,
        theme,
    }
    .element(ButtonAction::Press, |_, _| (), cx);
    let title =
        div().flex().items_center().min_h(ThemeSize::HIT_TARGET).child(shown_text(title, cx));
    let item = GpuiItem {
        lead: Some(artwork.face(image, None, cx).into_any_element()),
        trail: Some(button),
        center_lead: true,
        center_trail: true,
        ..GpuiItem::new(title.into_any_element())
    };
    div()
        .id(id)
        .px(ThemeSpace::RELATED)
        .py(ThemeSpace::COMPACT)
        .child(item.element(theme))
        .into_any_element()
}

fn loading_row() -> AnyElement {
    let theme = BaeShotLook::theme();
    let line = |width: f32, height: f32, radius| {
        GpuiPlaceholderLine { size: size(px(width), px(height)), radius }.element(theme)
    };
    let title = div().flex().items_center().min_h(ThemeSize::HIT_TARGET).child(line(
        140.,
        11.,
        ThemeRadius::BAR,
    ));
    let item = GpuiItem {
        lead: Some(line(16., 16., ThemeRadius::ARTWORK).into_any_element()),
        center_lead: true,
        ..GpuiItem::new(title.into_any_element())
    };
    div()
        .px(ThemeSpace::RELATED)
        .py(ThemeSpace::COMPACT)
        .child(item.element(theme))
        .into_any_element()
}
