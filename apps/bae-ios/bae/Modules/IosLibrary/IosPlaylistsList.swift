import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The Playlists screen: one row per playlist, the person's own and the
/// ones others shared, each with its picture, name, track count and who
/// sees it, opening its page; then New playlist while the person can make
/// one. With none it says "No playlists yet" over New playlist, or with no
/// profile "Playlists appear once you have a profile." New playlist opens
/// the playlist's sheet, and the playlist it makes opens its page.
public struct IosPlaylistsList: View {
    @CountsBody(IosPlaylistsList.self)
    private var countsBody

    let back: Text

    @Environment(Library.self)
    private var library
    @Environment(\.openLibraryRoute)
    private var open
    @State
    private var isCreating = false
    private var creationDismissal = SheetDismissal()

    public init(
        back: Text
    ) {
        self.back = back
    }

    public var body: some View {
        IosScreen(Text("Playlists"), back: back) {
            GeometryReader { _ in
                ScrollView {
                    playlistRead(library.playlistReads.playlists) { list in
                        playlistRead({ library.playlistReads.playlistCount(false) }) { count in
                            playlistRead(library.playlistReads.canCreatePlaylist) { canCreate in
                                content(list, count: count, canCreate: canCreate)
                            }
                        }
                    }
                    .iosFillsScrollView()
                }
            }
        }
        .environmentSheet(isPresented: $isCreating, onDismiss: creationDismissal.didDismiss) {
            let writes = library.playlistWrites
            IosPlaylistsNewPlaylist(title: Text("New playlist")) { name, sharing in
                let id = try await writes.createOfPicked(.release, name, sharing, [])
                // A sheet that closed while core made the playlist opens
                // nothing.
                guard isCreating else { return }
                creationDismissal.afterDismissal { open(.playlist(id: id)) }
            }
        }
        .countsLayout(countsBody)
    }

    private func playlistRead<Value: Sendable, Content: View>(
        _ open: @escaping () -> PulledValues<Value>,
        @ViewBuilder content: @escaping (Value) -> Content
    ) -> some View {
        LiveReadContainer(open: open) { state, retry in
            switch state {
            case .reading:
                EmptyView()
            case .failed(let error):
                DetailReadFailure(
                    title: Text("Could not load your playlists"),
                    error: error,
                    retry: retry
                )
            case .read(let value):
                content(value)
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
                    .equatable()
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
        NewPlaylistButton { isCreating = true }.equatable()
    }
}

/// The New playlist button, which an answer of the list's reads leaves as it
/// is.
private struct NewPlaylistButton: View, Equatable {
    @CountsBody(NewPlaylistButton.self)
    private var countsBody

    let action: () -> Void

    // The button shows the same whatever its action is.
    nonisolated static func == (lhs: Self, rhs: Self) -> Bool { true }

    var body: some View {
        IosButton(Text("New playlist"), kind: .tinted, action: action)
            .countsLayout(countsBody)
    }
}

struct PlaylistCardRow: View, Equatable {
    @CountsBody(PlaylistCardRow.self)
    private var countsBody

    let playlist: BridgePlaylistCard
    let action: () -> Void

    // The action is the same for the same playlist.
    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.playlist == rhs.playlist
    }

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
