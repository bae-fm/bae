//! A sheet that edits one name, which renaming the library and renaming yourself share.

use std::{future::Future, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure, StatusTone},
    diagnostics::error_failed_call,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, ThemeSpace},
    BridgeError,
};
use bae_gpui_bae_kit_views::{
    control::Control, error_details_opener, ButtonAction, ButtonKind, EntitySheet, FailureNotice,
    GpuiButton, GpuiNotice, NoticeDetails, NoticeHeading, NoticeLook, NoticeOpening, WindowAction,
};
use bae_gpui_components::{
    FieldNote, GpuiSheet, GpuiSheetFooter, GpuiTextField, SheetHeading, SheetLayout,
};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use bae_gpui_services::ui_store;
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Entity, FocusHandle, Focusable, IntoElement,
    ParentElement, SharedString, Styled, Window,
};

use crate::settings_pane_parts::SettingsPaneParts;

/// What names one sheet's controls, what it says and what it writes.
#[derive(Clone, Copy)]
pub(crate) struct NameSheetKind {
    pub(crate) field_id: &'static str,
    pub(crate) cancel_id: &'static str,
    pub(crate) save_id: &'static str,
    pub(crate) failed_id: &'static str,
    /// The write's name in the log.
    pub(crate) operation: &'static str,
    /// The sheet's words, given the name it opened on.
    pub(crate) words: fn(&Strings, &str) -> NameSheetWords,
}

pub(crate) struct NameSheetWords {
    pub(crate) title: SharedString,
    pub(crate) field: SharedString,
    pub(crate) save: SharedString,
    /// What heads a failure and says what to do, or none for the failure's own line.
    pub(crate) failure: Option<(SharedString, SharedString)>,
}

/// The sheet's state. While the name saves, its field and buttons are off.
struct NameSheet<W> {
    kind: NameSheetKind,
    parts: SettingsPaneParts,
    /// The name the sheet opened on.
    current: String,
    write: Rc<W>,
    editor: Entity<TextEditor>,
    saving: bool,
    /// Why the last write failed.
    error: Option<DisplayError>,
    presented: Option<EntitySheet>,
    cancel: FocusHandle,
    save: FocusHandle,
    details: FocusHandle,
}

/// Opens the sheet of `kind` on the name `current`, over the window of `parts`. *Save* sends the
/// trimmed name to `write`, which runs on after the sheet closes.
pub(crate) fn open_name_sheet<W, F>(
    kind: NameSheetKind,
    current: String,
    write: W,
    parts: SettingsPaneParts,
    window: &mut Window,
    cx: &mut App,
) where
    W: Fn(String) -> F + 'static,
    F: Future<Output = Result<(), BridgeError>> + 'static,
{
    let presentations = parts.presentations.clone();
    let label = (kind.words)(parts.strings.read(cx), &current).field;
    let options = EditorOptions {
        id: kind.field_id.into(),
        label,
        placeholder: SharedString::default(),
        input: InputKind::Text,
    };
    let editor = BoxedField::editor(options, current.clone(), parts.theme.clone(), window, cx);
    // Enter in the field answers as Save does.
    editor.update(cx, |editor, _| editor.set_submit_handler());
    let sheet = cx.new(|cx: &mut Context<NameSheet<W>>| {
        cx.subscribe_in(&editor, window, |sheet, _, event: &EditorEvent, window, cx| match event {
            EditorEvent::Edited { .. } => cx.notify(),
            EditorEvent::Submitted => sheet.save(window, cx),
            EditorEvent::Escaped | EditorEvent::Blurred => {}
        })
        .detach();
        NameSheet {
            kind,
            parts,
            current,
            write: Rc::new(write),
            editor: editor.clone(),
            saving: false,
            error: None,
            presented: None,
            cancel: cx.focus_handle(),
            save: cx.focus_handle(),
            details: cx.focus_handle(),
        }
    });
    let focus = editor.focus_handle(cx);
    let presented = EntitySheet::open(
        &presentations,
        &sheet,
        focus,
        NameSheet::face,
        NameSheet::cancel,
        window,
        cx,
    );
    sheet.update(cx, |sheet, _| sheet.presented = Some(presented));
    editor.update(cx, |editor, cx| editor.focus_and_select(window, cx));
}

impl<W, F> NameSheet<W>
where
    W: Fn(String) -> F + 'static,
    F: Future<Output = Result<(), BridgeError>> + 'static,
{
    /// The name *Save* would write: none while it is blank or one is being written.
    fn new_name(&self, cx: &App) -> Option<String> {
        let name = self.editor.read(cx).text().trim();
        (!self.saving && !name.is_empty()).then(|| name.to_owned())
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.new_name(cx) else { return };
        self.saving = true;
        self.error = None;
        self.editor.update(cx, |editor, cx| editor.set_enabled(false, window, cx));
        let write = (self.write)(name);
        let mut sent = self.parts.command();
        let (ui, strings) = (self.parts.ui.clone(), self.parts.strings.clone());
        let operation = self.kind.operation;
        let window = window.window_handle();
        cx.spawn(async move |sheet, cx| {
            match sent.run(write).await {
                // A window that has closed took its sheet with it.
                Ok(()) => drop(window.update(cx, |_, window, cx| {
                    sheet.update(cx, |sheet, cx| sheet.close(window, cx))
                })),
                Err(error) => {
                    error_failed_call(operation, &error);
                    let in_sheet = window
                        .update(cx, |_, window, cx| {
                            sheet.update(cx, |sheet, cx| sheet.show_failure(&error, window, cx))
                        })
                        .and_then(|shown| shown)
                        .unwrap_or(false);
                    if !in_sheet {
                        cx.update(|cx| {
                            let title =
                                text!(strings.read(cx), Localizable, "Save failed").into_owned();
                            let window = window.window_id();
                            ui_store::show_error(&ui, &strings, window, &error, Some(title), cx);
                        });
                    }
                }
            }
            drop(sent);
        })
        .detach();
        cx.notify();
    }

    /// Shows why the write failed and turns the sheet back on, or answers false when the sheet
    /// has closed.
    fn show_failure(
        &mut self,
        error: &BridgeError,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.presented.as_ref().is_some_and(|presented| presented.is_open(cx)) {
            return false;
        }
        self.saving = false;
        self.error = error.display_error(self.parts.strings.read(cx));
        self.editor.update(cx, |editor, cx| {
            editor.set_enabled(true, window, cx);
            editor.focus_and_select(window, cx);
        });
        cx.notify();
        true
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(presented) = self.presented.take() {
            presented.withdraw(window, cx);
        }
    }

    /// Cancel and Escape, which leave a name that is being written.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.saving {
            self.close(window, cx);
        }
    }

    fn face(
        &self,
        sheet: &Entity<Self>,
        cancel: &WindowAction,
        covered: bool,
        cx: &App,
    ) -> AnyElement {
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let words = (self.kind.words)(strings, &self.current);
        let note = text!(strings, Localizable, "Everyone in the library sees this name.");
        let field = GpuiTextField {
            label: Some(words.field),
            editor: self.editor.clone(),
            note: Some(FieldNote::Note(note.into_owned().into())),
        }
        .element(None, TextDirection::translated(strings), theme, cx);
        let failure =
            self.error.as_ref().map(|error| self.failure(error, words.failure, theme, cx));
        let cancel = cancel.clone();
        let cancel = GpuiButton::default().element(
            Control::new(
                self.kind.cancel_id,
                text!(strings, Localizable, "Cancel").into_owned(),
                &self.cancel,
            )
            .enabled(!self.saving),
            theme,
            ButtonAction::Press,
            move |window, cx| cancel(window, cx),
            cx,
        );
        let sheet = sheet.downgrade();
        let save = GpuiButton { kind: ButtonKind::Primary, ..Default::default() }.element(
            Control::new(self.kind.save_id, words.save, &self.save)
                .enabled(self.new_name(cx).is_some()),
            theme,
            ButtonAction::Default,
            move |window, cx| {
                // A released sheet has closed.
                drop(sheet.update(cx, |sheet, cx| sheet.save(window, cx)));
            },
            cx,
        );
        GpuiSheet {
            width: px(420.),
            layout: SheetLayout::Content(Some(SheetHeading { title: words.title, message: None })),
            content: div()
                .flex()
                .flex_col()
                .gap(ThemeSpace::RELATED)
                .child(field)
                .children(failure)
                .into_any_element(),
            footer: Some(
                GpuiSheetFooter {
                    leading: Vec::new(),
                    trailing: vec![cancel.into_any_element(), save.into_any_element()],
                }
                .into_any_element(),
            ),
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }

    /// The notice of a failed write, with *Details* for its causes.
    fn failure(
        &self,
        error: &DisplayError,
        words: Option<(SharedString, SharedString)>,
        theme: GpuiTheme,
        cx: &App,
    ) -> AnyElement {
        let presentations = self.parts.presentations.downgrade();
        let Some((title, advice)) = words else {
            return FailureNotice {
                id: self.kind.failed_id,
                title: None,
                error,
                look: NoticeLook::Quiet(Default::default()),
                retry: None,
                details_focus: self.details.clone(),
            }
            .element(presentations, &self.parts.strings, theme, cx);
        };
        let heading = NoticeHeading::Titled {
            title: title.clone(),
            advice: Some(advice),
            listed: Vec::new(),
        };
        let mut notice = GpuiNotice::new(
            self.kind.failed_id,
            heading,
            StatusTone::Danger,
            NoticeLook::Quiet(Default::default()),
        );
        notice.details =
            error_details_opener(error, title, None, presentations, &self.parts.strings).map(
                |open| NoticeDetails {
                    opening: NoticeOpening::Button,
                    focus: self.details.clone(),
                    tab_stop: true,
                    open,
                },
            );
        notice.element(theme, self.parts.strings.read(cx), cx)
    }
}
