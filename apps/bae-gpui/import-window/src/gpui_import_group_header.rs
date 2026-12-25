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
    control::{symbol, Control, OnReturn},
    focus::kept_focus,
    shot_elements::shown_text,
    AnchorBounds, ContextMenu, GpuiMenuItem, MenuEntry, MenuLines,
};
use bae_gpui_components::LineCut;
use gpui::{
    div, AnyElement, App, Div, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Role, SharedString, StatefulInteractiveElement, Styled, Window,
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
        let name: SharedString = self.group.name.clone().into();
        let line = self.line(theme, shown_text(name.clone(), cx), environment, cx);
        let focus = kept_focus(self.id.clone(), window, cx);
        let control = Control::new(self.id.clone(), name, &focus);
        let view = control.element(line, Role::Button, theme).aria_expanded(self.expanded);
        let press = self.fold(actions);
        let button = control.pressed_button(view, OnReturn::PassOn, press, cx);
        self.with_menu(div().w_full().child(button), focus, environment, actions, window, cx)
    }

    /// The header as it is drawn over its own row, which a screen reader hears already: it takes
    /// presses as the row does and says nothing.
    pub(crate) fn drawn_over_row<H: ImageCore>(
        self,
        environment: &ImportListRowEnvironment<H>,
        actions: &ImportListEntryActions,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme: GpuiTheme = environment.theme.read(cx).theme();
        let press = self.fold(actions);
        // The shots read the name from the row under this header, so this one records none.
        let name = SharedString::from(self.group.name.clone()).into_any_element();
        let line = self
            .line(theme, name, environment, cx)
            .id((self.id.clone(), "drawn-over"))
            .cursor_pointer()
            .on_click(move |_, window, cx| press(window, cx));
        // The row's own focus, so that its menu gives the keyboard back to the row.
        let focus = kept_focus(self.id.clone(), window, cx);
        self.with_menu(div().w_full().child(line), focus, environment, actions, window, cx)
    }

    fn line<H>(
        &self,
        theme: GpuiTheme,
        name: AnyElement,
        environment: &ImportListRowEnvironment<H>,
        cx: &App,
    ) -> Div {
        let direction = TextDirection::translated(environment.strings.read(cx));
        let chevron = GpuiThemeIcon::SMALL.symbol_size();
        let glyph =
            if self.expanded { "keyboard_arrow_down.svg" } else { direction.forward_symbol() };
        direction
            .row(div())
            .w_full()
            .h(ImportCandidateTableLayout::header_row_height())
            .items_center()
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
                    .child(name),
            )
            // Opaque, so that a header pinned over the rows below hides them.
            .bg(theme.surfaces().surface)
    }

    fn fold(&self, actions: &ImportListEntryActions) -> impl Fn(&mut Window, &mut App) + 'static {
        let set_expanded = actions.set_group_expanded.clone();
        let (group, expanded) = (self.group.clone(), self.expanded);
        move |window, cx| set_expanded(&group, !expanded, window, cx)
    }

    /// `view` with the header's menu. A header that names only a shared path component offers
    /// nothing.
    fn with_menu<H: ImageCore>(
        &self,
        view: Div,
        focus: FocusHandle,
        environment: &ImportListRowEnvironment<H>,
        actions: &ImportListEntryActions,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        if !self.group.combinable {
            return view.into_any_element();
        }
        let anchor = window
            .use_keyed_state((self.id.clone(), "anchor"), cx, |_, _| AnchorBounds::default())
            .read(cx)
            .clone();
        let entries = combine_entries(&self.group, actions, environment.strings.read(cx));
        let view = view.relative().child(anchor.record());
        ContextMenu { stack: environment.menus.clone(), focus, anchor, entries }
            .attach(view)
            .into_any_element()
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
