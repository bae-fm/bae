import BaeKit
import SwiftUI

/// The side pane's Playlists tab: every playlist this device holds, each a
/// place to drop tracks, or the open playlist's page.
struct PlaylistsContent: View {
    @Environment(LibraryProjectionStore.self)
    private var libraryProjections
    @Environment(UiStore.self)
    private var uiStore

    var body: some View {
        Group {
            if let playlistId = uiStore.openPlaylistId {
                MacPlaylistPage(
                    head: openHead(playlistId),
                    entries: openHead(playlistId) == nil
                        ? nil : libraryProjections.playlistEntries.value
                )
                // The side pane's body sets the page in from its edge.
                .padding(.horizontal, ThemeSpace.related)
            }
            else if let playlists = libraryProjections.playlists.value {
                PlaylistList(
                    playlists: playlists,
                    canCreate: libraryProjections.canCreatePlaylist.value
                        == true
                )
            }
            else if let error = libraryProjections.playlists.error {
                MacNotice(
                    title: String(localized: "Could not read your library"),
                    advice: nil,
                    error: error,
                    look: .centered,
                    action: nil
                )
            }
            else {
                // The first value is a local read; nothing shows until it
                // lands.
                Color.clear
            }
        }
        .detailRead(
            id: uiStore.openPlaylistId,
            activate: libraryProjections.activatePlaylist,
            deactivate: libraryProjections.deactivatePlaylist
        )
    }

    /// The open playlist's head as the read last delivered it, once the read
    /// has delivered that playlist.
    private func openHead(_ playlistId: String) -> BridgePlaylistHead? {
        let head = libraryProjections.playlistHead.value
        return head?.summary.id == playlistId ? head : nil
    }
}

/// The playlists by name, each opening its page in the pane and taking the
/// tracks dropped on it.
struct PlaylistList: View {
    let playlists: [BridgePlaylistSummary]
    /// Whether the person can make a playlist, which the empty list says.
    let canCreate: Bool

    @Environment(Library.self)
    private var library
    @Environment(UiStore.self)
    private var uiStore
    @Environment(LibraryBrowseSession.self)
    private var session
    /// The playlist the dragged tracks are over.
    @State
    private var dropTarget: String?

    var body: some View {
        if playlists.isEmpty {
            PlaceholderTitle(
                canCreate
                    ? "No playlists"
                    : "Playlists appear once you have a profile"
            )
        }
        else {
            ScrollView {
                LazyVStack(spacing: ThemeSpace.hairline) {
                    ForEach(playlists, id: \.id) { playlist in
                        row(playlist)
                    }
                }
                .padding(.horizontal, ThemeSpace.related)
            }
            .scrollIndicators(.never)
        }
    }

    private func row(_ playlist: BridgePlaylistSummary) -> some View {
        MacLibraryRowButton(
            playlistCover: playlist.cover,
            title: playlist.name,
            subtitle: FactList.joined([
                playlist.trackCount.localizedLine,
                playlist.sharing.label,
            ]),
            dropping: dropTarget == playlist.id,
            action: { uiStore.openPlaylist(playlist.id) }
        )
        // Only the person's own playlists change.
        .dropDestination(for: String.self) { dropped, _ in
            guard playlist.yours, !dropped.isEmpty else { return false }
            append(dropped, to: playlist.id)
            return true
        } isTargeted: { over in
            if over, playlist.yours {
                dropTarget = playlist.id
            }
            else if dropTarget == playlist.id {
                dropTarget = nil
            }
        }
    }

    /// Add the tracks `dropped` names to the end of the playlist
    /// `playlistId`, and show why when that fails.
    private func append(_ dropped: [String], to playlistId: String) {
        let library = library
        let uiStore = uiStore
        let order = AlbumGridOrder(session: session)
        Task {
            await DroppedTracks.write(
                dropped,
                order: order,
                library: library,
                uiStore: uiStore
            ) {
                try await library.playlistWrites.appendTracks(playlistId, $0)
            }
        }
    }
}
