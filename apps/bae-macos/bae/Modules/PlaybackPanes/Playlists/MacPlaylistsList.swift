import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import LibraryKit
import MacComponents
import MacServices
import SwiftUI

/// The side pane's Playlists tab: every playlist this device holds, each a
/// place to drop tracks, or the open playlist's page.
public struct MacPlaylistsList: View {

    public init() {}
    @CountsBody(MacPlaylistsList.self)
    private var countsBody

    @Environment(LibraryProjectionStore.self)
    private var libraryProjections
    @Environment(UiStore.self)
    private var uiStore

    public var body: some View {
        Group {
            if let playlistId = uiStore.openPlaylistId {
                MacPlaylistPage(head: openHead(playlistId))
                    // The side pane's body sets the page in from its edge.
                    .padding(.horizontal, ThemeSpace.related)
            }
            else if let list = libraryProjections.playlists.value,
                let isEmpty = libraryProjections.playlistsEmpty.value
            {
                PlaylistList(list: list, isEmpty: isEmpty)
            }
            else if let error = libraryProjections.playlists.error
                ?? libraryProjections.playlistsEmpty.error
            {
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
            activate: { [libraryProjections, uiStore] id in
                libraryProjections.activatePlaylist(id) {
                    uiStore.closePlaylist($0)
                }
            },
            deactivate: libraryProjections.deactivatePlaylist
        )
        .countsLayout(countsBody)
    }

    /// The open playlist's head as the read last delivered it, once the read
    /// has delivered that playlist.
    private func openHead(_ playlistId: String) -> BridgePlaylistHead? {
        let head = libraryProjections.playlistHead.value
        return head?.summary.card.id == playlistId ? head : nil
    }
}

/// The playlists by name, each opening its page in the pane and taking the
/// tracks dropped on it.
struct PlaylistList: View {
    @CountsBody(PlaylistList.self)
    private var countsBody

    let list: [BridgePlaylistListRow]
    /// Whether the library has no playlist, which is all the list takes of
    /// the playlists' count.
    let isEmpty: Bool

    @Environment(LibraryProjectionStore.self)
    private var libraryProjections

    var body: some View {
        Group {
            if isEmpty {
                emptyList
            }
            else {
                ScrollView {
                    LazyVStack(spacing: ThemeSpace.hairline) {
                        ForEach(list, id: \.playlist.id) { playlist in
                            PlaylistListEntry(row: playlist).equatable()
                        }
                    }
                    .padding(.horizontal, ThemeSpace.related)
                }
                .scrollIndicators(.never)
            }
        }
        .countsLayout(countsBody)
    }

    /// What the empty list says, which depends on whether the person can make
    /// a playlist: nothing until that read answers, and why when it fails.
    @ViewBuilder
    private var emptyList: some View {
        if let canCreate = libraryProjections.canCreatePlaylist.value {
            MacContentUnavailable(
                title: canCreate
                    ? "No playlists"
                    : "Playlists appear once you have a profile."
            )
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        else if let error = libraryProjections.canCreatePlaylist.error {
            MacNotice(
                title: String(localized: "Could not read your library"),
                advice: nil,
                error: error,
                look: .centered,
                action: nil
            )
        }
    }
}

/// One playlist of the list: it opens the playlist's page and takes the
/// tracks dropped on it when it is the person's own.
private struct PlaylistListEntry: View, Equatable {
    @CountsBody(PlaylistListEntry.self)
    private var countsBody

    let row: BridgePlaylistListRow

    @Environment(\.commandCount)
    private var commandCount
    @Environment(Library.self)
    private var library
    @Environment(UiStore.self)
    private var uiStore
    @Environment(LibraryBrowseSession.self)
    private var session
    /// Whether the dragged tracks are over the row.
    @State
    private var dropTargeted = false

    /// Whether the row shows what `other` shows. Its actions act through the
    /// environment's services, which stay while the list shows, so two rows of
    /// the same playlist act alike, and SwiftUI runs no body for a row whose
    /// playlist stays when the list runs its own.
    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.row == rhs.row
    }

    var body: some View {
        let playlist = row.playlist
        MacLibraryRowButton(
            playlistCover: playlist.cover,
            title: playlist.name,
            subtitle: FactList.joined([
                playlist.trackCount.localizedLine,
                playlist.sharing.label,
            ]),
            dropping: dropTargeted,
            action: { uiStore.openPlaylist(playlist.id) }
        )
        // Only the person's own playlists change.
        .dropDestination(for: String.self) { dropped, _ in
            guard row.yours, !dropped.isEmpty else { return false }
            append(dropped, to: playlist.id)
            return true
        } isTargeted: { over in
            dropTargeted = over && row.yours
        }
        .countsLayout(countsBody)
    }

    /// Add the tracks `dropped` names to the end of the playlist
    /// `playlistId`, and show why when that fails.
    private func append(_ dropped: [String], to playlistId: String) {
        let library = library
        let uiStore = uiStore
        let order = AlbumGridOrder(session: session)
        UnansweredCommand.task(counting: commandCount) {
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
