//! A CUE sheet's caption: the side or disc the sheet is on, CUE, the sheet's name as a button
//! that opens it in the viewer, then the audio its FILE lines are bound to.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::BridgeText,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeOpacity, ThemeRadius, ThemeSpace},
    BridgeSheetBound, BridgeSheetGroup, BridgeSheetLines,
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control, OnReturn},
    focus::kept_focus,
    line_width,
    shot_elements::shown_text,
    GpuiDivider, MenuLines, Presentations,
};
use bae_gpui_components::{cut_words, GpuiMenuPopUp, GpuiSheetPlaceMenu, LineCut};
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
    /// Off while the release takes no change, when its name and menus take no press.
    pub enabled: bool,
}

impl RenderOnce for GpuiImportSheetCaption {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { sheet, actions, stack, strings, theme, enabled } = self;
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
                enabled,
            }
        };
        let name = {
            let (open, name, file) =
                (actions.open.clone(), sheet.name.clone(), sheet.sheet_id.clone());
            let control = SheetName { id: id("name"), theme, enabled };
            sheet_name(control, sheet.name.clone(), window, cx, move |window, cx| {
                open(name.clone(), file.clone(), window, cx)
            })
        };
        let bind: BindLine = {
            let (bind, sheet_id) = (actions.bind.clone(), sheet.sheet_id.clone());
            Rc::new(move |line, file, window, cx| bind(sheet_id.clone(), line, file, window, cx))
        };
        let cue = text!(strings.read(cx), Core, "core.audio.layout.cue").into_owned();
        let format = GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .flex_none()
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(shown_text(cue, cx));
        // The arrow points from the sheet to its audio, so it turns round where the row reads
        // right to left.
        let arrow = GpuiThemeTextStyle::BODY
            .styled_div(true)
            .flex_none()
            .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
            // It joins the two for the eye, and a screen reader skips it.
            .child(if direction.is_rtl() { "\u{2190}" } else { "\u{2192}" });
        let audio = SheetAudio { id: id("audio"), stack: stack.clone(), strings, theme, enabled };
        let bound = match audio.entries(&sheet.bound_audio, bind.clone()) {
            Some(entries) => Some(audio.bound(&sheet.bound, entries, window, cx)),
            // Where no line is left to bind either, the caption says what the sheet describes.
            None => matches!(sheet.unbound_references, BridgeSheetLines::None)
                .then(|| audio.words(&sheet.bound, window, cx).into_any_element()),
        };
        let unbound = audio
            .entries(&sheet.unbound_references, bind)
            .map(|entries| audio.unbound(id("unbound"), entries, cx));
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

/// How the sheet's name button is drawn.
struct SheetName {
    id: ElementId,
    theme: GpuiTheme,
    enabled: bool,
}

/// The sheet's name, which opens it in the viewer. A long name and a long audio name share a
/// narrow caption's room.
fn sheet_name(
    SheetName { id, theme, enabled }: SheetName,
    name: String,
    window: &mut Window,
    cx: &mut App,
    open: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let focus = kept_focus(id.clone(), window, cx);
    let control = Control::new(id, name.clone(), &focus).enabled(enabled);
    let share = shares_room(&name.clone().into(), window);
    let words = cut_words(name.into(), LineCut::FileName, theme, GpuiThemeColor::TEXT_PRIMARY, cx)
        .hover(|style| style.underline());
    let view = control
        .element(words, Role::Button, theme)
        .when(!enabled, |view| view.opacity(ThemeOpacity::OFF));
    share.child(control.pressed_button(view, OnReturn::PassOn, open, cx))
}

/// The room of one of a caption's two names: an equal share of what the row has, up to the
/// name's own width, so that a narrow caption cuts both and a wide one neither.
fn shares_room(words: &SharedString, window: &Window) -> Div {
    let style = GpuiThemeTextStyle::MONO;
    let width = line_width(words.clone(), style.font(), style.size, window);
    div().flex().flex_grow(1.).flex_basis(px(0.)).min_w_0().max_w(width)
}

/// The audio end of a caption: what the sheet's FILE lines play, and the menus that bind them.
struct SheetAudio {
    id: ElementId,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: GpuiTheme,
    enabled: bool,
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
        window: &Window,
        cx: &App,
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
        room.child(self.menu_button(self.id.clone(), words, value, entries, cx)).into_any_element()
    }

    /// The pop-up that binds the lines that play no audio.
    fn unbound(&self, id: ElementId, entries: MenuLines, cx: &App) -> gpui::AnyElement {
        let value: SharedString =
            text!(self.strings.read(cx), Core, "ui.import.sheet.choose_audio").into_owned().into();
        let words =
            cut_words(value.clone(), LineCut::Prose, self.theme, GpuiThemeColor::WARNING, cx)
                .flex_none();
        self.menu_button(id, words, value, entries, cx).into_any_element()
    }

    /// The menu that binds `lines`: one line's choices, or a submenu for each of several.
    fn entries(&self, lines: &BridgeSheetLines, bind: BindLine) -> Option<MenuLines> {
        let strings = self.strings.clone();
        match lines {
            BridgeSheetLines::None => None,
            BridgeSheetLines::One { reference } => {
                let reference = reference.clone();
                Some(Rc::new(move |cx| line_choices(&reference, &bind, strings.read(cx))))
            }
            BridgeSheetLines::Several { references } => {
                let references = references.clone();
                Some(Rc::new(move |cx| line_submenus(&references, &bind, strings.read(cx))))
            }
        }
    }

    /// A button that shows `words` and opens `entries`, named *Audio file*.
    fn menu_button(
        &self,
        id: ElementId,
        words: Div,
        value: SharedString,
        entries: MenuLines,
        cx: &App,
    ) -> GpuiMenuPopUp {
        let label = text!(self.strings.read(cx), Localizable, "Audio file").into_owned();
        GpuiMenuPopUp {
            id,
            label: label.into(),
            value: value.clone(),
            help: value,
            face: div().flex().min_w_0().rounded(ThemeRadius::CHIP).child(words),
            lit: self.theme.color(GpuiThemeColor::HOVER),
            entries,
            stack: self.stack.clone(),
            theme: self.theme,
            enabled: self.enabled,
        }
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
