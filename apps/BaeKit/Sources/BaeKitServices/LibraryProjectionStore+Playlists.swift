import BaeKit
import BaeKitStore
import Foundation
import os.log

private let logger = Logger.bae("LibraryProjectionStore+Playlists")

extension LibraryProjectionStore {
    /// Show the playlist `id`'s page: its head and its entries each follow it
    /// on a read of their own.
    public func activatePlaylist(_ id: String) {
        if playlistHeadReader?.id != id {
            playlistHead = LibraryProjectionState()
        }
        if playlistEntriesReader?.id != id {
            playlistEntries = LibraryProjectionState()
        }
        playlistHeadReader =
            playlistHeadReader
            ?? detailReader(
                open: library.playlistReads.playlistHead,
                state: \.playlistHead
            )
        playlistEntriesReader =
            playlistEntriesReader
            ?? detailReader(
                open: library.playlistReads.playlistEntries,
                state: \.playlistEntries
            )
        playlistHeadReader?.show(id)
        playlistEntriesReader?.show(id)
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
