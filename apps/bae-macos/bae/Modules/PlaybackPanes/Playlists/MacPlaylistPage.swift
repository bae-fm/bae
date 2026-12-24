import AlbumTracks
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import LibraryKit
import MacServices
import SwiftUI

/// A playlist's page inside the side pane's Playlists tab: its picture beside
/// its name, owner and facts over Play and its ⋯ menu, then its tracks in
/// order.
struct MacPlaylistPage: View {
    @CountsBody(MacPlaylistPage.self)
    private var countsBody

    /// The playlist's head as its read last delivered it; nil until the read
    /// of the open playlist delivers it.
    let head: BridgePlaylistHead?

    @Environment(\.commandCount)
    private var commandCount
    @Environment(Library.self)
    private var library
    @Environment(UiStore.self)
    private var uiStore
    @Environment(LibraryProjectionStore.self)
    private var libraryProjections

    @State
    private var editing: EditPlaylistSheetState?
    // periphery:ignore - the alert reads it through `$deleting`, which periphery
    // does not count as a read.
    @State
    private var deleting: BridgePlaylistSummary?

    /// The width of the column the entries' numbers hang in, left of the
    /// picture's edge.
    static let numberWidth: CGFloat = 20

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: ThemeSpace.section) {
                if let head {
                    MacPlaylistHeader(
                        summary: head.summary,
                        editing: $editing,
                        deleting: $deleting
                    )
                    .equatable()
                    PlaylistEntriesSection(
                        playlistId: head.summary.card.id,
                        yours: head.summary.yours,
                        empty: head.empty
                    )
                }
                // The open playlist's read is local: nothing shows until it
                // lands.
            }
            .padding(.top, ThemeSpace.group)
            .padding(.bottom, ThemeSpace.section)
            // The margin holds the entries' numbers, which hang left of the
            // picture's edge.
            .padding(
                .horizontal,
                MacTrackRow.hang(leadWidth: Self.numberWidth)
            )
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .scrollIndicators(.never)
        .clearsPicksWhenShown()
        .sheet(item: $editing) { sheet in
            MacPlaylistsEdit(
                // While the sheet closes, it shows the error it had before
                // `editing` became nil.
                state: editing ?? sheet,
                onCancel: { editing = nil },
                onSave: { save(sheet.playlistId, name: $0, sharing: $1) }
            )
        }
        .macAlert(item: $deleting) { playlist in
            DeletePlaylistConfirmation.alert(name: playlist.card.name) {
                delete(playlist)
            }
        }
        .countsLayout(countsBody)
    }

    /// Save `name` and `sharing`, who sees it, as the playlist `playlistId`'s
    /// in one write; when the write fails, the sheet stays open and shows the
    /// error.
    private func save(
        _ playlistId: String,
        name: String,
        sharing: BridgeSharing
    ) {
        let library = library
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await library.playlistWrites.edit(
                    playlistId,
                    name,
                    sharing
                )
                editing = nil
            }
            catch {
                editing?.error = DisplayError(error)
            }
        }
    }

    /// Delete `playlist` and go back to the list when it is open. When the
    /// delete fails, show the error.
    private func delete(_ playlist: BridgePlaylistSummary) {
        let libraryProjections = libraryProjections
        let uiStore = uiStore
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await libraryProjections.deletePlaylist(playlist.card.id) {
                    uiStore.closePlaylist(playlist.card.id)
                }
            }
            catch {
                uiStore.showError(error)
            }
        }
    }
}

/// The playlist's entries, read from the store where they are drawn, so a
/// change to an entry redraws them and not the page's head. Nothing shows
/// until the entries' read delivers them.
private struct PlaylistEntriesSection: View {
    @CountsBody(PlaylistEntriesSection.self)
    private var countsBody

    /// The playlist's facts the list draws with. The section takes these and
    /// not the head, so a change to another of the head's facts, such as the
    /// name, reruns no row.
    let playlistId: String
    let yours: Bool
    let empty: Bool

    @Environment(Playback.self)
    private var playback
    @Environment(\.commandCount)
    private var commandCount
    @Environment(Library.self)
    private var library
    @Environment(UiStore.self)
    private var uiStore
    @Environment(LibraryBrowseSession.self)
    private var session
    @Environment(LibraryProjectionStore.self)
    private var libraryProjections

    var body: some View {
        Group {
            if let error = libraryProjections.playlistEntries.error {
                MacNotice(
                    title: String(localized: "Could not read your library"),
                    advice: nil,
                    error: error,
                    look: .centered,
                    action: nil
                )
            }
            else if let entries = libraryProjections.playlistEntries.value {
                PlaylistEntryList(
                    playlistId: playlistId,
                    yours: yours,
                    empty: empty,
                    entries: entries,
                    play: { entry in
                        playback.playPlaylist(
                            playlistId,
                            entry.positionId,
                            false
                        )
                    },
                    remove: { removeEntry($0) },
                    move: { await move($0, to: $1) },
                    insert: { await insert($0, at: $1) }
                )
            }
        }
        .countsLayout(countsBody)
    }

    private func removeEntry(
        _ entry: BridgePlaylistEntryRow
    ) {
        let library = library
        let uiStore = uiStore
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await library.playlistWrites.removeEntry(
                    playlistId,
                    entry.positionId
                )
            }
            catch {
                uiStore.showError(error)
            }
        }
    }

    /// Put the tracks `dropped` names at `place` in the playlist, an album's in
    /// the grid's order, and show the error when the write fails.
    private func insert(
        _ dropped: [String],
        at place: BridgeInsertPlace
    ) async {
        let library = library
        await DroppedTracks.write(
            dropped,
            order: AlbumGridOrder(session: session),
            library: library,
            uiStore: uiStore
        ) {
            try await library.playlistWrites.insertTracks(
                playlistId,
                $0,
                place
            )
        }
    }

    /// Move the entry `positionId` to `place` in the playlist, and show the
    /// error when the write fails.
    private func move(
        _ positionId: String,
        to place: BridgeEntryPlace
    ) async {
        do {
            try await library.playlistWrites.moveEntry(
                playlistId,
                positionId,
                place
            )
        }
        catch {
            uiStore.showError(error)
        }
    }
}
