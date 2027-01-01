//! The Storage pane: how much this computer keeps for the library, the cache
//! and its limit, whether Unpin asks first, and the data a reset left behind.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, LocalizedFailure, ShownFileSize},
    text,
    theme::{GpuiTheme, ThemeSpace},
    BridgeCacheLimitChoice, BridgeDeviceStorage, BridgeError, HeldWhileWriting, LibraryHome,
    StorageUsage,
};
use bae_gpui_bae_kit_services::{
    DeviceStorageStore, Downloads, Library, LibrarySessionHandle, SectionLoad,
};
use bae_gpui_bae_kit_store::RingShare;
use bae_gpui_bae_kit_views::{
    control::Control, progress_indicator, view_work_counter::ViewWorkCounter, AlertButtonRole,
    AlertRequest, ButtonAction, ButtonKind, ButtonSize, ButtonTone, FailedReadNotice, GpuiButton,
    GpuiRow, GpuiSection, PopUpChoose,
};
use bae_gpui_components::{BoxRow, GpuiBox, GpuiNote, GpuiProgressRing, GpuiStorageUsage};
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement,
    Render, SharedString, Styled, Subscription, Window,
};

use crate::{
    pane_column::{control_row, pane_column},
    row_pop_up::row_pop_up,
    setting_toggle_row::SettingToggleRow,
    setting_write::{held_or, SettingWrite},
    settings_pane_parts::SettingsPaneParts,
};

pub(crate) struct GpuiSettingsStorage<H: LibrarySessionHandle> {
    parts: SettingsPaneParts,
    library: Rc<Library<H>>,
    storage: Entity<DeviceStorageStore>,
    /// Where the library is kept. The computer that keeps it plays tracks from their own files, so
    /// its cache has none, and it pins nothing and has no local releases.
    home: Entity<LibraryHome>,
    clear_focus: FocusHandle,
    limit_focus: FocusHandle,
    ask_focus: FocusHandle,
    delete_focus: FocusHandle,
    /// How far the running deletion of the old library has got.
    deleting_ring: Entity<GpuiProgressRing>,
    /// Holds `Some` alone: only the pop-up of a measurement can be chosen from.
    chosen_limit: Option<HeldWhileWriting<Option<BridgeCacheLimitChoice>>>,
    chosen_ask: Option<HeldWhileWriting<bool>>,
    _subscriptions: [Subscription; 5],
}

impl<H: LibrarySessionHandle> GpuiSettingsStorage<H> {
    /// The pane, which follows the storage until it is dropped.
    pub(crate) fn new(
        parts: SettingsPaneParts,
        library: Rc<Library<H>>,
        storage: Entity<DeviceStorageStore>,
        home: Entity<LibraryHome>,
        cx: &mut Context<Self>,
    ) -> Self {
        storage.update(cx, |storage, cx| storage.follow(cx));
        cx.on_release(|pane, cx| {
            pane.storage.update(cx, |storage, cx| drop(storage.suspend(cx)));
        })
        .detach();
        let deleting_ring = cx.new(|cx| {
            let mut ring = GpuiProgressRing::new(parts.theme.clone(), cx);
            let source = storage.read(cx).deletion_share();
            ring.show(RingShare::Followed { source, turns_without_share: true }, cx);
            ring
        });
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe(&parts.config, |_, _, cx| cx.notify()),
            cx.observe(&storage, |_, _, cx| cx.notify()),
            cx.observe(&home, |_, _, cx| cx.notify()),
        ];
        Self {
            parts,
            library,
            storage,
            home,
            clear_focus: cx.focus_handle(),
            limit_focus: cx.focus_handle(),
            ask_focus: cx.focus_handle(),
            delete_focus: cx.focus_handle(),
            deleting_ring,
            chosen_limit: None,
            chosen_ask: None,
            _subscriptions: subscriptions,
        }
    }

    fn kept_here(&self, cx: &App) -> bool {
        *self.home.read(cx) == LibraryHome::ThisComputer
    }

    fn set_cache_limit(&mut self, choice: BridgeCacheLimitChoice, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.chosen_limit,
            stored: |pane: &Self, cx| {
                pane.storage.read(cx).storage(cx).map(|storage| storage.cache_limit.choice)
            },
        };
        let write = self.storage.read(cx).set_cache_limit(choice);
        let parts = self.parts.clone();
        setting.save(self, Some(choice), "Set the cache limit", write, &parts, cx);
    }

    fn set_ask_before_unpinning(&mut self, asks: bool, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.chosen_ask,
            stored: |pane: &Self, cx| pane.parts.config.read(cx).ask_before_unpinning,
        };
        let write = self.library.downloads().set_ask_before_unpinning(asks);
        let parts = self.parts.clone();
        setting.save(self, asks, "Set ask before unpinning", write, &parts, cx);
    }

    fn clear_cache(&mut self, cx: &mut Context<Self>) {
        let command = self.storage.read(cx).clear_cache();
        self.parts.send("Clear the cache", command, cx);
    }

    /// Asks before bae deletes the old library that a reset left, which takes
    /// `bytes` on this computer.
    fn ask_to_delete(&mut self, bytes: u64, window: &mut Window, cx: &mut Context<Self>) {
        // The question stays when the window shows another pane, so its answer
        // needs no pane.
        let (storage, parts) = (self.storage.clone(), self.parts.clone());
        let delete = Rc::new(move |_: &mut Window, cx: &mut App| {
            let command =
                storage.update(cx, |storage, cx| storage.delete_data_from_before_reset(bytes, cx));
            parts.send("Delete the data from before the reset", command, cx);
        });
        let strings = self.parts.strings.read(cx);
        let size = ShownFileSize::new(bytes).text(strings);
        let alert = AlertRequest::confirmation(
            text!(strings, Localizable, "Delete the old library?").into_owned().into(),
            Some(
                text!(strings, Core, "ui.gpui.settings.storage.delete_old_message", size)
                    .into_owned()
                    .into(),
            ),
            text!(strings, Localizable, "Delete").into_owned().into(),
            AlertButtonRole::Destructive,
            strings,
            delete,
        );
        self.parts.presentations.update(cx, |stack, cx| stack.open_alert(alert, window, cx));
    }

    /// The *Cache* section: what clearing it frees, and how much it keeps.
    fn cache_section(
        &self,
        storage: &BridgeDeviceStorage,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiSection {
        let strings = self.parts.strings.read(cx);
        let title = words(text!(strings, Localizable, "Cache"));
        let pane = cx.weak_entity();
        let clear =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "settings-clear-cache",
                        words(text!(strings, Localizable, "Clear cache")),
                        &self.clear_focus,
                    )
                    .enabled(storage.can_clear_cache),
                    theme,
                    ButtonAction::Press,
                    move |_, cx| {
                        // The pane of a pressed button is open.
                        pane.update_unless_released(cx, |pane, cx| pane.clear_cache(cx));
                    },
                    cx,
                );
        let mut cached = GpuiRow::new(words(text!(strings, Localizable, "Cached files")));
        let note = match self.kept_here(cx) {
            true => text!(
                strings,
                Localizable,
                "bae keeps covers and pictures here, and downloads them again when you open them."
            ),
            false => text!(strings, Core, "ui.gpui.settings.storage.cached_files_note"),
        };
        cached.note = Some(words(note).into());
        cached.controls.push(clear);

        let keep_up_to = words(text!(strings, Localizable, "Keep up to"));
        let choices = storage
            .cache_limits
            .iter()
            .map(|limit| {
                let size = ShownFileSize::new(limit.bytes).text(strings);
                (limit.choice, SharedString::from(size))
            })
            .collect();
        let choose: PopUpChoose<BridgeCacheLimitChoice> =
            Rc::new(cx.listener(|pane, &choice, _, cx| pane.set_cache_limit(choice, cx)));
        let shown_limit = self
            .chosen_limit
            .as_ref()
            .and_then(|held| *held.value())
            .unwrap_or(storage.cache_limit.choice);
        let pop_up = row_pop_up(
            Control::new("settings-cache-limit", keep_up_to.clone(), &self.limit_focus),
            choices,
            shown_limit,
            choose,
            self.parts.presentations.clone(),
            theme,
        );
        let rows = vec![BoxRow::Row(Box::new(cached)), control_row(keep_up_to, Some(pop_up))];
        GpuiSection {
            eyebrow: None,
            title: Some(title),
            content: self.boxed(rows, theme, window, cx),
            footer: None,
        }
    }

    /// The *Pinned* section, with Ask before unpinning.
    fn pinned_section(
        &self,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiSection {
        let strings = self.parts.strings.read(cx);
        let title = words(text!(strings, Localizable, "Pinned"));
        let ask = words(text!(strings, Localizable, "Ask before unpinning"));
        let note = words(text!(strings, Core, "ui.gpui.settings.storage.unpin_note"));
        let pins = words(text!(strings, Core, "ui.gpui.settings.storage.pins_note"));
        let pane = cx.weak_entity();
        let row = SettingToggleRow {
            control: Control::new("settings-ask-before-unpinning", ask, &self.ask_focus),
            note: Some(note),
            on: held_or(&self.chosen_ask, self.parts.config.read(cx).ask_before_unpinning),
        }
        .row(
            move |asks, _, cx| {
                // The pane of a clicked switch is open.
                pane.update_unless_released(cx, |pane, cx| pane.set_ask_before_unpinning(asks, cx));
            },
            theme,
            cx,
        );
        GpuiSection {
            eyebrow: None,
            title: Some(title),
            content: self.boxed(vec![BoxRow::Row(Box::new(row))], theme, window, cx),
            footer: Some(GpuiNote(pins).element(theme, cx).into_any_element()),
        }
    }

    /// The *From before the reset* section, for the `bytes` of what is left, with its *Delete…*
    /// button, or the ring of the deletion while one runs.
    fn before_reset_section(
        &self,
        bytes: u64,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiSection {
        let strings = self.parts.strings.read(cx);
        let title = words(text!(strings, Storage, "From before the reset"));
        let pane = cx.weak_entity();
        let control = if self.storage.read(cx).deleting_before_reset().is_some() {
            // The ring follows the share itself, so the pane gives it a name alone.
            let name = words(text!(strings, Localizable, "Old library"));
            let ring = self.deleting_ring.clone();
            progress_indicator("settings-deleting-old-library", name, None, ring, cx)
        } else {
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Destructive)
                .element(
                    Control::new(
                        "settings-delete-old-library",
                        words(text!(strings, Localizable, "Delete…")),
                        &self.delete_focus,
                    ),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| {
                        // The pane of a pressed button is open.
                        pane.update_unless_released(cx, |pane, cx| {
                            pane.ask_to_delete(bytes, window, cx)
                        });
                    },
                    cx,
                )
                .into_any_element()
        };
        let mut row = GpuiRow::new(words(text!(strings, Localizable, "Old library")));
        row.note =
            Some(words(text!(strings, Core, "ui.gpui.settings.storage.old_library_note")).into());
        row.controls.push(control);
        GpuiSection {
            eyebrow: None,
            title: Some(title),
            content: self.boxed(vec![BoxRow::Row(Box::new(row))], theme, window, cx),
            footer: None,
        }
    }

    fn boxed(
        &self,
        rows: Vec<BoxRow>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let strings = self.parts.strings.read(cx);
        GpuiBox { rows, empty: None }.element(theme, strings, window, cx).into_any_element()
    }

    /// The notice of a failed measurement, with Retry when reading again can
    /// help. A cancelled read says nothing.
    fn failure_section(
        &self,
        error: &BridgeError,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<GpuiSection> {
        let error = error.display_error(self.parts.strings.read(cx))?;
        let storage = self.storage.clone();
        let notice = FailedReadNotice {
            id: "storage-failed",
            error,
            retry: Rc::new(move |_, cx| storage.update(cx, |storage, cx| storage.retry(cx))),
        }
        .element(&self.parts.presentations, &self.parts.strings, theme, window, cx);
        Some(GpuiSection {
            eyebrow: None,
            title: None,
            content: self.boxed(vec![BoxRow::Notice(notice)], theme, window, cx),
            footer: None,
        })
    }
}

impl<H: LibrarySessionHandle> Render for GpuiSettingsStorage<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let kept_here = self.kept_here(cx);
        // Before the first measurement the pane shows Pinned alone, or nothing on the computer that
        // keeps the library.
        let (storage, failure) = match self.storage.read(cx).measurement(cx) {
            SectionLoad::Loading => (None, None),
            SectionLoad::Loaded(storage) => (Some(storage.clone()), None),
            SectionLoad::Failed(error) => (None, Some(error)),
        };
        let mut sections = Vec::new();
        if let Some(error) = failure {
            sections.extend(self.failure_section(&error, theme, window, cx));
        }
        if let Some(storage) = &storage {
            let strings = self.parts.strings.read(cx);
            let usage = GpuiStorageUsage(StorageUsage::new(storage))
                .element(theme, strings, cx)
                .into_any_element();
            sections.push(GpuiSection {
                eyebrow: None,
                title: None,
                // The usage pads itself, as it does wherever it is drawn.
                content: self.boxed(vec![BoxRow::Control(usage)], theme, window, cx),
                footer: None,
            });
            sections.push(self.cache_section(storage, theme, window, cx));
        }
        if !kept_here {
            sections.push(self.pinned_section(theme, window, cx));
        }
        // The section stays while a deletion runs, whose start takes the old library off the
        // measurement.
        let before_reset = self
            .storage
            .read(cx)
            .deleting_before_reset()
            .or_else(|| storage.as_ref().and_then(|storage| storage.before_reset));
        if let Some(bytes) = before_reset {
            sections.push(self.before_reset_section(bytes, theme, window, cx));
        }
        if !kept_here {
            // Local releases' note closes the pane, under its last section.
            let strings = self.parts.strings.read(cx);
            let local = words(text!(
                strings,
                Localizable,
                "Local releases stay in your folders, and bae does not count them here."
            ));
            let local = GpuiNote(local).element(theme, cx);
            let last = sections.last_mut().expect("the pane shows Pinned here");
            last.footer = Some(
                div()
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::COMPACT)
                    .children(last.footer.take())
                    .child(local)
                    .into_any_element(),
            );
        }
        pane_column("settings-pane-storage", sections, theme, cx)
    }
}

fn words(words: std::borrow::Cow<'_, str>) -> SharedString {
    words.into_owned().into()
}
