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
public struct PlaylistsScreenContainer: View {
    @CountsBody(PlaylistsScreenContainer.self)
    private var countsBody

    let back: Text

    @Environment(Library.self)
    private var library
    @Environment(\.openLibraryRoute)
    private var open
    @State
    private var creation: Creation?
    @State
    private var creationDismissal = SheetDismissal()

    private struct Creation: Identifiable {
        let id = UUID()
    }

    public init(
        back: Text
    ) {
        self.back = back
    }

    public var body: some View {
        IosScreen(Text("Playlists"), back: back) {
            GeometryReader { screen in
                ScrollView {
                    playlistRead(library.playlistReads.playlists) { list in
                        playlistRead({ library.playlistReads.playlistCount(false) }) { count in
                            playlistRead(library.playlistReads.canCreatePlaylist) { canCreate in
                                content(list, count: count, canCreate: canCreate)
                            }
                        }
                    }
                    .environment(\.iosScreenRemainingHeight, screen.size.height)
                }
            }
        }
        .environmentSheet(item: $creation, onDismiss: creationDismissal.didDismiss) { shown in
            let writes = library.playlistWrites
            PlaylistSheet(title: Text("New playlist")) { name, sharing in
                let id = try await writes.createOfPicked(.release, name, sharing, [])
                try Task.checkCancellation()
                guard creation?.id == shown.id else { return }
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
        IosButton(Text("New playlist"), kind: .tinted) { creation = Creation() }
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
