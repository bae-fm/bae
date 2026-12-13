import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// The Playlists screen: one row per playlist, the person's own and the
/// ones others shared, each with its picture, name, track count and who
/// sees it, opening its page; then New playlist while the person can make
/// one. With none it says "No playlists yet" over New playlist, or with no
/// profile "Playlists appear once you have a profile." New playlist opens
/// the playlist's sheet, and the playlist it makes opens its page.
public struct PlaylistsScreenContainer: View {
    @CountsBody(PlaylistsScreenContainer.self)
    private var countsBody

    let back: Text

    @Environment(Library.self)
    private var library
    @Environment(\.openLibraryRoute)
    private var open
    @State
    private var creating = false

    public init(
        back: Text
    ) {
        self.back = back
    }

    public var body: some View {
        IosScreen(Text("Playlists"), back: back) {
            GeometryReader { screen in
                ScrollView {
                    LiveReadContainer(open: library.playlistReads.playlists) { state, retry in
                        switch state {
                        case .reading:
                            EmptyView()
                        case .failed(let error):
                            DetailReadFailure(
                                title: Text("Could not load your playlists"),
                                error: error,
                                retry: retry
                            )
                        case .read(let list):
                            countRead(list)
                        }
                    }
                    .environment(\.iosScreenRemainingHeight, screen.size.height)
                }
            }
        }
        .environmentSheet(isPresented: $creating) {
            let writes = library.playlistWrites
            PlaylistSheet(title: Text("New playlist")) { name, sharing in
                let id = try await writes.createOfPicked(.release, name, sharing, [])
                open(.playlist(id: id))
            }
        }
        .countsLayout(countsBody)
    }

    private func countRead(_ list: [BridgePlaylistListRow]) -> some View {
        LiveReadContainer(open: { library.playlistReads.playlistCount(false) }) { state, retry in
            switch state {
            case .reading:
                EmptyView()
            case .failed(let error):
                DetailReadFailure(
                    title: Text("Could not load your playlists"),
                    error: error,
                    retry: retry
                )
            case .read(let count):
                canCreateRead(list, count: count)
            }
        }
    }

    /// The playlists with the New playlist button, which shows once the
    /// person's read of whether they can make a playlist has answered.
    private func canCreateRead(_ list: [BridgePlaylistListRow], count: UInt64) -> some View {
        LiveReadContainer(open: library.playlistReads.canCreatePlaylist) { state, retry in
            switch state {
            case .reading:
                EmptyView()
            case .failed(let error):
                DetailReadFailure(
                    title: Text("Could not load your playlists"),
                    error: error,
                    retry: retry
                )
            case .read(let canCreate):
                content(list, count: count, canCreate: canCreate)
            }
        }
    }

    @ViewBuilder
    private func content(_ list: [BridgePlaylistListRow], count: UInt64, canCreate: Bool)
        -> some View
    {
        if count == 0 {
            if canCreate {
                IosContentUnavailable(Text("No playlists yet")) { newPlaylist }
                    .iosFillsScreen()
            }
            else {
                IosContentUnavailable(Text("Playlists appear once you have a profile."))
                    .iosFillsScreen()
            }
        }
        else {
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(list, id: \.playlist.id) { row in
                    PlaylistCardRow(playlist: row.playlist) {
                        open(.playlist(id: row.playlist.id))
                    }
                }
                if canCreate {
                    newPlaylist
                        .padding(.vertical, ThemeSpace.related)
                        .padding(.horizontal, ThemeSpace.edge)
                }
            }
        }
    }

    private var newPlaylist: some View {
        IosButton(Text("New playlist"), kind: .tinted) { creating = true }
    }
}

struct PlaylistCardRow: View {
    @CountsBody(PlaylistCardRow.self)
    private var countsBody

    let playlist: BridgePlaylistCard
    let action: () -> Void

    var body: some View {
        IosLibraryRow(
            title: playlist.name,
            subtitle: FactList.joined([
                playlist.trackCount.localizedLine, playlist.sharing.label,
            ]),
            art: .playlist(playlist.cover),
            action: action
        )
        .countsLayout(countsBody)
    }
}
