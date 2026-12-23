//! Renaming the library: the sheet, and the action that opens it on the name core has now.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    diagnostics::error_failed_call,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeError,
};
use bae_gpui_bae_kit_services::{Library, LibraryCalls, LibrarySessionHandle, Sync};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, EntitySheet, GpuiButton, Presentations,
    WindowAction,
};
use bae_gpui_components::{
    FieldNote, GpuiSheet, GpuiSheetFooter, GpuiTextField, SheetHeading, SheetLayout,
};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use bae_gpui_services::{
    library_name_store::{LibraryNameCalls, LibraryNameStore},
    ui_store::{self, UiStore},
};
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Entity, FocusHandle, Focusable, IntoElement,
    ParentElement, SharedString, Styled, Task, Window,
};

use crate::failed_read_notice::FailureNotice;

/// What renaming the library takes from the window it opens over.
pub struct LibraryRename<C: LibraryNameCalls, H: LibrarySessionHandle> {
    names: Entity<LibraryNameStore<C>>,
    library: Rc<Library<H>>,
    /// The window's sheets and alerts.
    presentations: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    ui: Entity<UiStore>,
    unanswered: UnansweredCount,
}

impl<C: LibraryNameCalls, H: LibrarySessionHandle + LibraryCalls> LibraryRename<C, H> {
    /// The rename of `library` over the window of `presentations`, whose `ui` shows its alerts.
    pub fn new(
        names: Entity<LibraryNameStore<C>>,
        library: Rc<Library<H>>,
        presentations: Entity<Presentations>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        ui: Entity<UiStore>,
        unanswered: UnansweredCount,
    ) -> Self {
        Self { names, library, presentations, strings, theme, ui, unanswered }
    }

    /// Reads the name core has now and opens Rename library on it. A failed read shows in the
    /// window's alert. The caller keeps the task: dropping it before the name arrives opens
    /// nothing, so a newer press replaces an older one.
    pub fn open(self, window: &mut Window, cx: &mut App) -> Task<()> {
        let current = self.names.read(cx).current();
        let mut read = self.unanswered.command();
        window.spawn(cx, async move |cx| {
            let name = read.run(current).await;
            // A closed window has no place for the sheet or the failure.
            drop(cx.update(|window, cx| match name {
                Ok(name) => RenameSheet::present(self, name, window, cx),
                Err(error) => {
                    error_failed_call("Read the library name", &error);
                    let window = window.window_handle().window_id();
                    ui_store::show_error(&self.ui, &self.strings, window, &error, None, cx);
                }
            }));
            drop(read);
        })
    }
}

/// The sheet's state. While the name saves, its field and buttons are off.
struct RenameSheet<H: LibrarySessionHandle> {
    library: Rc<Library<H>>,
    presentations: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    ui: Entity<UiStore>,
    unanswered: UnansweredCount,
    editor: Entity<TextEditor>,
    saving: bool,
    /// Why the last rename failed.
    error: Option<DisplayError>,
    presented: Option<EntitySheet>,
    cancel: FocusHandle,
    rename: FocusHandle,
    details: FocusHandle,
}

impl<H: LibrarySessionHandle + LibraryCalls> RenameSheet<H> {
    fn present<C: LibraryNameCalls>(
        parts: LibraryRename<C, H>,
        name: String,
        window: &mut Window,
        cx: &mut App,
    ) {
        let presentations = parts.presentations.clone();
        let label = text!(parts.strings.read(cx), Localizable, "New name").into_owned();
        let options = EditorOptions {
            id: "library-rename-name".into(),
            label: label.into(),
            placeholder: SharedString::default(),
            input: InputKind::Text,
        };
        let editor = BoxedField::editor(options, name, parts.theme.clone(), window, cx);
        // Enter in the field answers as Rename does.
        editor.update(cx, |editor, _| editor.set_submit_handler());
        let sheet =
            cx.new(|cx: &mut Context<Self>| {
                cx.subscribe_in(&editor, window, |sheet, _, event: &EditorEvent, window, cx| {
                    match event {
                        EditorEvent::Edited { .. } => cx.notify(),
                        EditorEvent::Submitted => sheet.rename(window, cx),
                        EditorEvent::Escaped | EditorEvent::Blurred => {}
                    }
                })
                .detach();
                Self {
                    library: parts.library,
                    presentations: parts.presentations,
                    strings: parts.strings,
                    theme: parts.theme,
                    ui: parts.ui,
                    unanswered: parts.unanswered,
                    editor: editor.clone(),
                    saving: false,
                    error: None,
                    presented: None,
                    cancel: cx.focus_handle(),
                    rename: cx.focus_handle(),
                    details: cx.focus_handle(),
                }
            });
        let focus = editor.focus_handle(cx);
        let presented =
            EntitySheet::open(&presentations, &sheet, focus, Self::face, Self::cancel, window, cx);
        sheet.update(cx, |sheet, _| sheet.presented = Some(presented));
        editor.update(cx, |editor, cx| editor.focus_and_select(window, cx));
    }

    /// The name Rename would write: none while it is blank or one is being written.
    fn new_name(&self, cx: &App) -> Option<String> {
        let name = self.editor.read(cx).text().trim();
        (!self.saving && !name.is_empty()).then(|| name.to_owned())
    }

    fn rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.new_name(cx) else { return };
        self.saving = true;
        self.error = None;
        self.editor.update(cx, |editor, cx| editor.set_enabled(false, window, cx));
        let write = self.library.sync().rename_library(name);
        let mut sent = self.unanswered.command();
        let (ui, strings) = (self.ui.clone(), self.strings.clone());
        let window = window.window_handle();
        cx.spawn(async move |sheet, cx| {
            match sent.run(write).await {
                // A window that has closed took its sheet with it.
                Ok(()) => drop(window.update(cx, |_, window, cx| {
                    sheet.update(cx, |sheet, cx| sheet.close(window, cx))
                })),
                Err(error) => {
                    error_failed_call("Rename the library", &error);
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

    /// Shows why the rename failed and turns the sheet back on, or answers false when the sheet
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
        self.error = error.display_error(self.strings.read(cx));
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
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let note = text!(strings, Localizable, "Everyone in the library sees this name.");
        let field = GpuiTextField {
            label: Some(text!(strings, Localizable, "New name").into_owned().into()),
            editor: self.editor.clone(),
            note: Some(FieldNote::Note(note.into_owned().into())),
        }
        .element(None, TextDirection::translated(strings), theme, cx);
        let failure = self.error.as_ref().map(|error| {
            FailureNotice {
                id: "library-rename-failed",
                error,
                retry: None,
                details_focus: self.details.clone(),
            }
            .element(&self.presentations, &self.strings, theme, cx)
        });
        let cancel = cancel.clone();
        let cancel = GpuiButton::default().element(
            Control::new(
                "library-rename-cancel",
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
        let rename = GpuiButton { kind: ButtonKind::Primary, ..Default::default() }.element(
            Control::new(
                "library-rename-commit",
                text!(strings, Localizable, "Rename").into_owned(),
                &self.rename,
            )
            .enabled(self.new_name(cx).is_some()),
            theme,
            ButtonAction::Default,
            move |window, cx| {
                // A released sheet has closed.
                drop(sheet.update(cx, |sheet, cx| sheet.rename(window, cx)));
            },
            cx,
        );
        GpuiSheet {
            width: px(420.),
            layout: SheetLayout::Content(Some(SheetHeading {
                title: text!(strings, Localizable, "Rename library").into_owned().into(),
                message: None,
            })),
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
                    trailing: vec![cancel.into_any_element(), rename.into_any_element()],
                }
                .into_any_element(),
            ),
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }
}
