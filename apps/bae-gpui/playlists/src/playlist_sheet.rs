//! The sheet that makes a playlist, or changes one's name and who sees it.

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, Label, LocalizedFailure, SharingWords},
    diagnostics, entered_name_is_blank, text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, ThemeSpace},
    BridgeError, BridgeSharing,
};
use bae_gpui_bae_kit_services::{LibrarySessionHandle, PlaylistWrites};
use bae_gpui_bae_kit_views::{
    choice_group::{Choice, ChoiceGroup},
    control::Control,
    view_work_counter::ViewWorkCounter,
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, EntitySheet, FailureNotice, GpuiButton,
    NoticeLook, NoticeRow, WindowAction,
};
use bae_gpui_components::{
    FieldNote, GpuiFormField, GpuiSegmentedControl, GpuiSheet, GpuiSheetFooter, Segment,
    SheetHeading, SheetLayout,
};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use bae_gpui_services::ui_store::{PresentationId, SheetRequest};
use gpui::{
    div, px, AnyElement, AnyWindowHandle, App, AppContext, Context, Entity, FocusHandle, Focusable,
    IntoElement, ParentElement, Render, Styled, Subscription, Window,
};

use crate::PlaylistSheetParts;

/// The choices of who sees a playlist, each with its segment's id.
const SHARING: [(&str, BridgeSharing); 2] =
    [("private", BridgeSharing::Private), ("household", BridgeSharing::Household)];

/// The fields of the sheet that one [`SheetRequest`] asks for. A failed write stays in the
/// sheet, and one that fails after the sheet closed shows in an alert.
pub(crate) struct PlaylistSheet<H: LibrarySessionHandle> {
    parts: PlaylistSheetParts<H>,
    request: SheetRequest,
    name: Entity<TextEditor>,
    sharing: BridgeSharing,
    saving: bool,
    error: Option<DisplayError>,
    cancel: FocusHandle,
    confirm: FocusHandle,
    details: FocusHandle,
    /// The open sheet and the request it answers, none once it closed.
    presented: Option<(PresentationId, EntitySheet)>,
    _name_events: Subscription,
}

impl<H: LibrarySessionHandle> PlaylistSheet<H> {
    /// Open over its window the sheet that `request`, numbered `id`, asks for.
    pub(crate) fn present(
        id: PresentationId,
        request: SheetRequest,
        parts: PlaylistSheetParts<H>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let stack = parts.stack.clone();
        let sheet = cx.new(|cx| Self::new(request, parts, window, cx));
        let name = sheet.read(cx).name.clone();
        let focus = name.focus_handle(cx);
        let open = EntitySheet::open(&stack, &sheet, focus, Self::face, Self::dismiss, window, cx);
        sheet.update(cx, |sheet, _| sheet.presented = Some((id, open)));
        // Typing over a saved name replaces it.
        name.update(cx, |name, cx| name.focus_and_select(window, cx));
    }

    fn new(
        request: SheetRequest,
        parts: PlaylistSheetParts<H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (saved, sharing) = match &request {
            SheetRequest::NewPlaylist { .. } => (String::new(), BridgeSharing::Private),
            SheetRequest::EditPlaylist { name, sharing, .. } => (name.clone(), *sharing),
        };
        let strings = parts.strings.read(cx);
        let options = EditorOptions {
            id: "playlist-name".into(),
            label: text!(strings, Localizable, "Name").into_owned().into(),
            placeholder: "".into(),
            input: InputKind::Text,
        };
        let name = BoxedField::editor(
            options,
            saved,
            parts.strings.clone(),
            parts.theme.clone(),
            window,
            cx,
        );
        name.update(cx, |name, _| name.set_escape_handler());
        let events = cx.subscribe_in(&name, window, |sheet, _, event, window, cx| match event {
            // Create and Save are off while the name is blank.
            EditorEvent::Edited { .. } => cx.notify(),
            EditorEvent::Escaped => sheet.dismiss(window, cx),
            EditorEvent::Submitted | EditorEvent::Blurred => {}
        });
        cx.observe(&parts.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&parts.theme, |_, _, cx| cx.notify()).detach();
        cx.observe_in(&parts.ui, window, |sheet, _, window, cx| sheet.follow_request(window, cx))
            .detach();
        Self {
            parts,
            request,
            name,
            sharing,
            saving: false,
            error: None,
            cancel: cx.focus_handle().tab_stop(true),
            confirm: cx.focus_handle().tab_stop(true),
            details: cx.focus_handle(),
            presented: None,
            _name_events: events,
        }
    }

    /// Close the sheet once its request left `UiStore`, as when its playlist is gone. A write
    /// that is out goes on.
    fn follow_request(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((id, _)) = &self.presented else { return };
        if !self.parts.ui.read(cx).sheets().iter().any(|sheet| sheet.id == *id) {
            self.close(window, cx);
        }
    }

    /// Whether *Create* or *Save* has something to do.
    fn can_save(&self, cx: &App) -> bool {
        !self.saving && !entered_name_is_blank(self.name.read(cx).text().to_owned())
    }

    /// Cancel and Escape. A write that is out goes on.
    fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
    }

    fn close(&mut self, window: &mut Window, cx: &mut App) {
        if let Some((id, sheet)) = self.presented.take() {
            sheet.withdraw(window, cx);
            self.parts.ui.update(cx, |ui, cx| ui.dismiss_sheet(id, cx));
        }
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_save(cx) {
            return;
        }
        self.saving = true;
        self.error = None;
        cx.notify();
        let writes = self.parts.library.playlist_writes();
        let request = self.request.clone();
        let name = self.name.read(cx).text().to_owned();
        let sharing = self.sharing;
        // A new playlist answers its id, which the pane opens.
        let call = async move {
            match request {
                SheetRequest::NewPlaylist { list, tracks } => {
                    writes.create_of_picked(list, name, sharing, tracks).await.map(Some)
                }
                SheetRequest::EditPlaylist { playlist_id, .. } => {
                    writes.edit(playlist_id, name, sharing).await.map(|()| None)
                }
            }
        };
        let mut command = self.parts.unanswered.command();
        // The task keeps the sheet, so the answer arrives after the sheet or its window closed.
        let sheet = cx.entity();
        let window = window.window_handle();
        let app: &mut App = cx;
        app.spawn(async move |cx| {
            let answer = command.run(call).await;
            cx.update(|cx| sheet.update(cx, |sheet, cx| sheet.saved(answer, window, cx)));
            drop(command);
        })
        .detach();
    }

    fn saved(
        &mut self,
        answer: Result<Option<String>, BridgeError>,
        window: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        self.saving = false;
        cx.notify();
        // Closing a window takes its sheet with it.
        let open = self.presented.as_ref().is_some_and(|(_, sheet)| sheet.is_open(cx))
            && window.update(cx, |_, _, _| ()).is_ok();
        match answer {
            // A person who cancelled stays where they are.
            Ok(created) if open => {
                if let Some(playlist) = created {
                    self.parts.ui.update(cx, |ui, cx| ui.open_playlist(playlist, cx));
                }
                window
                    .update(cx, |_, window, cx| self.close(window, cx))
                    .expect("the window of an open sheet is open");
            }
            Ok(_) => {}
            Err(error) => {
                diagnostics::error_failed_call("Save a playlist", &error);
                let Some(failure) = error.display_error(self.parts.strings.read(cx)) else {
                    return;
                };
                if open {
                    self.error = Some(failure);
                } else {
                    let window = window.window_id();
                    self.parts.ui.update(cx, |ui, cx| ui.show_error(window, failure, None, cx));
                }
            }
        }
    }

    fn face(
        &self,
        entity: &Entity<Self>,
        cancel: &WindowAction,
        covered: bool,
        cx: &App,
    ) -> AnyElement {
        let strings = self.parts.strings.read(cx);
        let theme = self.parts.theme.read(cx).theme();
        let (title, action) = match self.request {
            SheetRequest::NewPlaylist { .. } => {
                (text!(strings, Localizable, "New playlist"), text!(strings, Localizable, "Create"))
            }
            SheetRequest::EditPlaylist { .. } => {
                (text!(strings, Localizable, "Edit playlist"), text!(strings, Localizable, "Save"))
            }
        };
        let cancel = cancel.clone();
        let cancel =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "playlist-sheet-cancel",
                        text!(strings, Localizable, "Cancel").into_owned(),
                        &self.cancel,
                    ),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| cancel(window, cx),
                    cx,
                );
        let sheet = entity.downgrade();
        let confirm =
            GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("playlist-sheet-confirm", action.into_owned(), &self.confirm)
                        .enabled(self.can_save(cx)),
                    theme,
                    ButtonAction::Default,
                    move |window, cx| {
                        // A released sheet has closed.
                        sheet.update_unless_released(cx, |sheet, cx| sheet.save(window, cx));
                    },
                    cx,
                );
        GpuiSheet {
            width: px(420.),
            layout: SheetLayout::Content(Some(SheetHeading {
                title: title.into_owned().into(),
                message: None,
            })),
            content: entity.clone().into_any_element(),
            footer: Some(
                GpuiSheetFooter { leading: Vec::new(), trailing: vec![cancel, confirm] }
                    .into_any_element(),
            ),
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }
}

impl<H: LibrarySessionHandle> Render for PlaylistSheet<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let strings = self.parts.strings.read(cx);
        let theme = self.parts.theme.read(cx).theme();
        let name_label = text!(strings, Localizable, "Name").into_owned();
        let sharing_label = text!(strings, Localizable, "Who sees it").into_owned();
        let note = FieldNote::Note(self.sharing.note(strings).into_owned().into());
        let group = ChoiceGroup {
            id: "playlist-sharing".into(),
            label: sharing_label.clone().into(),
            selected: SHARING
                .iter()
                .find(|(_, sharing)| *sharing == self.sharing)
                .map(|(id, _)| (*id).into()),
            enabled: true,
            direction: TextDirection::translated(strings),
            theme,
        };
        let segments = SHARING
            .iter()
            .map(|(id, sharing)| Segment {
                choice: Choice::new(*id, sharing.label(strings).into_owned()),
                icon: None,
            })
            .collect();
        let error = self.error.as_ref().map(|error| {
            FailureNotice {
                id: "playlist-sheet-error",
                title: None,
                error,
                look: NoticeLook::Quiet(NoticeRow::default()),
                retry: None,
                details_focus: self.details.clone(),
            }
            .element(self.parts.stack.downgrade(), &self.parts.strings, theme, cx)
        });
        let sheet = cx.entity().downgrade();
        let segmented = GpuiSegmentedControl { group, segments, fills_width: false }.element(
            move |id, _, cx| {
                let (_, chosen) = SHARING
                    .iter()
                    .find(|(segment, _)| *segment == id.as_ref())
                    .expect("a segment is a sharing choice");
                // A released sheet has closed.
                sheet.update_unless_released(cx, |sheet, cx| {
                    sheet.sharing = *chosen;
                    cx.notify();
                });
            },
            window,
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(GpuiFormField::element(
                "playlist-name-field",
                name_label,
                self.name.clone(),
                None,
                theme,
                cx,
            ))
            .child(GpuiFormField::element(
                "playlist-sharing-field",
                sharing_label,
                segmented,
                Some(note),
                theme,
                cx,
            ))
            .children(error)
    }
}
