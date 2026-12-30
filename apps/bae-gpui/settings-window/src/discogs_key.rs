//! The Discogs key while discogs.com is asked: the field that takes it, and what Discogs said of
//! the key saved. A build with mirrors gives the key a row of its own under Discogs's server,
//! whose field shows in each state of the key, and a build without them nests the rows under
//! Discogs's switch, where a saved key shows no field.

use std::sync::Arc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeErrorDetails, DisplayError, StatusTone},
    diagnostics::warn_discogs_key_missing,
    text,
    text_direction::TextDirection,
    theme::GpuiTheme,
    BridgeCatalogServer, BridgeConfig, BridgeDiscogsSaveOutcome, BridgeDiscogsTokenStatus,
    BridgeError, BridgeLookupCatalog,
};
use bae_gpui_bae_kit_services::LibrarySettings;
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, FailedReadNotice,
    FailureNotice, GpuiButton, GpuiNotice, GpuiSpinner, NoticeAction, NoticeHeading, NoticeLook,
};
use bae_gpui_components::{
    BoxRow, FieldRowLabel, GpuiFieldRow, GpuiNested, GpuiTextField, NestedPart,
};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use gpui::{
    px, App, Context, Entity, FocusHandle, Focusable, IntoElement, Pixels, SharedString,
    Subscription, Task, Window,
};

use crate::settings_pane_parts::SettingsPaneParts;

/// The width of the name before the key's field in a row of its own.
const LABEL_WIDTH: Pixels = px(100.);

/// Whether discogs.com is the server Discogs is asked at, key or no key.
fn asks_discogs_com(config: &BridgeConfig) -> bool {
    config.lookup_catalogs.iter().any(|setting| {
        setting.catalog == BridgeLookupCatalog::Discogs
            && setting.server == Some(BridgeCatalogServer::Official)
    })
}

pub(crate) struct DiscogsKey<S: LibrarySettings> {
    parts: SettingsPaneParts,
    settings: Arc<S>,
    /// The key being typed, seeded from the keyring and kept after a rejected save, so that a typo
    /// can be fixed.
    field: Entity<TextEditor>,
    save_focus: FocusHandle,
    check_focus: FocusHandle,
    details_focus: FocusHandle,
    /// Whether the field has any text, which Save needs.
    has_draft: bool,
    /// Whether a save of the typed key runs.
    saving: bool,
    /// Whether the check that `check` runs asks Discogs about the stored key.
    checking: bool,
    /// The read of the stored key, which closing the pane ends.
    read: Task<()>,
    /// The check of the stored key, which closing the pane ends.
    check: Task<()>,
    /// Whether Discogs turned down the key last saved. Core keeps no rejected key, so its status
    /// does not say so.
    was_rejected: bool,
    save_error: Option<DisplayError>,
    read_error: Option<DisplayError>,
    /// Whether the rows show.
    shows: bool,
    /// Whether the field shows, so that it takes the keyboard as this turns true.
    takes_keys: bool,
    /// Whether discogs.com is asked, so that leaving it forgets what was typed.
    was_asked: bool,
    _subscriptions: [Subscription; 2],
}

impl<S: LibrarySettings> DiscogsKey<S> {
    pub(crate) fn new(
        parts: SettingsPaneParts,
        settings: Arc<S>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let strings = parts.strings.read(cx);
        let options = EditorOptions {
            id: "discogs-key".into(),
            // A library's build has mirrors or has none for as long as it is open.
            label: if parts.config.read(cx).has_mirrors {
                text!(strings, Localizable, "Discogs key")
            } else {
                text!(strings, Localizable, "API key")
            }
            .into_owned()
            .into(),
            // The row's own label names the field, so it stays blank there.
            placeholder: if parts.config.read(cx).has_mirrors {
                Default::default()
            } else {
                text!(strings, Localizable, "Your free Discogs key").into_owned().into()
            },
            input: InputKind::Text,
        };
        let field = BoxedField::editor(
            options,
            String::new(),
            parts.strings.clone(),
            parts.theme.clone(),
            window,
            cx,
        );
        let subscriptions = [
            cx.subscribe(&field, |key, field, event, cx| {
                if matches!(event, EditorEvent::Edited { .. }) {
                    let has_draft = !field.read(cx).text().is_empty();
                    if key.was_rejected || has_draft != key.has_draft {
                        key.was_rejected = false;
                        key.has_draft = has_draft;
                        cx.notify();
                    }
                }
            }),
            cx.observe_in(&parts.config, window, |key, _, window, cx| key.follow(window, cx)),
        ];
        let mut key = Self {
            settings,
            field,
            save_focus: cx.focus_handle(),
            check_focus: cx.focus_handle(),
            details_focus: cx.focus_handle(),
            has_draft: false,
            saving: false,
            checking: false,
            read: Task::ready(()),
            check: Task::ready(()),
            was_rejected: false,
            save_error: None,
            read_error: None,
            shows: false,
            takes_keys: false,
            was_asked: false,
            parts,
            _subscriptions: subscriptions,
        };
        key.follow(window, cx);
        key
    }

    fn status(&self, cx: &App) -> BridgeDiscogsTokenStatus {
        self.parts.config.read(cx).discogs_token_status
    }

    /// Whether discogs.com is asked, key or no key.
    fn is_asked(&self, cx: &App) -> bool {
        asks_discogs_com(self.parts.config.read(cx))
    }

    /// Whether the key has a row of its own.
    fn has_own_row(&self, cx: &App) -> bool {
        self.parts.config.read(cx).has_mirrors
    }

    /// Whether the library has no working key.
    fn needs_key(&self, cx: &App) -> bool {
        matches!(
            self.status(cx),
            BridgeDiscogsTokenStatus::NotConfigured | BridgeDiscogsTokenStatus::Rejected
        )
    }

    /// Whether a save or a check of the key runs.
    fn runs(&self) -> bool {
        self.saving || self.checking
    }

    /// Nothing to show: discogs.com is not asked, or its key works, which the switch's row says,
    /// with no check running and nothing gone wrong.
    fn is_blank(&self, cx: &App) -> bool {
        !self.is_asked(cx)
            || (!self.has_own_row(cx)
                && self.status(cx) == BridgeDiscogsTokenStatus::Valid
                && !self.runs()
                && !self.was_rejected
                && self.save_error.is_none()
                && self.read_error.is_none())
    }

    /// Takes what the config says now. The rows that start to show read the stored key, where one
    /// is saved, and check it, and the field that starts to take keys takes the keyboard.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let asked = self.is_asked(cx);
        if self.was_asked && !asked {
            self.forget(window, cx);
        }
        self.was_asked = asked;
        let takes_keys = asked && self.needs_key(cx);
        if takes_keys && !self.takes_keys {
            self.field.focus_handle(cx).focus(window, cx);
        }
        self.takes_keys = takes_keys;
        let shows = !self.is_blank(cx);
        if shows && !self.shows && self.status(cx) != BridgeDiscogsTokenStatus::NotConfigured {
            self.read_key(true, window, cx);
        }
        self.shows = shows;
    }

    /// Drops what was typed and what was said of the key, as discogs.com stops being asked and
    /// its key's rows go with it.
    fn forget(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.field.update(cx, |field, cx| field.set_text(String::new(), window, cx));
        self.has_draft = false;
        self.was_rejected = false;
        self.save_error = None;
        self.read_error = None;
        self.checking = false;
        self.read = Task::ready(());
        self.check = Task::ready(());
    }

    /// Fills the field with the stored key, and then checks it where `then_check`.
    fn read_key(&mut self, then_check: bool, window: &mut Window, cx: &mut Context<Self>) {
        let read = self.settings.clone().get_discogs_token();
        let mut sent = self.parts.command();
        self.read = cx.spawn_in(window, async move |key, cx| {
            let outcome = sent.run(read).await;
            // A closed pane dropped this task, so the pane is open.
            key.update_in_unless_released(cx, |key, window, cx| {
                key.took_key(outcome, window, cx);
                if then_check {
                    key.recheck(cx);
                }
            });
            drop(sent);
        });
    }

    fn took_key(
        &mut self,
        outcome: Result<Option<String>, BridgeError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match outcome {
            Ok(Some(stored)) => {
                self.has_draft = !stored.is_empty();
                self.field.update(cx, |field, cx| field.set_text(stored, window, cx));
                self.read_error = None;
            }
            Ok(None) => warn_discogs_key_missing(),
            Err(error) => {
                let strings = self.parts.strings.read(cx);
                let failure = error.failure("Read the stored Discogs key", strings);
                self.read_error = failure.map(|error| {
                    error.rewording(|line| {
                        text!(
                            strings,
                            Localizable,
                            "Could not read the stored Discogs key: %@",
                            line
                        )
                        .into_owned()
                    })
                });
            }
        }
        cx.notify();
    }

    /// Asks core to check the stored key, which it does only for one it has not checked yet. The
    /// check takes the place of one that runs.
    fn recheck(&mut self, cx: &mut Context<Self>) {
        self.checking = self.status(cx) == BridgeDiscogsTokenStatus::Unvalidated;
        let call = self.settings.clone().revalidate_discogs_token();
        let mut sent = self.parts.command();
        self.check = cx.spawn(async move |key, cx| {
            let outcome = sent.run(call).await;
            // A closed pane dropped this task, so the pane is open.
            key.update_unless_released(cx, |key, cx| key.rechecked(outcome, cx));
            drop(sent);
        });
        cx.notify();
    }

    fn rechecked(&mut self, outcome: Result<(), BridgeError>, cx: &mut Context<Self>) {
        let changed = std::mem::take(&mut self.checking) || outcome.is_err();
        if let Err(error) = outcome {
            let strings = self.parts.strings.read(cx);
            let failure = error.failure("Re-check the Discogs key", strings);
            self.save_error = failure.map(|error| {
                error.rewording(|line| {
                    text!(strings, Localizable, "Could not re-check the Discogs key: %@", line)
                        .into_owned()
                })
            });
        }
        self.shows = !self.is_blank(cx);
        if changed {
            cx.notify();
        }
    }

    /// Asks Discogs about the typed key and stores it. A save goes on when the pane closes, and
    /// what goes wrong then shows in the window's alert.
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.save_error = None;
        self.read_error = None;
        self.was_rejected = false;
        self.saving = true;
        let token = self.field.read(cx).text().to_owned();
        let save = self.settings.clone().save_discogs_token(token);
        let mut sent = self.parts.command();
        let (ui, strings) = (self.parts.ui.clone(), self.parts.strings.clone());
        let window = window.window_handle().window_id();
        cx.spawn(async move |key, cx| {
            let outcome = sent.run(save).await;
            cx.update(|cx| {
                let rejected = matches!(outcome, Ok(BridgeDiscogsSaveOutcome::Rejected));
                let strings = strings.read(cx);
                let failure = match outcome {
                    Ok(BridgeDiscogsSaveOutcome::Rejected) => {
                        Some(DisplayError::new(text!(strings, Localizable, "Invalid key").into()))
                    }
                    Ok(_) => None,
                    Err(error) => error.failure("Save the Discogs key", strings),
                };
                let failure = failure.map(|failure| {
                    failure.rewording(|line| {
                        text!(strings, Localizable, "Could not save the Discogs key: %@", line)
                            .into_owned()
                    })
                });
                let kept = key.update(cx, |key, cx| key.saved(rejected, failure.clone(), cx));
                // The pane closed, or discogs.com stopped being asked and the key's rows went
                // with it, so the window's alert says what went wrong.
                if let (Err(_) | Ok(false), Some(failure)) = (kept, failure) {
                    ui.update(cx, |ui, cx| ui.show_error(window, failure, None, cx));
                }
            });
            drop(sent);
        })
        .detach();
        cx.notify();
    }

    /// Takes what a save ended with, and says whether the key's rows keep it, which they do
    /// while discogs.com is asked.
    fn saved(
        &mut self,
        rejected: bool,
        failure: Option<DisplayError>,
        cx: &mut Context<Self>,
    ) -> bool {
        self.saving = false;
        let asked = self.is_asked(cx);
        // A rejected key says so under the field, and every other failure in a notice of its own.
        if asked && rejected {
            self.was_rejected = true;
        } else if asked {
            self.save_error = failure;
        }
        self.shows = !self.is_blank(cx);
        cx.notify();
        asked
    }

    /// The key's rows in Discogs's box, or none while discogs.com is not asked, or under its
    /// switch while its key works.
    pub(crate) fn rows(
        &self,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<BoxRow> {
        if self.is_blank(cx) {
            return Vec::new();
        }
        let status = self.status(cx);
        let own_row = self.has_own_row(cx);
        let field = (own_row || self.needs_key(cx)).then(|| self.field_row(theme, cx));
        let mut parts = Vec::new();
        if status == BridgeDiscogsTokenStatus::Rejected || self.was_rejected {
            let strings = self.parts.strings.read(cx);
            let title: SharedString =
                text!(strings, Localizable, "Invalid key").into_owned().into();
            let notice = GpuiNotice::new(
                "discogs-key-invalid",
                NoticeHeading::Line(title),
                StatusTone::Danger,
                NoticeLook::Filled(Default::default()),
            );
            parts.push(NestedPart::Content(notice.element(theme, strings, cx)));
        }
        if status == BridgeDiscogsTokenStatus::Unvalidated {
            parts.push(NestedPart::Content(self.unchecked_notice(theme, cx)));
        }
        let strings = self.parts.strings.read(cx);
        if self.runs() {
            let checking: SharedString =
                text!(strings, Localizable, "Checking the key with Discogs…").into_owned().into();
            let spinner = GpuiSpinner::new(checking, theme).sized(px(12.));
            parts.push(NestedPart::Content(spinner.into_any_element()));
        }
        if let Some(error) = &self.save_error {
            let notice = FailureNotice {
                id: "discogs-key-save-failed",
                title: None,
                error,
                look: NoticeLook::Filled(Default::default()),
                retry: None,
                details_focus: self.details_focus.clone(),
            };
            parts.push(NestedPart::Content(notice.element(
                self.parts.presentations.downgrade(),
                &self.parts.strings,
                theme,
                cx,
            )));
        }
        if let Some(error) = self.read_error.clone() {
            let key = cx.weak_entity();
            let notice = FailedReadNotice {
                id: "discogs-key-read-failed",
                error,
                retry: std::rc::Rc::new(move |window, cx| {
                    // A released key belongs to a pane that closed.
                    key.update_unless_released(cx, |key, cx| {
                        key.read_error = None;
                        key.read_key(false, window, cx);
                        cx.notify();
                    });
                }),
            };
            parts.push(NestedPart::Content(notice.element(
                &self.parts.presentations,
                &self.parts.strings,
                theme,
                window,
                cx,
            )));
        }
        let mut rows = Vec::new();
        match field {
            Some(field) if own_row => {
                let direction = TextDirection::translated(self.parts.strings.read(cx));
                rows.push(BoxRow::Control(field.element(direction, theme, cx).into_any_element()));
            }
            Some(field) => parts.insert(0, NestedPart::Field(field)),
            None => {}
        }
        if !parts.is_empty() {
            rows.push(BoxRow::Nested(GpuiNested { parts }));
        }
        rows
    }

    /// The field and Save.
    fn field_row(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> GpuiFieldRow {
        let strings = self.parts.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let save: SharedString = text!(strings, Localizable, "Save").into_owned().into();
        let enabled = self.has_draft && !self.runs();
        let key = cx.weak_entity();
        let save =
            GpuiButton::new(ButtonKind::FieldAction, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("discogs-key-save", save, &self.save_focus).enabled(enabled),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| {
                        // The button of a closed pane is not on screen.
                        key.update_unless_released(cx, |key, cx| key.save(window, cx));
                    },
                    cx,
                );
        let field = GpuiTextField { label: None, editor: self.field.clone(), note: None }
            .element(None, direction, theme, cx);
        let label = if self.has_own_row(cx) {
            let strings = self.parts.strings.read(cx);
            let text = text!(strings, Localizable, "Discogs key").into_owned().into();
            FieldRowLabel::Shown { text, width: LABEL_WIDTH }
        } else {
            FieldRowLabel::Hidden
        };
        GpuiFieldRow { label, field, after: Some(save) }
    }

    /// That the saved key has not been checked, with Check now.
    fn unchecked_notice(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> gpui::AnyElement {
        let strings = self.parts.strings.read(cx);
        let title: SharedString =
            text!(strings, Localizable, "Key not checked").into_owned().into();
        let advice: SharedString =
            text!(strings, Localizable, "Your key is saved.").into_owned().into();
        let check: SharedString = text!(strings, Localizable, "Check now").into_owned().into();
        let mut notice = GpuiNotice::new(
            "discogs-key-unchecked",
            NoticeHeading::Titled { title, advice: Some(advice), listed: Vec::new() },
            StatusTone::Warning,
            NoticeLook::Filled(Default::default()),
        );
        let key = cx.weak_entity();
        notice.action = Some(
            NoticeAction::new(
                Control::new("discogs-check-now", check, &self.check_focus),
                move |_, cx| {
                    // The button of a closed pane is not on screen.
                    key.update_unless_released(cx, |key, cx| key.recheck(cx));
                },
            )
            .enabled(!self.runs()),
        );
        notice.element(theme, strings, cx)
    }
}
