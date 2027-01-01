//! What the fake library answers the desktop apps' services with.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{diagnostics::BugReports, *};
use bae_gpui_bae_kit_services::{
    album_search_rows, AlbumSearchOpener, CandidateIdentifyReads, ImportAnswer,
    ImportCandidateQueries, ImportListCalls, ImportPictureReads, InvalidCandidateQueries,
    StorageManagerReads, StorageReads,
};
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_services::{desktop_services::DesktopServices, desktop_subscriptions::DesktopSources};

use super::FakeAppHandle;
use crate::{FakeAlbumCommands, FakeSettings, FakeStream};

impl DesktopServices for FakeAppHandle {
    type Outputs = crate::outputs::FakeOutputs;
    type Automation = FakeSettings;
    type SubsonicServer = FakeSettings;
    type LibraryKeeping = crate::FakeSync;
    type Export = FakeAlbumCommands;
    type CloudSyncSetup = crate::FakeSync;
    type RatingSystems = crate::FakeRatingSystems;
    type LibraryName = FakeSettings;
    type Importer = crate::FakeImporter;
    type ReleaseEditor = crate::FakeReleaseEditor;
    type ReleaseEditing = crate::FakeReleaseEditing;
    type ImportPercents = FakeStream<BridgeImportFastValueChange>;
    type TrackSaveShares = FakeStream<ShareChange>;

    fn desktop_sources(
        &self,
    ) -> DesktopSources<
        FakeStream<BridgeTransfersFastValueChange>,
        Self::ImportPercents,
        Self::TrackSaveShares,
    > {
        let sources = self.desktop.sources(
            self.settings.config.subscribe_subsonic(),
            self.settings.library.kept.subscribe(&self.settings.line),
        );
        self.storage.transfers.start_desktop(&sources);
        sources
    }

    fn import_list(&self) -> Rc<dyn ImportListCalls> {
        crate::import_list::FakeImportList::new(
            self.settings.line.clone(),
            self.settings.library.import_list.clone(),
        )
        .calls()
    }

    fn candidate_queries(&self) -> Arc<dyn ImportCandidateQueries> {
        Arc::new(crate::import_candidates::FakeImportCandidateQueries::knowing(
            self.settings.line.clone(),
            self.settings.library.candidates.clone(),
        ))
    }

    fn invalid_candidate_queries(&self) -> Arc<dyn InvalidCandidateQueries> {
        Arc::new(crate::import_candidates::FakeInvalidCandidateQueries::knowing(
            self.settings.line.clone(),
            self.settings.library.candidates.clone(),
        ))
    }

    fn storage_reads(&self) -> StorageReads {
        self.storage.reads()
    }

    fn storage_manager_reads(&self, _: BugReports) -> StorageManagerReads {
        self.storage.manager_reads()
    }

    fn release_editor(&self) -> Arc<crate::FakeReleaseEditor> {
        Arc::new(crate::FakeReleaseEditor::new(self.settings.line.clone()))
    }

    fn outputs(&self) -> Arc<Self::Outputs> {
        Arc::new(crate::outputs::FakeOutputs::new(self.settings.clone()))
    }

    fn automation(&self) -> Arc<FakeSettings> {
        self.settings.clone()
    }

    fn subsonic(&self) -> Arc<FakeSettings> {
        self.settings.clone()
    }

    fn library_keeping(&self) -> Arc<crate::FakeSync> {
        self.sync()
    }

    fn export(&self) -> Arc<FakeAlbumCommands> {
        self.album_writes.clone()
    }

    fn cloud_sync_setup(&self) -> Arc<crate::FakeSync> {
        self.sync()
    }

    fn rating_systems_calls(&self) -> Arc<crate::FakeRatingSystems> {
        self.settings.ratings.clone()
    }

    fn library_name_calls(&self) -> Arc<FakeSettings> {
        self.settings.clone()
    }

    fn importer(&self) -> Arc<crate::FakeImporter> {
        self.importer.clone()
    }

    fn release_editing(&self) -> Rc<crate::FakeReleaseEditing> {
        let line = self.settings.line.clone();
        let library = &self.settings.library;
        let given = library.release_edit.lock().expect("the fake library's release editor");
        let change = library.release_edit_change.clone();
        let editing = crate::FakeReleaseEditing::over(line, given.clone(), move |form, edit| {
            change(form, edit)
        });
        if let Some(save) = library.release_edit_save.clone() {
            editing.answer_saves(move |form, accepts| save(form, accepts));
        }
        if let Some(share) = library.release_save_share {
            editing.measure_saves(share);
        }
        if let Some(step) = library.release_edit_apply_step {
            editing.start_applies_at(step);
        }
        editing
    }

    fn identify_reads(&self) -> Rc<dyn CandidateIdentifyReads> {
        Rc::new(crate::import_candidates::FakeCandidateSearch::knowing(
            self.settings.line.clone(),
            self.settings.library.candidates.clone(),
        ))
    }

    fn import_pictures(&self) -> Rc<dyn ImportPictureReads> {
        Rc::new(crate::import_candidates::FakeImportPictures::knowing(
            self.settings.line.clone(),
            self.settings.library.candidates.clone(),
        ))
    }

    fn album_search(self: &Arc<Self>, reporter: BugReports) -> AlbumSearchOpener {
        let line = self.settings.line.clone();
        Rc::new(move |_| {
            let pages = crate::PullQueue::new(&line, "subscribe_list_page");
            pages.owe(Ok(BridgeListRows::SearchAlbums { rows: Vec::new() }));
            let pages = PulledValues::map(pages, std::convert::identity);
            album_search_rows(pages, reporter.clone())
        })
    }

    fn change_cover(&self, release: String, selection: BridgeCoverSelection) -> ImportAnswer<()> {
        let line = self.settings.line.clone();
        Box::pin(async move {
            line.write("change_cover", &format!("{release}, {selection:?}"), || Ok(())).await
        })
    }

    fn read_release_document(&self, release: String, file: String) -> ImportAnswer<String> {
        let arguments = format!("{release}, {file}");
        Box::pin(self.settings.line.call_owned("read_document", arguments, Ok(String::new())))
    }
}
