import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// What a track's menu opens over its screen: the track's Credits and the
/// playlists it can go into.
public struct TrackMenuOpener: Equatable, Sendable {
    private let sheets: TrackMenuSheets
    private let canAddToPlaylist: Bool

    /// Open the Credits sheet of the track `trackId` names.
    @MainActor
    func credits(_ trackId: String) { sheets.openCredits(trackId) }

    /// Open the playlists the track `trackId` names can go into; nil while
    /// the person can make no playlist.
    @MainActor
    var addToPlaylist: ((_ trackId: String) -> Void)? {
        guard canAddToPlaylist else { return nil }
        return { sheets.openAddToPlaylist($0) }
    }

    fileprivate init(sheets: TrackMenuSheets, canAddToPlaylist: Bool) {
        self.sheets = sheets
        self.canAddToPlaylist = canAddToPlaylist
    }

    public static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.sheets === rhs.sheets && lhs.canAddToPlaylist == rhs.canAddToPlaylist
    }
}

/// The sheet a track's menu opens, keyed by the track it acts on.
private enum TrackSheet: Identifiable {
    case credits(String)
    case playlists(String)

    var id: String {
        switch self {
        case .credits(let id): "credits:\(id)"
        case .playlists(let id): "playlists:\(id)"
        }
    }
}

@MainActor
@Observable
private final class TrackMenuSheets {
    var sheet: TrackSheet?

    func openCredits(_ id: String) { sheet = .credits(id) }

    func openAddToPlaylist(_ id: String) { sheet = .playlists(id) }
}

/// A screen that shows tracks: it reads the person's playlists, and over
/// its content opens the Credits and Add to playlist sheets that a track's
/// menu asks for. It gives its content the opener that each track row needs,
/// so a row cannot appear outside a host.
public struct TrackMenuHost<Content: View>: View {
    @CountsBody(TrackMenuHost.self)
    private var countsBody

    private let content: (TrackMenuOpener) -> Content

    @Environment(Library.self)
    private var library
    @State
    private var sheets = TrackMenuSheets()
    /// The menu a long press on one of the content's rows has open.
    @State
    private var presenter = IosTrackMenuPresenter()

    public init(@ViewBuilder content: @escaping (TrackMenuOpener) -> Content) {
        self.content = content
    }

    public var body: some View {
        LiveReadContainer(open: library.playlistReads.canCreatePlaylist) { canCreate, _ in
            content(
                TrackMenuOpener(
                    sheets: sheets,
                    canAddToPlaylist: canCreate.offersAddToPlaylist
                )
            )
        }
        .environment(\.trackMenuPresenter, presenter)
        .overlay { IosTrackMenuLayer(presenter: presenter) }
        .modifier(TrackMenuSheetPresentation(sheets: sheets))
        .countsLayout(countsBody)
    }
}

private struct TrackMenuSheetPresentation: ViewModifier {
    @Bindable
    var sheets: TrackMenuSheets

    func body(content: Content) -> some View {
        content.environmentSheet(item: $sheets.sheet) { sheet in
            switch sheet {
            case .credits(let id): TrackCreditsContainer(trackId: id)
            case .playlists(let id): AddToPlaylistSheet(trackId: id)
            }
        }
    }
}
