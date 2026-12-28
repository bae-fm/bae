import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosLibrary
import IosPeople
import IosPlayback
import IosServices
import IosSettings
import IosStorage
import IosSync
import SwiftUI
import OSLog

private let logger = Logger.bae("LibraryOpenScreen")

/// An open library: its environment over the library screen and the
/// screens it pushes, the full player over them while it is open, and the
/// session's and playback's alerts over all of them. A receiver's request for
/// its code opens the pairing sheet over the library while the full player
/// is closed; the full player and its sheets show it over themselves.
public struct LibraryOpenScreen: View {
    @CountsBody(LibraryOpenScreen.self)
    private var countsBody

    let service: IosServices.AppService
    let animatesFullPlayer: Bool

    @State
    private var path: [LibraryRoute]
    @State
    private var browse: LibraryBrowse
    @State
    private var playbackScreens = PlaybackScreens()
    @Environment(BugReports.self)
    private var bugReports

    /// The library screen opens with `browse`'s view, sort and search, which
    /// the screen keeps while it shows this library, and with `path`'s
    /// screens pushed over it.
    public init(
        service: IosServices.AppService,
        animatesFullPlayer: Bool,
        browse: LibraryBrowse,
        opening path: [LibraryRoute] = []
    ) {
        _path = State(initialValue: path)
        _browse = State(initialValue: browse)
        self.service = service
        self.animatesFullPlayer = animatesFullPlayer
    }
    @Environment(\.sheetEnvironment)
    private var sheetEnvironment

    public var body: some View {
        // The destinations read the path this body drew, not the state: a
        // destination that reads the state when SwiftUI builds a pushed screen
        // sees a path that lacks the screens the push added, and a test that
        // pushes Settings, Library and Sync in one write then finds each back
        // button naming the browse title (testOpenSyncSettingsFromAFailure
        // ShowsTheSyncPage, which fails at its Library back button without
        // the copy).
        let pushed = path
        return sheetEnvironment.libraryOpen(service: service, playbackScreens: playbackScreens)
            .install(
                NavigationStack(path: $path) {
                    IosLibraryScreenContainer(browse: browse)
                        .navigationDestination(for: LibraryRoute.self) { route in
                            destination(route, over: pushed)
                        }
                }
                .readsPeople(while: $path)
                .coveredByScreenCovers()
                .modifier(IosFullPlayerContainer(animates: animatesFullPlayer))
                .overlay {
                    IosSidePauseContainer()
                    CastRefusalAlertContainer()
                    PlayFailureAlertContainer()
                    SessionAlertContainer()
                }
                .environment(\.openLibraryRoute, OpenLibraryRoute { path.append(contentsOf: $0) })
                .environment(
                    \.closeDeletedPage,
                    CloseDeletedPage { isDeletedPage in
                        if let page = path.firstIndex(where: isDeletedPage) {
                            path.removeSubrange(page...)
                        }
                    }
                )
            )
            .countsLayout(countsBody)
    }

    @ViewBuilder
    private func destination(_ route: LibraryRoute, over pushed: [LibraryRoute]) -> some View {
        let back = backLabel(to: route, over: pushed)
        switch route {
        case .album(let id): IosAlbumPage(albumId: id, back: back)
        case .albumTrack(let albumId, let releaseId, let trackId):
            IosAlbumPage(
                albumId: albumId,
                back: back,
                focus: AlbumTrackFocus(releaseId: releaseId, trackId: trackId)
            )
        case .artist(let id), .composer(let id): IosLibraryPerson(personId: id, back: back)
        case .personSection(let personId, let kind):
            PersonSectionScreen(personId: personId, kind: kind, back: back)
        case .work(let id): IosLibraryWork(workId: id, back: back).equatable()
        case .lackedAlbum(let itemId): IosLibraryLackedAlbum(itemId: itemId, back: back)
        case .lackedWork(let workKey): IosLibraryLackedWork(workKey: workKey, back: back)
        case .libraries: IosLibraryLibraries(back: back)
        case .history: IosHistoryPage(back: back)
        case .playlists: IosPlaylistsList(back: back)
        case .playlist(let id): IosPlaylistsPlaylist(playlistId: id, back: back)
        case .sync: IosSettingsSync(back: back)
        case .settings: IosSettingsList(back: back)
        case .settingsPage(let page): SettingsPageScreen(page: page, back: back)
        case .pinning: IosStoragePinning(back: back)
        case .people(let inviting): IosSettingsPeople(back: back, inviting: inviting)
        case .person(let id): IosSettingsPerson(memberId: id, back: back)
        case .devices(let adding): IosSettingsDevices(back: back, adding: adding)
        case .listeningHistory: IosSettingsListeningHistory(back: back)
        }
    }

    /// The back button's words on `route`'s screen: the view it goes back
    /// to when it is the first screen pushed over the library, else the
    /// title of the screen it goes back to, or Back for a screen with none.
    /// A route that `pushed` lacks is a bug, which this reports.
    private func backLabel(to route: LibraryRoute, over pushed: [LibraryRoute]) -> Text {
        guard let index = pushed.firstIndex(of: route) else {
            logger.reportBug(
                operation: "name a pushed screen's back button",
                detail: "the screen's route is not in the path it is drawn over",
                to: bugReports
            )
            return browse.view.title
        }
        guard index > 0 else { return browse.view.title }
        return pushed[index - 1].backTitle ?? Text("Back")
    }
}
