use std::{future::Future, sync::Arc};

use bae_bridge_people::{
    BridgeArtistSearchResult, BridgeCatalogPeopleState, BridgeCatalogSearchState, BridgeKeptName,
    BridgeMergeCandidate, BridgeMergePreview, BridgePersonEditText, BridgePersonEditTextRequest,
    BridgePersonHead, BridgePersonMember, BridgePersonPicture, BridgePersonPictures,
    BridgePersonSectionKind, BridgePersonSections, BridgePersonShownText, BridgePersonSourceMenus,
    BridgePersonSourcePictures, BridgePersonWork, BridgeWorkReleaseSummary, BridgeWorkSections,
};
use bae_bridge_shared::{
    BridgeAlbumAppearance, BridgeLookupCatalog, BridgeTrackRow, BridgeWorkSummary,
};
use bae_gpui_bae_kit::{AppHandle, ArtworkAnalyzerCallback, BridgeError};
use bae_gpui_bae_kit::{BridgeCoverImageSource, ImageTurn};
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_bae_kit_store::{DownloadStore, OutboxStore, UnansweredCount};
use gpui::BackgroundExecutor;
use gpui::RenderImage;
use gpui::{App, Entity};

use crate::{
    BridgeListQueries, KeyedDetailQuery, LibrarySessionHandle, LibrarySessionSeed, LibrarySettings,
    PersonEditDraft, PersonEditorReads, PersonReads, PersonSources, PersonWrites, WorkPageReads,
};
use crate::{ImageContent, ImageCore, ImageRequest, ImageStore, PictureTileSource};

pub struct Library<H: LibrarySessionHandle> {
    handle: Arc<H>,
    people: Arc<H::People>,
    settings: Arc<H::Settings>,
    seed: LibrarySessionSeed,
    images: ImageStore<H>,
}

impl<H: LibrarySessionHandle> Library<H> {
    pub(crate) async fn read(
        handle: &Arc<H>,
        background: &BackgroundExecutor,
    ) -> Result<Self, BridgeError> {
        let uploads_paused = handle.get_uploads_paused().await?;
        let settings = handle.settings();
        let seed = LibrarySessionSeed::read(uploads_paused, settings.clone()).await?;
        settings.clone().get_config().await?;
        Ok(Self {
            handle: handle.clone(),
            people: handle.people(),
            settings,
            seed,
            images: ImageStore::new(handle.clone(), background.clone()),
        })
    }

    pub fn register_artwork_analyzer(&self, analyzer: Box<dyn ArtworkAnalyzerCallback>) {
        self.handle.register_artwork_analyzer(analyzer);
    }

    pub fn subscribe_members_view(&self) -> Arc<<H::Settings as LibrarySettings>::Members> {
        self.settings.subscribe_members_view()
    }

    pub fn save_playback(&self) -> impl Future<Output = Result<(), BridgeError>> + use<H> {
        let handle = self.handle.clone();
        async move { handle.save_playback().await }
    }

    pub async fn close(
        self,
        background: &BackgroundExecutor,
        closing: Option<Arc<H::Closing>>,
    ) -> Result<(), BridgeError> {
        Self::close_handle(self.handle, background, closing).await
    }

    pub(crate) async fn close_handle(
        handle: Arc<H>,
        background: &BackgroundExecutor,
        closing: Option<Arc<H::Closing>>,
    ) -> Result<(), BridgeError> {
        background.spawn(async move { handle.close_library(closing) }).await
    }
}

impl<H: LibrarySessionHandle + ImageCore> Library<H> {
    pub fn cached_image(&self, content: &ImageContent, pixels: u32) -> Option<Arc<RenderImage>> {
        self.images.cached_image(content, pixels)
    }

    pub fn request_image(
        &self,
        content: ImageContent,
        pixels: u32,
        turn: ImageTurn,
    ) -> ImageRequest<H> {
        self.images.request(content, pixels, turn)
    }

    pub fn picture_tile_source(&self, picture: BridgeCoverImageSource) -> PictureTileSource<H> {
        PictureTileSource::new(picture, self.images.clone())
    }

    pub fn unanswered_images(&self) -> usize {
        self.images.unanswered_images()
    }
}

impl Library<AppHandle> {
    pub fn storage_manager_reads(&self) -> crate::StorageManagerReads {
        crate::StorageManagerReads::bridge(self.handle.transfers())
    }

    pub fn storage_reads(&self) -> crate::StorageReads {
        crate::StorageReads::bridge(self.handle.transfers(), self.handle.albums())
    }

    pub fn downloads(&self) -> crate::Downloads {
        crate::Downloads::bridge(self.handle.transfers(), self.settings.clone())
    }

    pub fn device_storage(&self) -> crate::DeviceStorage {
        crate::DeviceStorage::bridge(self.settings.clone())
    }

    pub fn outputs(&self, host: Arc<bae_gpui_bae_kit::BridgeHost>) -> crate::Outputs {
        crate::Outputs::bridge(self.handle.transfers(), self.settings.clone(), host)
    }

    pub fn start_transfer_stores(
        &self,
        unanswered: &UnansweredCount,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &mut App,
    ) -> (Entity<DownloadStore>, Entity<OutboxStore>, crate::OutputStore) {
        crate::transfer_stores::start(
            &self.handle,
            self.seed.uploads_paused,
            unanswered,
            on_error,
            cx,
        )
    }

    pub fn rename_profile(
        &self,
        name: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + use<> {
        self.settings.clone().rename_profile(name)
    }
}

#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
impl Library<AppHandle> {
    pub fn work_counts(&self) -> (u64, u64) {
        (
            bae_gpui_bae_kit::core_work_count(self.handle.clone()),
            bae_gpui_bae_kit::undelivered_live_query_changes(self.handle.clone()),
        )
    }
}

macro_rules! work_reads {
    ($($method:ident => $value:ty),+ $(,)?) => {
        impl<H: LibrarySessionHandle> WorkPageReads for Library<H> {
            $(
                fn $method(&self, id: String) -> Result<KeyedDetailQuery<String, $value>, BridgeError> {
                    self.people.$method(id)
                }
            )+
        }
    };
}

work_reads! {
    subscribe_work_head => BridgeWorkSummary,
    subscribe_work_parts => Vec<BridgeWorkSummary>,
    subscribe_work_releases => Vec<BridgeWorkReleaseSummary>,
    subscribe_work_tracks => Vec<BridgeTrackRow>,
    subscribe_work_sections => BridgeWorkSections,
}

macro_rules! people_calls {
    (
        reads { $(fn $read:ident($($arg:ident: $ty:ty),*) -> $value:ty;)+ }
        lists { $(fn $list:ident($($list_arg:ident: $list_ty:ty),*) -> $row:ty;)+ }
        calls { $(fn $call:ident($($call_arg:ident: $call_ty:ty),*) -> $result:ty;)+ }
    ) => {
        impl<H: LibrarySessionHandle> Library<H> {
            $(
                pub fn $read(&self, $($arg: $ty),*) -> Result<$value, BridgeError> {
                    self.people.$read($($arg),*)
                }
            )+
            $(
                pub fn $list(&self, $($list_arg: $list_ty),*) -> BridgeListQueries<$row> {
                    self.people.clone().$list($($list_arg),*)
                }
            )+
            $(
                pub fn $call(&self, $($call_arg: $call_ty),*) -> impl Future<Output = Result<$result, BridgeError>> + Send + use<H> {
                    let people = self.people.clone();
                    async move { people.$call($($call_arg),*).await }
                }
            )+

            pub fn save_person(
                &self,
                id: String,
                draft: &PersonEditDraft,
                pending_name: Option<String>,
            ) -> impl Future<Output = Result<(), BridgeError>> + Send + use<H> {
                self.people.clone().save(id, draft, pending_name)
            }
        }
    };
}

people_calls! {
    reads {
        fn person_head(id: String) -> KeyedDetailQuery<String, BridgePersonHead>;
        fn person_sections(id: String, tiles_per_row: u64) -> Arc<PulledValues<BridgePersonSections>>;
        fn person_shown_text(id: String, language: String) -> Arc<PulledValues<BridgePersonShownText>>;
        fn person_edit_text(request: BridgePersonEditTextRequest) -> KeyedDetailQuery<BridgePersonEditTextRequest, BridgePersonEditText>;
        fn person_pictures(id: String) -> Arc<PulledValues<BridgePersonPictures>>;
        fn person_picture(id: String, picture_id: String) -> Arc<PulledValues<Option<BridgePersonPicture>>>;
        fn source_picture_kept(id: String, url: String) -> Arc<PulledValues<bool>>;
        fn merge_preview(id: String, other_id: String) -> Arc<PulledValues<Option<BridgeMergePreview>>>;
    }
    lists {
        fn artist_search(text: String) -> BridgeArtistSearchResult;
        fn person_albums(id: String, section: BridgePersonSectionKind) -> BridgeAlbumAppearance;
        fn person_members(id: String, section: BridgePersonSectionKind) -> BridgePersonMember;
        fn person_works(id: String) -> BridgePersonWork;
        fn merge_finder(id: String, text: String) -> BridgeMergeCandidate;
    }
    calls {
        fn source_menus(id: String, language: Option<String>) -> Arc<PulledValues<BridgePersonSourceMenus>>;
        fn source_pictures(id: String) -> Arc<PulledValues<BridgePersonSourcePictures>>;
        fn catalog_artist_search(catalog: BridgeLookupCatalog, name: String) -> Arc<PulledValues<BridgeCatalogSearchState>>;
        fn catalog_people(name: String) -> Arc<PulledValues<BridgeCatalogPeopleState>>;
        fn picture_bytes(url: String) -> Vec<u8>;
        fn keep_person_picture(id: String, bytes: Vec<u8>) -> String;
        fn set_main_person_picture(id: String, picture: String) -> ();
        fn remove_person_picture(id: String, picture: String) -> ();
        fn link_person_catalog_record(id: String, catalog: BridgeLookupCatalog, record: String) -> ();
        fn keep_person_source_picture(id: String, url: String) -> String;
        fn merge_people(id: String, other: String, kept: BridgeKeptName) -> ();
    }
}
