import BaeKit
import BaeKitStore
import Foundation
import os.log

private let logger = Logger.bae("LibraryProjectionStore+Playlists")

/// The deletes that one playlist's page asked for. `playlistId` names that
/// playlist, and is nil before the pane shows one.
@MainActor
struct PlaylistPageDeletes {
    var playlistId: String?
    let deletes = PageDeletes<PlaylistPageRead>()
}

extension LibraryProjectionStore {
    /// Show the playlist `id`'s page: its head and its entries each follow it
    /// on a read of their own. `onMissing` runs with the shown playlist's id
    /// when its head answers that the library no longer holds it, so that the
    /// pane leaves the page.
    public func activatePlaylist(
        _ id: String,
        onMissing: @escaping @MainActor (String) -> Void
    ) {
        onMissingPlaylist = onMissing
        if playlistPage.playlistId != id {
            playlistPage = PlaylistPageDeletes(playlistId: id)
            playlistHead = LibraryProjectionState()
            playlistEntries = LibraryProjectionState()
        }
        playlistHeadReader =
            playlistHeadReader
            ?? playlistReader(
                .head,
                open: library.playlistReads.playlistHead,
                state: \.playlistHead
            )
        playlistEntriesReader =
            playlistEntriesReader
            ?? playlistReader(
                .entries,
                open: library.playlistReads.playlistEntries,
                state: \.playlistEntries
            )
        playlistHeadReader?.show(id)
        playlistEntriesReader?.show(id)
    }

    /// Delete the shown playlist `id`. Its page keeps showing what it showed
    /// while the delete is unanswered. A delete that succeeds calls
    /// `closePage`, which closes the page if it is still open. One that fails
    /// throws, and the page shows what its reads answered.
    public func deletePlaylist(
        _ id: String,
        closingPage closePage: () -> Void
    ) async throws {
        let delete = library.playlistWrites.delete
        try await playlistPage.deletes.delete(
            { try await delete(id) },
            closingPage: closePage
        )
    }

    public func deactivatePlaylist(_ id: String) {
        if playlistHeadReader?.id == id { playlistHeadReader?.close() }
        if playlistEntriesReader?.id == id { playlistEntriesReader?.close() }
    }

    /// Start reading every playlist, the person's own and whether they can
    /// make one, unless they are read already. Both the Playlists view and a
    /// track's Add to playlist menu need them, so the reads stay open for the
    /// library's life.
    public func activatePlaylists() {
        guard playlistDeliveries == nil else { return }
        playlistDeliveries = deliveries(
            of: library.playlistReads.playlists(),
            state: \.playlists
        )
        playlistAddTargetDeliveries = deliveries(
            of: library.playlistReads.playlistAddTargets(),
            state: \.playlistAddTargets
        )
        playlistsEmptyDeliveries = deliveries(
            of: library.playlistReads.playlistsEmpty(false),
            state: \.playlistsEmpty
        )
        playlistAddTargetsEmptyDeliveries = deliveries(
            of: library.playlistReads.playlistsEmpty(true),
            state: \.playlistAddTargetsEmpty
        )
        canCreatePlaylistDeliveries = deliveries(
            of: library.playlistReads.canCreatePlaylist(),
            state: \.canCreatePlaylist
        )
    }

    /// A read of the shown playlist's page, writing each value it delivers,
    /// and each failure over the value already shown, into `state`.
    private func playlistReader<Value: Sendable>(
        _ read: PlaylistPageRead,
        open: @escaping @Sendable () -> DetailQuery<Value>,
        state: ReferenceWritableKeyPath<
            LibraryProjectionStore, LibraryProjectionState<Value>
        >
    ) -> DetailReader<Value> {
        DetailReader(
            open: open,
            onValue: { [weak self] id, value in
                self?
                    .showOnPlaylistPage(read) { store in
                        // Only the head has no value for a playlist the library
                        // no longer holds: its entries are an empty list.
                        if read == .head, value == nil {
                            store.onMissingPlaylist?(id)
                        }
                        store[keyPath: state] = LibraryProjectionState(
                            value: value,
                            delivered: true
                        )
                    }
            },
            onError: { [weak self] _, error in
                logger.error(
                    "a playlist page read failed: \(String(reflecting: error))"
                )
                self?
                    .showOnPlaylistPage(read) { store in
                        let current = store[keyPath: state]
                        store[keyPath: state] = LibraryProjectionState(
                            value: current.value,
                            delivered: current.delivered,
                            error: DisplayError(error)
                        )
                    }
            }
        )
    }

    /// Calls `show`, which shows what `read` answered, once no delete that the
    /// playlist's page asked for is unanswered. It drops the answer when the
    /// pane shows another playlist's page by then.
    private func showOnPlaylistPage(
        _ read: PlaylistPageRead,
        _ show: @escaping @MainActor (LibraryProjectionStore) -> Void
    ) {
        let deletes = playlistPage.deletes
        deletes.show(read) { [weak self] in
            guard let self else { return }
            guard playlistPage.deletes === deletes else {
                logger.debug("dropped an answer for a replaced playlist page")
                return
            }
            show(self)
        }
    }

    /// The values of `source`, each written into `state`, and each failure
    /// written over the value already shown.
    private func deliveries<Value: Sendable>(
        of source: PulledValues<Value>,
        state: ReferenceWritableKeyPath<
            LibraryProjectionStore, LibraryProjectionState<Value>
        >
    ) -> ScreenSubscription<PulledValues<Value>> {
        ScreenSubscription(
            source,
            onValue: { [weak self] value in
                self?[keyPath: state] = LibraryProjectionState(
                    value: value,
                    delivered: true
                )
            },
            onError: { [weak self] error in
                logger.error(
                    "a playlists read failed: \(String(reflecting: error))"
                )
                guard let self else { return }
                let current = self[keyPath: state]
                self[keyPath: state] = LibraryProjectionState(
                    value: current.value,
                    delivered: current.delivered,
                    error: DisplayError(error)
                )
            }
        )
    }
}
