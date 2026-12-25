//! Each command of the Import window stores the field with the focus first, so that core has the
//! field's text before it is asked for the command. A command whose folders core refused a change
//! to while it waited selects those folders.

use std::collections::{BTreeMap, BTreeSet};

use bae_gpui_bae_kit::{
    bridge_candidate_key_text, bridge_words::DisplayError, strings::Strings, text,
};
use bae_gpui_release_editing::ImportMappingFlow;
use bae_gpui_services::{
    commit_fields::{FieldNotStored, Stored},
    importer::{Importer, ImporterWrites},
    serial_commands::{all_stored, CommitRequest, SerialCommands},
    ui_store::UiStore,
};
use gpui::{App, Entity, Task, Window, WindowId};

use super::ImportCandidateCommands;

/// Counts the changes core has refused of one folder.
type Refused = fn(&ImporterWrites, &[u8]) -> usize;

impl<I: Importer> ImportCandidateCommands<I> {
    /// Stores the field with the focus, before a command over the folders at `keys`. Answers
    /// once the draft writes of those folders asked for before it have ended, so that what the
    /// caller asks core next comes after them: a refusal when core refused the field's text or
    /// one of those writes.
    pub(super) fn commit_and_end_editing_over(
        &self,
        keys: Vec<Vec<u8>>,
        window: WindowId,
        cx: &mut App,
    ) -> Task<Stored> {
        let refused: Refused = ImporterWrites::refused_draft_changes;
        let show_refused = self.show_refused_folders(&keys, refused, window);
        let sent = (self.send_texts)(cx);
        let writes = self.writes.clone();
        cx.spawn(async move |cx| {
            // The field has taken the request by now, so its write is among these.
            let drafts = &writes.draft_writes;
            let ahead: Vec<_> = keys.iter().map(|key| drafts.of(key).drain()).collect();
            // A refused one counts for its folder.
            let (Ok(()) | Err(FieldNotStored)) = all_stored(ahead).await;
            let text = sent.answered().await;
            if cx.update(show_refused) == 0 {
                text
            } else {
                Err(FieldNotStored)
            }
        })
    }

    /// Stores the field with the focus, before an import of the folders at `keys`. Answers once
    /// core has answered each change to what the import commits: those asked for before this
    /// call, and those the person makes while it waits, the text they type meanwhile in a field
    /// included. A refusal when core refused one of them or a field's text.
    pub(super) fn commit_and_end_editing_to_import(
        &self,
        keys: Vec<Vec<u8>>,
        window: WindowId,
        cx: &mut App,
    ) -> Task<Stored> {
        let refused: Refused = ImporterWrites::refused_changes;
        let show_refused = self.show_refused_folders(&keys, refused, window);
        let mut sent = (self.send_texts)(cx);
        let (send_texts, writes) = (self.send_texts.clone(), self.writes.clone());
        cx.spawn(async move |cx| loop {
            // Joined once the field has taken the request, this request also gets each change
            // made while it waits.
            let changes = CommitRequest::default();
            for commands in writes.of_candidates(&keys) {
                commands.join(&changes);
            }
            // The text the person typed while a folder's write or a field's was unanswered
            // may not be sent yet.
            let waits = changes.is_waiting() || sent.is_waiting();
            let text = sent.answered().await;
            // A refused one counts for its folder.
            let (Ok(()) | Err(FieldNotStored)) = changes.answered().await;
            if cx.update(&show_refused) > 0 || text.is_err() {
                return Err(FieldNotStored);
            }
            if !waits {
                return Ok(());
            }
            // A field the person went to meanwhile may have text core has not got.
            sent = cx.update(|cx| send_texts(cx));
        })
    }

    /// Stores the field with the focus, before a folder's *Combine as one release*, whose
    /// releases core alone knows. Answers once the draft writes of every folder asked for before
    /// it have ended: a refusal when core refused the field's text.
    pub(super) fn commit_and_end_editing_before_combining_folder(
        &self,
        cx: &mut App,
    ) -> Task<Stored> {
        let sent = (self.send_texts)(cx);
        let writes = self.writes.clone();
        cx.spawn(async move |_| {
            let ahead: Vec<_> =
                writes.draft_writes.all().iter().map(SerialCommands::drain).collect();
            // The command goes on over a folder whose change core refused.
            let (Ok(()) | Err(FieldNotStored)) = all_stored(ahead).await;
            sent.answered().await
        })
    }

    /// Stores the field with the focus, then runs `action`, which replaces the drafts of the
    /// folders at `keys` and answers the keys of those core did not change
    /// ([`ImportMappingFlow::replace_drafts`]). When core refused an earlier change of one of
    /// the folders or the field's text, the task `action` takes answers a refusal, and with
    /// several folders an alert says that the command did nothing.
    pub(super) fn change_drafts(
        &self,
        keys: Vec<Vec<u8>>,
        window: &Window,
        cx: &mut App,
        action: impl FnOnce(Task<Stored>, &mut App) -> Task<Vec<Vec<u8>>> + 'static,
    ) {
        let id = window.window_handle().window_id();
        let refused: Refused = ImporterWrites::refused_changes;
        let show_refused = self.show_refused_folders(&keys, refused, id);
        let several = keys.len() > 1;
        let (ui, strings) = (self.ui.clone(), self.strings.clone());
        let (send_texts, writes) = (&self.send_texts, &self.writes);
        ImportMappingFlow::replace_drafts(send_texts, writes, keys, window, cx, {
            move |earlier, cx| {
                let stored = cx.spawn(async move |cx| {
                    let text = earlier.await;
                    cx.update(|cx| {
                        let folders = show_refused(cx);
                        if text.is_ok() && folders == 0 {
                            return Ok(());
                        }
                        // The other folders' panes state no failure. Refused text and several
                        // refused folders have alerts of their own.
                        if text.is_ok() && folders == 1 && several {
                            let line = text!(
                                strings.read(cx),
                                Localizable,
                                "bae could not save a change in one of the selected folders, so it did not change the metadata of any of them."
                            )
                            .into_owned();
                            alert(&ui, line, id, cx);
                        }
                        Err(FieldNotStored)
                    })
                });
                action(stored, cx)
            }
        });
    }

    /// What a command over the folders at `keys` calls once it has waited for their changes. It
    /// selects the folders of which `refused` counts more changes than it does now, and answers
    /// how many there are. One folder's pane says why core refused its change. A selection's
    /// pane states no folder's failure, so with several folders an alert says that each has one.
    fn show_refused_folders(
        &self,
        keys: &[Vec<u8>],
        refused: Refused,
        window: WindowId,
    ) -> impl Fn(&mut App) -> usize + 'static {
        let before: BTreeMap<_, _> =
            keys.iter().map(|key| (key.clone(), refused(&self.writes, key))).collect();
        let writes = self.writes.clone();
        let selection = self.selection.clone();
        let (ui, strings): (Entity<UiStore>, Entity<Strings>) =
            (self.ui.clone(), self.strings.clone());
        move |cx| {
            let folders: BTreeSet<_> = before
                .iter()
                .filter(|(key, count)| refused(&writes, key) != **count)
                .map(|(key, _)| key.clone())
                .collect();
            if folders.is_empty() {
                return 0;
            }
            for key in &folders {
                tracing::warn!(
                    "A change to {} was not made, so the command does nothing",
                    bridge_candidate_key_text(key.clone())
                );
            }
            let count = folders.len();
            // The selection reports why when core refuses these keys.
            selection.update(cx, |selection, cx| selection.select_only(folders, cx));
            if count > 1 {
                let line = text!(
                    strings.read(cx),
                    Localizable,
                    "bae could not save a change in each of the selected folders, so it did not continue. Select a folder by itself to check it."
                )
                .into_owned();
                alert(&ui, line, window, cx);
            }
            count
        }
    }
}

fn alert(ui: &Entity<UiStore>, line: String, window: WindowId, cx: &mut App) {
    ui.update(cx, |ui, cx| ui.show_error(window, DisplayError::new(line), None, cx));
}
