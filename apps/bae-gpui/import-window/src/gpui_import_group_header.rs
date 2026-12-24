//! A folder group's header: its chevron and its folder's name, folding the group open or shut on
//! a press. The group's releases follow as rows of their own.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace},
    BridgeTriageGroup,
};
use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_bae_kit_views::{
    control::{symbol, Control},
    focus::kept_focus,
    shot_elements::shot_text,
    AnchorBounds, ContextMenu, GpuiMenuItem, MenuEntry, MenuLines,
};
use bae_gpui_components::LineCut;
use gpui::{
    div, AnyElement, App, ElementId, IntoElement, ParentElement, Role, SharedString,
    StatefulInteractiveElement, Styled, Window,
};

use crate::{ImportCandidateTableLayout, ImportListEntryActions, ImportListRowEnvironment};

pub struct GpuiImportGroupHeader {
    pub id: ElementId,
    pub group: BridgeTriageGroup,
    pub expanded: bool,
}

impl GpuiImportGroupHeader {
    pub fn element<H: ImageCore>(
        self,
        environment: &ImportListRowEnvironment<H>,
        actions: &ImportListEntryActions,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme: GpuiTheme = environment.theme.read(cx).theme();
        let Self { id, group, expanded } = self;
        let focus = kept_focus(id.clone(), window, cx);
        let anchor = window
            .use_keyed_state((id.clone(), "anchor"), cx, |_, _| AnchorBounds::default())
            .read(cx)
            .clone();
        let strings = environment.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let name: SharedString = group.name.clone().into();
        let chevron = GpuiThemeIcon::SMALL.symbol_size();
        let glyph = if expanded { "keyboard_arrow_down.svg" } else { direction.forward_symbol() };
        let line = direction
            .row(div())
            .size_full()
            .items_start()
            .gap(ThemeSpace::COMPACT)
            .px(ThemeSpace::GROUP)
            .pt(ThemeSpace::RELATED)
            .pb(ThemeSpace::INLINE)
            .child(div().flex().flex_none().justify_center().w(chevron).child(symbol(
                glyph,
                chevron,
                theme.color(GpuiThemeColor::TEXT_TERTIARY),
            )))
            .child(
                GpuiThemeTextStyle::STRONG
                    .styled_div(true)
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_overflow(LineCut::FileName.overflow())
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shot_text(name.clone(), cx)),
            )
            // Opaque, so that a header pinned over the rows below hides them.
            .bg(theme.surfaces().surface);
        let control = Control::new(id, name.clone(), &focus);
        let view = control
            .element(line.h(ImportCandidateTableLayout::header_row_height()), Role::Button, theme)
            .aria_expanded(expanded);
        let set_expanded = actions.set_group_expanded.clone();
        let folded = group.clone();
        let button = control.pressed_button(
            view,
            false,
            move |window, cx| set_expanded(&folded, !expanded, window, cx),
            cx,
        );
        // A header that names only a shared path component offers nothing.
        let menu = group.combinable.then(|| combine_entries(&group, actions, strings));
        match menu {
            Some(entries) => {
                let view = div().relative().w_full().child(button).child(anchor.record());
                ContextMenu { stack: environment.menus.clone(), focus, anchor, entries }
                    .attach(view)
                    .into_any_element()
            }
            None => div().w_full().child(button).into_any_element(),
        }
    }
}

fn combine_entries(
    group: &BridgeTriageGroup,
    actions: &ImportListEntryActions,
    strings: &Strings,
) -> MenuLines {
    let title = text!(strings, Localizable, "Combine as one release").into_owned();
    let (key, combine) = (group.key.clone(), actions.combine_folder.clone());
    Rc::new(move |_| {
        let (key, combine) = (key.clone(), combine.clone());
        vec![MenuEntry::Item(GpuiMenuItem::new(title.clone(), move |window, cx| {
            combine(&key, window, cx);
        }))]
    })
}
