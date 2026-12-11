import AlbumTracks
import BaeKit
import BaeKitServices
import MacServices
import SwiftUI

/// What a track's menu does with a track that a list other than the album
/// page shows: the playlist page, the queue, History, search, a work's
/// recordings and a composer's track credits. The window installs the real
/// ones for its lists (`installsListedTrackActions`); a view drawn outside
/// the window, in a preview or a shot, gets ones that do nothing.
public struct ListedTrackActions {
    /// Put the tracks picked together in a list, which core puts in the
    /// list's order, in Up next after the playing track, or at the end of the
    /// queue.
    let addNext: (BridgeTrackList, [String]) -> Void
    let addToQueue: (BridgeTrackList, [String]) -> Void
    /// Play the tracks picked together in a list, which core puts in the
    /// list's order.
    let playPicked: (BridgeTrackList, [String]) -> Void
    /// The tracks picked together in the list on screen.
    public let picks: PickedTracks
    /// Pick the rows of a list from the last pick to the row of the track,
    /// as core reads them from the list.
    let extendPicks: (BridgeTrackList, _ targetId: String) -> Void
    /// Play the track's release from the track.
    let playRelease: (BridgeListedTrack) -> Void
    /// Open the track's album at the track.
    let goToAlbum: (BridgeListedTrack) -> Void
    /// Rate the track with these stars, or clear its rating with none.
    let rate: (_ trackId: String, BridgeStars?) -> Void
    /// Turn the person's heart on the track on or off, returning once the
    /// write does.
    let setHearted: (_ trackId: String, Bool) async -> Void
    /// Ask where to save the track and save it. The save stops when the
    /// window closes, and a new save replaces one still running.
    let saveAs: (String) -> Void
    /// The playlists the menu can add tracks picked in a list to, as the
    /// library reads them when the menu opens.
    let playlists: (BridgeTrackList) -> TrackPlaylistChoices
    /// The reads and navigation of the track's Credits popover.
    let credits: AlbumDetailsReads
    let openLink: (BridgePersonLink) -> Void
    let openWork: (String) -> Void

    /// Actions that do nothing.
    static var none: ListedTrackActions {
        ListedTrackActions(
            addNext: { _, _ in },
            addToQueue: { _, _ in },
            playPicked: { _, _ in },
            picks: PickedTracks(),
            extendPicks: { _, _ in },
            playRelease: { _ in },
            goToAlbum: { _ in },
            rate: { _, _ in },
            setHearted: { _, _ in },
            saveAs: { _ in },
            playlists: { _ in .none },
            credits: AlbumDetailsReads(),
            openLink: { _ in },
            openWork: { _ in }
        )
    }
}

extension EnvironmentValues {
    /// What a list's track menu does with a track.
    @Entry
    public var listedTrackActions = ListedTrackActions.none

}

extension View {
    /// Gives the lists in this view the window's track actions. The view
    /// must sit inside the environment that holds the playback, queue,
    /// library and window state the actions use.
    public func installsListedTrackActions() -> some View {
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

    /// The save a menu of the window started.
    @State
    private var saves = TrackSaveTask()

    func body(content: Content) -> some View {
        content
            .environment(\.listedTrackActions, actions)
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
            addNext: { queue.addPickedNext($0, $1) },
            addToQueue: { queue.addPickedToQueue($0, $1) },
            playPicked: { playback.playPickedTracks($0, $1) },
            picks: uiStore.pickedTracks,
            extendPicks: { list, targetId in
                uiStore.pickedTracks.extend(
                    to: targetId,
                    readRange: {
                        try await library.trackListReads.idsBetween(
                            list,
                            $0,
                            $1
                        )
                    },
                    onFailure: uiStore.showError
                )
            },
            playRelease: {
                playback.playRelease($0.display.releaseId, $0.trackId, false)
            },
            goToAlbum: {
                uiStore.navigateToAlbum(
                    $0.display.albumId,
                    trackId: $0.trackId,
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
            playlists: { list in
                .of(
                    targets: libraryProjections?.playlistAddTargets.value,
                    canCreate: libraryProjections?.canCreatePlaylist.value
                        == true,
                    list: list,
                    library: library,
                    uiStore: uiStore
                )
            },
            credits: detailsReads,
            openLink: { uiStore.navigate(to: $0) },
            openWork: { uiStore.openWork($0) }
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
