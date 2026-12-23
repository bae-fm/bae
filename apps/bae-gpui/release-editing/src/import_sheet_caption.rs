//! A CUE sheet's caption: the side or disc the sheet is on, CUE, the sheet's name as a button
//! that opens it in the viewer, then the audio its FILE lines are bound to.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::BridgeText,
    strings::Strings,
    text,
    theme::{
        AppearanceColor, GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
    },
    BridgeSheetBound, BridgeSheetGroup, BridgeSheetLines,
    BridgeSheetReferenceOptions,
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control},
    shot_elements::{shot_button, shot_text, Role as ShotRole, Semantics},
    GpuiDivider, MenuKind, MenuLines, MenuOpener, MenuPlacement, MenuRequest, Presentations,
};
use bae_gpui_components::{line_width, GpuiSheetPlaceMenu, LineCut};
use gpui::{
    div, prelude::FluentBuilder, px, App, Div, ElementId, Entity, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::{
    import_mapping_actions::SheetCaptionActions,
    import_sheet_binding_menu::{line_choices, line_submenus, BindLine},
};

#[derive(IntoElement)]
pub struct GpuiImportSheetCaption {
    pub sheet: BridgeSheetGroup,
    pub actions: SheetCaptionActions,
    pub stack: Entity<Presentations>,
    pub strings: Entity<Strings>,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiImportSheetCaption {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { sheet, actions, stack, strings, theme } = self;
        let id = |part: &str| {
            ElementId::from(SharedString::from(format!("sheet-{part}-{}", sheet.sheet_id)))
        };
        let direction = stack.read(cx).direction(cx);
        let place = {
            let (place, sheet_id) = (actions.place.clone(), sheet.sheet_id.clone());
            GpuiSheetPlaceMenu {
                id: id("place"),
                choices: sheet.side_choices.clone(),
                assigned: sheet.assigned.clone(),
                assign: Rc::new(move |to, window, cx| place(sheet_id.clone(), to, window, cx)),
                stack: stack.clone(),
                strings: strings.clone(),
                theme,
            }
        };
        let name = {
            let (open, name, file) =
                (actions.open.clone(), sheet.name.clone(), sheet.sheet_id.clone());
            sheet_name(id("name"), sheet.name.clone(), theme, window, cx, move |window, cx| {
                open(name.clone(), file.clone(), window, cx)
            })
        };
        let bind: BindLine = {
            let (bind, sheet_id) = (actions.bind.clone(), sheet.sheet_id.clone());
            Rc::new(move |line, file, window, cx| bind(sheet_id.clone(), line, file, window, cx))
        };
        // A format name, so it is not translated.
        let format = GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .flex_none()
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(shot_text("CUE", cx));
        // The arrow points from the sheet to its audio, so it turns round where the row reads
        // right to left.
        let arrow = GpuiThemeTextStyle::BODY
            .styled_div(true)
            .flex_none()
            .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
            // It joins the two for the eye, and a screen reader skips it.
            .child(if direction.is_rtl() { "\u{2190}" } else { "\u{2192}" });
        let audio = SheetAudio { id: id("audio"), stack: stack.clone(), strings, theme };
        let bound = match &sheet.bound_audio {
            // Where no line is left to bind either, the caption says what the sheet describes.
            BridgeSheetLines::None => matches!(sheet.unbound_references, BridgeSheetLines::None)
                .then(|| audio.words(&sheet.bound, window, cx).into_any_element()),
            BridgeSheetLines::One { reference } => {
                let entries = audio.one_line(reference.clone(), bind.clone());
                Some(audio.bound(&sheet.bound, entries, window, cx))
            }
            BridgeSheetLines::Several { references } => {
                let entries = audio.several_lines(references.clone(), bind.clone());
                Some(audio.bound(&sheet.bound, entries, window, cx))
            }
        };
        let unbound_entries = match &sheet.unbound_references {
            BridgeSheetLines::None => None,
            BridgeSheetLines::One { reference } => Some(audio.one_line(reference.clone(), bind)),
            BridgeSheetLines::Several { references } => {
                Some(audio.several_lines(references.clone(), bind))
            }
        };
        let unbound =
            unbound_entries.map(|entries| audio.unbound(id("unbound"), entries, window, cx));
        let row = direction
            .row(div())
            .items_center()
            .gap(ThemeSpace::RELATED)
            .py(ThemeSpace::RELATED)
            .min_w_0()
            .child(place)
            .child(format)
            .child(name)
            .child(arrow)
            .children(bound)
            .children(unbound);
        div()
            .flex()
            .flex_col()
            .w_full()
            .child(GpuiDivider::horizontal().element(theme, window))
            .child(row)
    }
}

/// The sheet's name, which opens it in the viewer. A long name and a long audio name share a
/// narrow caption's room.
fn sheet_name(
    id: ElementId,
    name: String,
    theme: GpuiTheme,
    window: &mut Window,
    cx: &mut App,
    open: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let focus = window.use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle());
    let control = Control::new(id, name.clone(), focus.read(cx));
    let share = shares_room(&name.clone().into(), window);
    let words = cut_words(name.into(), LineCut::FileName, theme, GpuiThemeColor::TEXT_PRIMARY, cx)
        .hover(|style| style.underline());
    let view = control.element(words, Role::Button, theme);
    share.child(control.pressed_button(view, false, open, cx))
}

/// The room of one of a caption's two names: an equal share of what the row has, up to the
/// name's own width, so that a narrow caption cuts both and a wide one neither.
fn shares_room(words: &SharedString, window: &Window) -> Div {
    div().flex().flex_grow(1.).flex_basis(px(0.)).min_w_0().max_w(line_width(
        words.clone(),
        GpuiThemeTextStyle::MONO,
        window,
    ))
}

/// Monospace words on one line, cut where `cut` says when they run out of room.
fn cut_words(
    words: SharedString,
    cut: LineCut,
    theme: GpuiTheme,
    color: AppearanceColor,
    cx: &App,
) -> Div {
    GpuiThemeTextStyle::MONO
        .styled_div(true)
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_overflow(cut.overflow())
        .text_color(theme.color(color))
        .child(shot_text(words, cx))
}

/// The audio end of a caption: what the sheet's FILE lines play, and the menus that bind them.
struct SheetAudio {
    id: ElementId,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: GpuiTheme,
}

impl SheetAudio {
    /// What the sheet describes, where no line plays audio.
    fn words(&self, bound: &BridgeSheetBound, window: &Window, cx: &App) -> impl IntoElement {
        let words: SharedString = bound.text(self.strings.read(cx)).into();
        let text = cut_words(
            words.clone(),
            line_cut(bound),
            self.theme,
            GpuiThemeColor::TEXT_SECONDARY,
            cx,
        )
        .id(self.id.clone())
        .tooltip(help_tip(words.clone(), self.theme));
        shares_room(&words, window).child(text)
    }

    /// The summary as a menu for changing what the lines that play audio play.
    fn bound(
        &self,
        bound: &BridgeSheetBound,
        entries: MenuLines,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::AnyElement {
        let value: SharedString = bound.text(self.strings.read(cx)).into();
        let words = cut_words(
            value.clone(),
            line_cut(bound),
            self.theme,
            GpuiThemeColor::TEXT_SECONDARY,
            cx,
        );
        let room = shares_room(&value, window);
        room.child(self.menu_button(self.id.clone(), words, value, entries, window, cx))
            .into_any_element()
    }

    /// The pop-up that binds the lines that play no audio.
    fn unbound(
        &self,
        id: ElementId,
        entries: MenuLines,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::AnyElement {
        let value: SharedString =
            text!(self.strings.read(cx), Core, "ui.import.sheet.choose_audio").into_owned().into();
        let words =
            cut_words(value.clone(), LineCut::Prose, self.theme, GpuiThemeColor::WARNING, cx)
                .flex_none();
        self.menu_button(id, words, value, entries, window, cx)
    }

    fn one_line(&self, reference: BridgeSheetReferenceOptions, bind: BindLine) -> MenuLines {
        let strings = self.strings.clone();
        Rc::new(move |cx| line_choices(&reference, &bind, strings.read(cx)))
    }

    fn several_lines(
        &self,
        references: Vec<BridgeSheetReferenceOptions>,
        bind: BindLine,
    ) -> MenuLines {
        let strings = self.strings.clone();
        Rc::new(move |cx| line_submenus(&references, &bind, strings.read(cx)))
    }

    /// A button that shows `words` and opens `entries`, named *Audio file*.
    fn menu_button(
        &self,
        id: ElementId,
        words: Div,
        value: SharedString,
        entries: MenuLines,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::AnyElement {
        let focus = window.use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle());
        let label = text!(self.strings.read(cx), Localizable, "Audio file").into_owned();
        let control = Control::new(id, label, focus.read(cx));
        let opener = MenuOpener::of(&control.id, &self.stack, window, cx);
        let expanded = opener.is_open(cx);
        let hover = self.theme.color(GpuiThemeColor::HOVER);
        let face = div().flex().min_w_0().rounded(ThemeRadius::CHIP).child(words);
        let view = control
            .element(face, Role::ComboBox, self.theme)
            .hover(move |style| style.bg(hover))
            .when(expanded, |view| view.bg(hover))
            .tooltip(help_tip(value.clone(), self.theme))
            .aria_value(value.clone())
            .aria_expanded(expanded);
        let mut semantics = Semantics::new(ShotRole::Popup, "combobox");
        semantics.label = Some(control.label.to_string());
        semantics.value = Some(value.to_string());
        let record = opener.anchor().record();
        let button = control.action(view, false, move |window, cx| {
            let lines = entries(cx);
            opener.open(
                |button, _| MenuRequest {
                    entries: lines,
                    kind: MenuKind::Menu,
                    placement: MenuPlacement::Below(button),
                    highlighted: None,
                },
                window,
                cx,
            );
        });
        div()
            .relative()
            .flex()
            .min_w_0()
            .child(shot_button(button.menu(true), semantics, &control.focus, cx))
            .child(record)
            .into_any_element()
    }
}

/// A container's name is cut in the middle, like a file name, and every other description at the
/// end.
fn line_cut(bound: &BridgeSheetBound) -> LineCut {
    match bound {
        BridgeSheetBound::Describes { .. } => LineCut::FileName,
        BridgeSheetBound::DescribesFiles { .. }
        | BridgeSheetBound::DescribesNothing
        | BridgeSheetBound::Unresolved { .. }
        | BridgeSheetBound::RefusedCodec { .. }
        | BridgeSheetBound::RefusedTiming => LineCut::Prose,
    }
}
