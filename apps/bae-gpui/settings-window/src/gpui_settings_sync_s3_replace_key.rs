//! The S3 key sheet: a new key for the library's S3 storage, which bae checks with the storage
//! before it uses it. The typed key stays while bae checks it, so a refused key shows the fields
//! again as typed.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    bridge_words::{LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, ThemeSpace},
};
use bae_gpui_bae_kit_services::{S3KeyFailure, S3KeyReplacement, Sync as LibrarySync};
use bae_gpui_bae_kit_views::{
    control::Control, error_details_opener, view_work_counter::ViewWorkCounter, ButtonAction,
    ButtonKind, EntitySheet, GpuiButton, GpuiNotice, NoticeDetails, NoticeHeading, NoticeLook,
    NoticeOpening, Presentations, WindowAction,
};
use bae_gpui_components::{
    GpuiProgress, GpuiProgressTrack, GpuiS3KeyFields, GpuiSheet, GpuiSheetFooter, ProgressFill,
    SheetHeading, SheetLayout,
};
use bae_gpui_form_fields::{EditorEvent, TextEditor};
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Entity, FocusHandle, Focusable, IntoElement,
    ParentElement, Pixels, Render, SharedString, Styled, Subscription, Window,
};

use crate::settings_pane_parts::SettingsPaneParts;

const WIDTH: Pixels = px(440.);

pub(crate) struct GpuiSettingsSyncS3ReplaceKey<S> {
    parts: SettingsPaneParts,
    replacement: Entity<S3KeyReplacement>,
    sync: Arc<S>,
    fields: GpuiS3KeyFields,
    presented: Option<EntitySheet>,
    /// Whether the sheet showed the check, after which a refused key takes the keys again.
    checking: bool,
    cancel: FocusHandle,
    save: FocusHandle,
    details: FocusHandle,
    _subscriptions: [Subscription; 5],
}

impl<S: LibrarySync> GpuiSettingsSyncS3ReplaceKey<S> {
    /// Show the sheet over the window while `replacement` is open.
    pub(crate) fn present(
        parts: SettingsPaneParts,
        replacement: Entity<S3KeyReplacement>,
        sync: Arc<S>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let stack = parts.presentations.clone();
        let sheet = cx.new(|cx| Self::new(parts, replacement, sync, window, cx));
        let focus = sheet.read(cx).fields.access_key.focus_handle(cx);
        let presented =
            EntitySheet::open(&stack, &sheet, focus, Self::face, Self::cancel, window, cx);
        sheet.update(cx, |sheet, _| sheet.presented = Some(presented));
    }

    fn new(
        parts: SettingsPaneParts,
        replacement: Entity<S3KeyReplacement>,
        sync: Arc<S>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let fields = parts.strings.clone().update(cx, |strings, cx| {
            let theme = parts.theme.clone();
            GpuiS3KeyFields::unfocused(String::new(), String::new(), strings, theme, window, cx)
        });
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe_in(&replacement, window, Self::replacement_changed),
            Self::watch(&fields.access_key, window, cx),
            Self::watch(&fields.secret_key, window, cx),
        ];
        Self {
            parts,
            replacement,
            sync,
            fields,
            presented: None,
            checking: false,
            cancel: cx.focus_handle(),
            save: cx.focus_handle(),
            details: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    /// Follow what is typed in `field`, which *Save* waits for, and its Return.
    fn watch(
        field: &Entity<TextEditor>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Subscription {
        field.update(cx, |field, _| field.set_submit_handler());
        cx.subscribe_in(field, window, |sheet, _, event, _, cx| match event {
            EditorEvent::Edited { .. } => cx.notify(),
            EditorEvent::Submitted => sheet.save(cx),
            EditorEvent::Escaped | EditorEvent::Blurred => {}
        })
    }

    /// Both fields' text, when both have some.
    fn typed(&self, cx: &App) -> Option<(String, String)> {
        let access_key = self.fields.access_key.read(cx).text().to_owned();
        let secret_key = self.fields.secret_key.read(cx).text().to_owned();
        (!access_key.is_empty() && !secret_key.is_empty()).then_some((access_key, secret_key))
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some((access_key, secret_key)) = self.typed(cx) else { return };
        let (sync, unanswered) = (self.sync.clone(), self.parts.unanswered().clone());
        self.replacement.update(cx, |replacement, cx| {
            replacement.save(access_key, secret_key, sync, &unanswered, cx)
        });
    }

    fn replacement_changed(
        &mut self,
        replacement: Entity<S3KeyReplacement>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let replacement = replacement.read(cx);
        if !replacement.is_open() {
            if let Some(presented) = self.presented.take() {
                presented.withdraw(window, cx);
            }
            return;
        }
        let checking = replacement.is_checking();
        if std::mem::replace(&mut self.checking, checking) != checking {
            let focus = if checking {
                self.cancel.clone()
            } else {
                self.fields.access_key.focus_handle(cx)
            };
            window.focus(&focus, cx);
        }
        cx.notify();
    }

    /// *Cancel* and Escape, which end a check that runs.
    fn cancel(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.replacement.update(cx, |replacement, cx| replacement.cancel(cx));
    }

    fn face(&self, sheet: &Entity<Self>, _: &WindowAction, covered: bool, cx: &App) -> AnyElement {
        let strings = self.parts.strings.read(cx);
        let theme = self.parts.theme.read(cx).theme();
        let title: SharedString = text!(strings, Localizable, "S3 key").into_owned().into();
        let checking = self.replacement.read(cx).is_checking();
        let weak = sheet.downgrade();
        let cancel = GpuiButton::default().element(
            Control::new(
                "s3-key-cancel",
                text!(strings, Localizable, "Cancel").into_owned(),
                &self.cancel,
            ),
            theme,
            ButtonAction::Press,
            move |window, cx| {
                // A released sheet has closed.
                drop(weak.update(cx, |sheet, cx| sheet.cancel(window, cx)));
            },
            cx,
        );
        let mut trailing = vec![cancel.into_any_element()];
        if !checking {
            let weak = sheet.downgrade();
            let label = text!(strings, Localizable, "Save").into_owned();
            let save = GpuiButton { kind: ButtonKind::Primary, ..Default::default() }.element(
                Control::new("s3-key-save", label, &self.save).enabled(self.typed(cx).is_some()),
                theme,
                ButtonAction::Default,
                move |_, cx| {
                    drop(weak.update(cx, |sheet, cx| sheet.save(cx)));
                },
                cx,
            );
            trailing.push(save.into_any_element());
        }
        GpuiSheet {
            width: WIDTH,
            layout: SheetLayout::Headed { name: title },
            content: sheet.clone().into_any_element(),
            footer: Some(GpuiSheetFooter { leading: Vec::new(), trailing }.into_any_element()),
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }

    /// Why bae did not use the key the person saved.
    fn failure(
        &self,
        failure: &S3KeyFailure,
        stack: &Entity<Presentations>,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let theme = self.parts.theme.read(cx).theme();
        let title: SharedString =
            text!(strings, Localizable, "Could not use this key").into_owned().into();
        let (advice, error) = match failure {
            S3KeyFailure::Refused => (
                text!(strings, Localizable, "Check the access key ID and secret access key.")
                    .into_owned(),
                None,
            ),
            S3KeyFailure::Failed(error) => {
                let Some(error) = error.display_error(strings) else {
                    unreachable!("core reports a cancelled key call as cancelled");
                };
                (error.line.clone(), Some(error))
            }
        };
        let opened = error.and_then(|error| {
            error_details_opener(
                &error,
                title.clone(),
                None,
                stack.downgrade(),
                &self.parts.strings,
            )
        });
        let mut notice = GpuiNotice::new(
            "s3-key-failure",
            NoticeHeading::Titled { title, advice: Some(advice.into()), listed: Vec::new() },
            StatusTone::Danger,
            NoticeLook::Quiet(Default::default()),
        );
        notice.details = opened.map(|open| NoticeDetails {
            opening: NoticeOpening::Button,
            focus: self.details.clone(),
            tab_stop: true,
            open,
        });
        notice.element(theme, strings, cx)
    }
}

impl<S: LibrarySync> Render for GpuiSettingsSyncS3ReplaceKey<S> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let heading = SheetHeading {
            title: text!(strings, Localizable, "S3 key").into_owned().into(),
            message: Some(
                text!(strings, Localizable, "Enter a key that can use this library’s S3 storage.")
                    .into_owned()
                    .into(),
            ),
        };
        let replacement = self.replacement.read(cx);
        let body = if replacement.is_checking() {
            let title: SharedString =
                text!(strings, Localizable, "Checking the key…").into_owned().into();
            let track = GpuiProgressTrack::kept(
                "s3-key-check".into(),
                "s3-key-check",
                &title,
                ProgressFill::Indeterminate,
                theme,
                window,
                cx,
            );
            GpuiProgress::labelled(title, track, theme, cx).into_any_element()
        } else {
            let failure = replacement
                .fields()
                .and_then(|fields| fields.failure.as_ref())
                .map(|failure| self.failure(failure, &self.parts.presentations, strings, cx));
            let direction = TextDirection::translated(strings);
            self.fields.element(failure, strings, direction, theme, window, cx).into_any_element()
        };
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(heading.element(theme, cx))
            .child(body)
    }
}
