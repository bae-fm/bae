//! The track actions of a test window over a fake library, which lists, the
//! album page and the playlist page share.

use std::{rc::Rc, sync::Arc};

use bae_gpui_album_tracks::{ChooseSaveFile, TrackSaveAs};
use bae_gpui_bae_kit::{
    diagnostics::BugReports, theme::GpuiWindowTheme, BridgeCanCreatePlaylist, BridgeCountLabel,
    BridgeCreditRole, BridgeCreditsSection, BridgeDetailsCredit, BridgeNameLink, BridgePersonLink,
    BridgePlaylistCard, BridgePlaylistCover, BridgeSavePreset, BridgeSharing, BridgeTermLabel,
    BridgeTrackCredits, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{Library, LibraryProjectionStore, PlaybackStore};
use bae_gpui_bae_kit_store::{LatestStream, UnansweredCount};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_fake_core::{
    FakeAlbumCommands, FakeAppHandle, FakeLibrary, FakeOutputs, FakeStream, OwedAnswers,
};
use bae_gpui_library_kit::ListedTrackActions;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert, desktop_services::DesktopServices, drag_payload::DragSession,
    outputs::Outputs, ui_store::UiStore,
};
use bae_gpui_test_support::{panicking_bug_reports, test_strings::english};
use gpui::{App, AppContext, Entity, Window};

pub type Actions = ListedTrackActions<FakeAppHandle, FakeOutputs, FakeAlbumCommands>;

/// The actions and what they act on.
pub struct TrackActionsFixture {
    pub actions: Actions,
    pub ui: Entity<UiStore>,
    pub alert: Entity<AppErrorAlert>,
    pub library: Rc<Library<FakeAppHandle>>,
    pub projections: Entity<LibraryProjectionStore>,
    pub playback_store: Entity<PlaybackStore>,
    pub unanswered: UnansweredCount,
    pub strings: Entity<bae_gpui_bae_kit::strings::Strings>,
    /// The drags of the open library.
    pub drags: Rc<DragSession>,
}

impl TrackActionsFixture {
    /// The actions of `window`, whose menus and sheets show in `stack` and draw
    /// in `theme`, over the library `handle`.
    pub fn new(
        handle: Arc<FakeAppHandle>,
        preset: BridgeSavePreset,
        stack: Entity<Presentations>,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let alert = cx.new(AppErrorAlert::new);
        let window_id = window.window_handle().window_id();
        alert.update(cx, |alert, cx| alert.place_pending(window_id, cx));
        let ui = cx.new(|cx| UiStore::new(alert.clone(), cx));
        let unanswered = UnansweredCount::default();
        let no_file: ChooseSaveFile = Rc::new(|_, _, _, _, _| None);
        Self::over(ui, alert, unanswered, handle, preset, no_file, stack, theme, cx)
    }

    /// The actions on `ui`, whose errors `alert` shows, over the library `handle`. They count
    /// what they ask in `unanswered`, and ask `choose_file` for the file a track is saved as.
    #[expect(clippy::too_many_arguments, reason = "a window's own parts and the library's")]
    pub fn over(
        ui: Entity<UiStore>,
        alert: Entity<AppErrorAlert>,
        unanswered: UnansweredCount,
        handle: Arc<FakeAppHandle>,
        preset: BridgeSavePreset,
        choose_file: ChooseSaveFile,
        stack: Entity<Presentations>,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut App,
    ) -> Self {
        let strings = english().into_entity(cx);
        let projections = cx.new(|cx| {
            LibraryProjectionStore::new(
                unanswered.clone(),
                Rc::new(english()),
                panicking_bug_reports(),
                |error| panic!("{error}"),
                cx,
            )
        });
        // The buffered feed has its own line: these rows buffer nothing.
        let (buffered, _feed) = LatestStream::track_buffered(
            FakeStream::new(&OwedAnswers::default(), "feed_track_buffered"),
            |error, _| panic!("the buffered feed failed ({error})"),
            cx,
        );
        let playback_store = cx.new(|cx| {
            PlaybackStore::new(
                buffered,
                unanswered.clone(),
                |error| panic!("an upcoming read did not close ({error})"),
                cx,
            )
        });
        let calls = handle.outputs();
        let save_as = TrackSaveAs {
            export: handle.export(),
            outputs: cx.new(|_| Outputs::new(calls, panicking_bug_reports())),
            last_save_preset: cx.new(|_| -> BridgeSavePreset { preset }),
            open_formats: Rc::new(|_, _| panic!("no sheet opens Settings")),
            formats_failed: Rc::new(|error, _| panic!("a read of the formats failed: {error:?}")),
            choose_file,
            stack,
            theme,
            strings: strings.clone(),
        };
        let library = Rc::new(Library::new(
            handle,
            BugReports::new(Arc::new(RecordingBugReporter::default())),
        ));
        let drags = Rc::new(DragSession::default());
        let actions = ListedTrackActions::new(
            library.clone(),
            ui.clone(),
            projections.clone(),
            playback_store.clone(),
            save_as,
            LatestStream::default(),
            drags.clone(),
            unanswered.clone(),
            Rc::new(|error| panic!("{error}")),
            cx,
        );
        Self {
            actions,
            ui,
            alert,
            library,
            projections,
            playback_store,
            unanswered,
            strings,
            drags,
        }
    }
}

/// The Credits of the track `number`, on which `person` plays the piano.
pub fn credits(number: usize, person: &str) -> BridgeTrackCredits {
    BridgeTrackCredits {
        track_id: format!("track-{number}"),
        title: format!("Track Title {number}"),
        position_text: number.to_string(),
        sections: vec![BridgeCreditsSection::Musicians {
            credits: vec![BridgeDetailsCredit {
                role: BridgeCreditRole {
                    role: BridgeTermLabel::Verbatim { text: "Piano".into() },
                    qualifiers: Vec::new(),
                },
                people: vec![BridgeNameLink {
                    name: person.into(),
                    link: BridgePersonLink::Artist { id: "artist-1".into() },
                    picture: None,
                }],
                picture: None,
                tracks: None,
            }],
        }],
    }
}

/// One playlist the person owns, to which a menu can add.
pub fn playlists(library: &mut FakeLibrary) {
    library.playlists.add_targets = vec![BridgePlaylistCard {
        id: "playlist-2".into(),
        name: "Playlist Name".into(),
        sharing: BridgeSharing::Private,
        track_count: BridgeCountLabel { key: "core.library.track_count".into(), count: 1 },
        cover: BridgePlaylistCover::Single { cover: None },
    }];
    library.playlists.can_create = BridgeCanCreatePlaylist { can_create: true };
    library.playlist_write = Some(Ok(()));
}
