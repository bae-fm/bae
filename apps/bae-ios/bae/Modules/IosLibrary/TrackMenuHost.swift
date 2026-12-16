import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// What a track's menu opens over its screen: the track's Credits and the
/// playlists it can go into.
public struct TrackMenuOpener {
    /// Open the Credits sheet of the track `trackId` names.
    let credits: (_ trackId: String) -> Void
    /// Open the playlists the track `trackId` names can go into; nil while
    /// the person can make no playlist.
    let addToPlaylist: ((_ trackId: String) -> Void)?

    public init(
        credits: @escaping (_ trackId: String) -> Void,
        addToPlaylist: ((_ trackId: String) -> Void)?
    ) {
        self.credits = credits
        self.addToPlaylist = addToPlaylist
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
    private var sheet: TrackSheet?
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
                    credits: { sheet = .credits($0) },
                    addToPlaylist: canCreate.offersAddToPlaylist ? { sheet = .playlists($0) } : nil
                )
            )
        }
        .environment(\.trackMenuPresenter, presenter)
        .overlay { IosTrackMenuLayer(presenter: presenter) }
        .environmentSheet(item: $sheet) { sheet in
            switch sheet {
            case .credits(let id): TrackCreditsContainer(trackId: id)
            case .playlists(let id): AddToPlaylistSheet(trackId: id)
            }
        }
        .countsLayout(countsBody)
    }
}
