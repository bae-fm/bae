import BaeKit
import SwiftUI

/// The Playlists screen: one row per playlist, the person's own and the
/// ones others shared, each with its picture, name, track count and who
/// sees it, opening its page; then New playlist while the person can make
/// one. With none it says "No playlists yet" over New playlist, or with no
/// profile "Playlists appear once you have a profile". New playlist opens
/// the playlist's sheet, and the playlist it makes opens its page.
struct PlaylistsScreenContainer: View {
    let back: Text

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.openLibraryRoute)
    private var open
    @State
    private var creating = false

    var body: some View {
        IosScreen(Text("Playlists"), back: back) {
            GeometryReader { screen in
                ScrollView {
                    LiveReadContainer(open: library.playlists) { state, retry in
                        switch state {
                        case .reading:
                            EmptyView()
                        case .failed(let error):
                            DetailReadFailure(
                                title: Text("Could not load your playlists"),
                                error: error,
                                retry: retry
                            )
                        case .read(let listing):
                            content(listing)
                        }
                    }
                    .environment(\.iosScreenRemainingHeight, screen.size.height)
                }
            }
        }
        .sheet(isPresented: $creating) {
            let writes = library.playlistWrites
            PlaylistSheet(title: Text("New playlist")) { name, sharing in
                let id = try await writes.createOfPicked(name, sharing, [])
                open(.playlist(id: id))
            }
        }
    }

    @ViewBuilder
    private func content(_ listing: BridgePlaylistListing) -> some View {
        if listing.listed.isEmpty {
            if listing.canCreate {
                IosContentUnavailable(Text("No playlists yet")) { newPlaylist }
                    .iosFillsScreen()
            }
            else {
                IosContentUnavailable(Text("Playlists appear once you have a profile"))
                    .iosFillsScreen()
            }
        }
        else {
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(Array(listing.listed.enumerated()), id: \.element.id) { index, playlist in
                    IosLibraryRow(
                        title: playlist.name,
                        subtitle: FactList.joined([
                            playlist.trackCount.localizedLine, playlist.sharing.label,
                        ]),
                        art: .playlist(playlist.cover),
                        first: index == 0
                    ) {
                        open(.playlist(id: playlist.id))
                    }
                }
                if listing.canCreate {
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
