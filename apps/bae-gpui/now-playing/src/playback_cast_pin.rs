//! The sheet for an AirPlay receiver's code.

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_airplay_code_digits, bridge_airplay_code_fits,
    bridge_words::AirPlayCodeWords,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeAirPlayCode, BridgeAirPlayCodeRequest,
};
use bae_gpui_bae_kit_services::{cast_start::Attempt, CastStart};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, EntitySheet, GpuiButton,
    GpuiSpinner, Presentations, WindowAction,
};
use bae_gpui_components::{
    FieldNote, GpuiPinField, GpuiSheet, GpuiSheetFooter, GpuiTextField, SheetHeading, SheetLayout,
};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Entity, FocusHandle, Focusable, IntoElement,
    ParentElement, SharedString, Styled, Window,
};

/// What the code sheet takes from its window.
pub struct CastPinParts {
    start: Entity<CastStart>,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
}

impl CastPinParts {
    pub fn new(
        start: Entity<CastStart>,
        stack: Entity<Presentations>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
    ) -> Self {
        Self { start, stack, theme, strings }
    }
}

/// Shows over its window the sheet that asks for the PIN or password an AirPlay receiver wants
/// while a cast to it connects, for as long as core asks.
pub struct GpuiPlaybackCastPin {
    parts: CastPinParts,
    open: Option<OpenSheet>,
}

struct OpenSheet {
    /// The cast that asks and the kind of code it asks for: a sheet stays open between a wrong
    /// code and the next, and a cast that asks for a PIN and then a password gets a sheet for each,
    /// since each has its own field.
    asking: (Attempt, BridgeAirPlayCode),
    presented: EntitySheet,
    sheet: Entity<CodeSheet>,
}

impl GpuiPlaybackCastPin {
    pub fn new(parts: CastPinParts, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_in(&parts.start, window, |pin, _, window, cx| pin.follow(window, cx)).detach();
        let mut pin = Self { parts, open: None };
        pin.follow(window, cx);
        pin
    }

    /// Show what core asks now: open, change or close the sheet.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let asked = self
            .parts
            .start
            .read(cx)
            .code_sheet()
            .map(|sheet| (sheet.id, sheet.receiver.name.clone(), sheet.request, sheet.pairing));
        let asking = asked.as_ref().map(|(attempt, _, request, _)| (*attempt, request.code));
        if let Some(open) = self.open.take_if(|open| asking != Some(open.asking)) {
            open.presented.withdraw(window, cx);
        }
        let Some((attempt, receiver, request, pairing)) = asked else { return };
        match &self.open {
            Some(open) => {
                open.sheet.update(cx, |sheet, cx| sheet.ask(request, pairing, window, cx))
            }
            None => self.present(attempt, receiver, request, window, cx),
        }
    }

    fn present(
        &mut self,
        attempt: Attempt,
        receiver: String,
        request: BridgeAirPlayCodeRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let sheet = cx.new(|cx| CodeSheet::new(&self.parts, receiver, request, window, cx));
        let focus = sheet.read(cx).editor.focus_handle(cx);
        let presented = EntitySheet::open(
            &self.parts.stack,
            &sheet,
            focus,
            CodeSheet::face,
            CodeSheet::cancel,
            window,
            cx,
        );
        self.open = Some(OpenSheet { asking: (attempt, request.code), presented, sheet });
    }
}

/// The sheet for one kind of code a cast asks for: core's line under the title, the PIN's boxes or a password field, and core's
/// line under the field when the last code was wrong. Once the person presses Pair, the field and
/// Pair turn off and the sheet shows Pairing… until core asks again or the cast ends.
struct CodeSheet {
    start: Entity<CastStart>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    receiver: String,
    request: BridgeAirPlayCodeRequest,
    /// Whether the person's code is out.
    pairing: bool,
    /// What the person typed. A wrong code stays in the field, under core's line saying it was
    /// wrong.
    editor: Entity<TextEditor>,
    /// Whether the person changed the code since core last asked, which takes away core's line
    /// about the code it refused.
    edited: bool,
    cancel: FocusHandle,
    pair: FocusHandle,
}

impl CodeSheet {
    fn new(
        parts: &CastPinParts,
        receiver: String,
        request: BridgeAirPlayCodeRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let editor = code_editor(request, parts.theme.clone(), parts.strings.clone(), window, cx);
        cx.subscribe(&editor, |sheet, editor, event: &EditorEvent, cx| match event {
            EditorEvent::Edited { .. } => {
                sheet.edited = true;
                editor.update(cx, |editor, cx| editor.set_invalid(false, cx));
                cx.notify();
            }
            EditorEvent::Submitted | EditorEvent::Escaped | EditorEvent::Blurred => {}
        })
        .detach();
        Self {
            start: parts.start.clone(),
            theme: parts.theme.clone(),
            strings: parts.strings.clone(),
            receiver,
            request,
            pairing: false,
            editor,
            edited: false,
            cancel: cx.focus_handle(),
            pair: cx.focus_handle(),
        }
    }

    /// Take what core asks now, which turns the field off while a code is out.
    fn ask(
        &mut self,
        request: BridgeAirPlayCodeRequest,
        pairing: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let turned = self.pairing != pairing;
        self.request = request;
        self.pairing = pairing;
        if turned {
            self.edited = false;
            let refused = self.field_line(self.strings.read(cx)).is_some();
            self.editor.update(cx, |editor, cx| {
                editor.set_enabled(!pairing, window, cx);
                editor.set_invalid(refused, cx);
                // Core asks again once the code it was sent fails: the field takes the keyboard
                // back with that code selected, so typing replaces it.
                editor.focus_and_select(window, cx);
            });
            if pairing {
                // The field that is off has no keys, so Cancel takes them.
                window.focus(&self.cancel, cx);
            }
        }
        cx.notify();
    }

    /// Core's line about the code it refused, until the person edits it or sends another.
    fn field_line(&self, strings: &Strings) -> Option<SharedString> {
        if self.edited || self.pairing {
            return None;
        }
        self.request.localized_field_line(strings).map(|line| line.into_owned().into())
    }

    /// Whether the code in the field has the shape the receiver asks for and no code is out.
    fn can_pair(&self, cx: &App) -> bool {
        let code = self.editor.read(cx).text().to_owned();
        !self.pairing && bridge_airplay_code_fits(self.request.code, code)
    }

    /// Hand core the code in the field.
    fn pair(&mut self, cx: &mut Context<Self>) {
        if self.can_pair(cx) {
            let code = self.editor.read(cx).text().to_owned();
            self.start.update(cx, |start, cx| start.pair(code, cx));
        }
    }

    fn cancel(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.start.update(cx, CastStart::cancel_code);
    }

    fn face(
        &self,
        sheet: &Entity<Self>,
        cancel: &WindowAction,
        covered: bool,
        cx: &App,
    ) -> AnyElement {
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let line = self.field_line(strings);
        let field = match bridge_airplay_code_digits(self.request.code) {
            Some(_) => GpuiPinField { editor: self.editor.clone() }
                .element(line, theme, cx)
                .into_any_element(),
            None => GpuiTextField {
                label: Some(text!(strings, Localizable, "Password").into_owned().into()),
                editor: self.editor.clone(),
                note: line.map(FieldNote::Error),
            }
            .element(None, TextDirection::translated(strings), theme, cx),
        };
        let cancel = cancel.clone();
        let cancel =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "cast-pin-cancel",
                        text!(strings, Localizable, "Cancel").into_owned(),
                        &self.cancel,
                    ),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| cancel(window, cx),
                    cx,
                );
        let can_pair = self.can_pair(cx);
        let sheet = sheet.downgrade();
        let pair = GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
            .element(
                Control::new(
                    "cast-pin-pair",
                    text!(strings, Localizable, "Pair").into_owned(),
                    &self.pair,
                )
                .enabled(can_pair),
                theme,
                ButtonAction::Default,
                move |_, cx| {
                    // A released sheet has closed.
                    sheet.update_unless_released(cx, |sheet, cx| sheet.pair(cx));
                },
                cx,
            );
        let pairing = self
            .pairing
            .then(|| GpuiSpinner::new(text!(strings, Localizable, "Pairing…").into_owned(), theme));
        GpuiSheet {
            width: px(420.),
            layout: SheetLayout::Content(Some(SheetHeading {
                title: text!(strings, Localizable, "Pair with %@", self.receiver)
                    .into_owned()
                    .into(),
                message: Some(
                    self.request.localized_message(&self.receiver, strings).into_owned().into(),
                ),
            })),
            content: div()
                .flex()
                .flex_col()
                .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
                .child(field)
                .children(pairing)
                .into_any_element(),
            footer: Some(
                GpuiSheetFooter {
                    leading: Vec::new(),
                    trailing: vec![cancel.into_any_element(), pair.into_any_element()],
                }
                .into_any_element(),
            ),
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }
}

/// The field for the code `request` asks for: a box for each digit of a PIN, or a masked password.
fn code_editor(
    request: BridgeAirPlayCodeRequest,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<TextEditor> {
    if let Some(digits) = bridge_airplay_code_digits(request.code) {
        return GpuiPinField::new(
            "cast-code",
            String::new(),
            digits.into(),
            theme,
            &strings,
            window,
            cx,
        )
        .editor;
    }
    let options = EditorOptions {
        id: "cast-code".into(),
        label: text!(strings.read(cx), Localizable, "Password").into_owned().into(),
        placeholder: SharedString::default(),
        input: InputKind::Secret,
    };
    BoxedField::editor(options, String::new(), strings, theme, window, cx)
}
