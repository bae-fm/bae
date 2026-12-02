import BaeKit
import SwiftUI

/// A track as its menu acts on it: its id, what playback shows of it, and
/// this person's rating of it under the library's rating system.
struct MenuTrack {
    let id: String
    let display: BridgeTrackDisplay
    let rating: BridgeTrackRating

    /// The track a list row shows.
    init(_ listed: BridgeListedTrack) {
        self.init(
            id: listed.trackId,
            display: listed.display,
            rating: listed.rating
        )
    }

    init(id: String, display: BridgeTrackDisplay, rating: BridgeTrackRating) {
        self.id = id
        self.display = display
        self.rating = rating
    }

    /// The track playback names, or `nil` while none plays or the library no
    /// longer holds it.
    init?(playing state: BridgePlaybackValueState) {
        guard let id = state.trackId,
            case .library(let display, let rating)? = state.display
        else {
            return nil
        }
        self.init(id: id, display: display, rating: rating)
    }
}

/// What a track's menu does with a track that a list other than the album
/// page shows: the playlist page, the queue, History, search, a work's
/// recordings and a composer's track credits. The window installs the real
/// ones for its lists (`installsListedTrackActions`); a view drawn outside
/// the window, in a preview or a shot, gets ones that do nothing.
struct ListedTrackActions {
    /// Put the tracks, in this order, in Up next after the playing track, or
    /// at the end of the queue.
    let addNext: ([String]) -> Void
    let addToQueue: ([String]) -> Void
    /// Play the tracks picked together, which core puts in order.
    let playPicked: ([String]) -> Void
    /// The tracks picked together in the list on screen.
    let picks: PickedTracks
    /// Play the track's release from the track.
    let playRelease: (MenuTrack) -> Void
    /// Open the track's album at the track.
    let goToAlbum: (MenuTrack) -> Void
    /// Rate the track with these stars, or clear its rating with none.
    let rate: (_ trackId: String, BridgeStars?) -> Void
    /// Turn the person's heart on the track on or off, returning once the
    /// write does.
    let setHearted: (_ trackId: String, Bool) async -> Void
    /// Ask where to save the track and save it. The save stops when the
    /// window closes, and a new save replaces one still running.
    let saveAs: (String) -> Void
    /// The playlists the menu can add a track to, as the library reads them
    /// when the menu opens.
    let playlists: () -> TrackPlaylistChoices
    /// The reads and navigation of the track's Credits popover.
    let credits: AlbumDetailsReads
    let openLink: (BridgePersonLink) -> Void
    let openWork: (String) -> Void

    /// Actions that do nothing.
    static var none: ListedTrackActions {
        ListedTrackActions(
            addNext: { _ in },
            addToQueue: { _ in },
            playPicked: { _ in },
            picks: PickedTracks(),
            playRelease: { _ in },
            goToAlbum: { _ in },
            rate: { _, _ in },
            setHearted: { _, _ in },
            saveAs: { _ in },
            playlists: { .none },
            credits: AlbumDetailsReads(),
            openLink: { _ in },
            openWork: { _ in }
        )
    }
}

extension EnvironmentValues {
    /// What a list's track menu does with a track.
    @Entry
    var listedTrackActions = ListedTrackActions.none

    /// The id of the track playback names, which a list draws in the accent;
    /// nil while none plays.
    @Entry
    var playingTrackId: String?
}

extension View {
    /// Gives the lists in this view the window's track actions. The view
    /// must sit inside the environment that holds the playback, queue,
    /// library and window state the actions use.
    func installsListedTrackActions() -> some View {
        modifier(InstallsListedTrackActions())
    }
}

private struct InstallsListedTrackActions: ViewModifier {
    @Environment(Playback.self)
    private var playback
    @Environment(Queue.self)
    private var queue
    @Environment(Library.self)
    private var library
    @Environment(UiStore.self)
    private var uiStore
    @Environment(AlbumDetailsReads.self)
    private var detailsReads
    @Environment(TrackSave.self)
    private var export
    @Environment(Outputs.self)
    private var outputs
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(SettingsNavigation.self)
    private var settingsNavigation
    @Environment(\.openSettingsWindow)
    private var openSettings
    // Absent in a window that hosts lists without the library's reads.
    @Environment(LibraryProjectionStore.self)
    private var libraryProjections: LibraryProjectionStore?

    @Environment(PlaybackStore.self)
    private var playbackStore

    /// The save a menu of the window started.
    @State
    private var saves = TrackSaveTask()

    func body(content: Content) -> some View {
        content
            .environment(\.listedTrackActions, actions)
            .environment(\.playingTrackId, playbackStore.nowPlaying.trackId)
            .onDisappear { saves.cancel() }
    }

    private var actions: ListedTrackActions {
        let playback = playback
        let queue = queue
        let library = library
        let uiStore = uiStore
        let libraryProjections = libraryProjections
        let saves = saves
        let saveAs = TrackSaveAs(
            export: export,
            configStore: configStore,
            outputs: outputs,
            openFormats: { [settingsNavigation, openSettings] in
                settingsNavigation.open(.formats, present: { openSettings() })
            }
        )
        return ListedTrackActions(
            addNext: { queue.addNext($0) },
            addToQueue: { queue.addToQueue($0) },
            playPicked: { playback.playPickedTracks($0) },
            picks: uiStore.pickedTracks,
            playRelease: {
                playback.playRelease($0.display.releaseId, $0.id, false)
            },
            goToAlbum: {
                uiStore.navigateToAlbum(
                    $0.display.albumId,
                    trackId: $0.id,
                    releaseId: $0.display.releaseId
                )
            },
            rate: { trackId, stars in
                library.rate(
                    .track(id: trackId),
                    stars,
                    showingErrorsIn: uiStore
                )
            },
            setHearted: { trackId, hearted in
                await library.setHearted(
                    .track(id: trackId),
                    hearted,
                    showingErrorsIn: uiStore
                )
            },
            saveAs: { trackId in
                saves.start {
                    do {
                        try await saveAs.run(trackId: trackId)
                    }
                    catch is CancellationError {
                        // The window closed mid-save; the guard cleaned up.
                    }
                    catch {
                        uiStore.showError(error)
                    }
                }
            },
            playlists: {
                .of(
                    listing: libraryProjections?.playlists.value,
                    library: library,
                    uiStore: uiStore
                )
            },
            credits: detailsReads,
            openLink: { uiStore.navigate(to: $0) },
            openWork: { uiStore.navigateToWork($0) }
        )
    }
}

/// The save that one of a window's track menus started: it stops when the
/// window closes, and a new save replaces one still running.
@MainActor
final class TrackSaveTask {
    private var task: Task<Void, Never>?

    func start(_ work: @escaping @MainActor () async -> Void) {
        task?.cancel()
        task = Task { await work() }
    }

    func cancel() {
        task?.cancel()
    }
}
