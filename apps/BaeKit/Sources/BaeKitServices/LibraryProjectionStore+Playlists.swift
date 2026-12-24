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
        playlistCountDeliveries = deliveries(
            of: library.playlistReads.playlistCount(false),
            state: \.playlistsAreEmpty,
            taking: { $0 == 0 }
        )
        playlistAddTargetCountDeliveries = deliveries(
            of: library.playlistReads.playlistCount(true),
            state: \.playlistAddTargetCount
        )
        canCreatePlaylistDeliveries = deliveries(
            of: library.playlistReads.canCreatePlaylist(),
            state: \.canCreatePlaylist
        )
    }

    /// The values of `source`, each written into `state`, and each failure
    /// written over the value already shown.
    private func deliveries<Value: Equatable & Sendable>(
        of source: PulledValues<Value>,
        state: ReferenceWritableKeyPath<
            LibraryProjectionStore, LibraryProjectionState<Value>
        >
    ) -> ScreenSubscription<PulledValues<Value>> {
        deliveries(of: source, state: state, taking: { $0 })
    }

    /// What `taking` reads of each value of `source`, written into `state`
    /// when it differs from what `state` has, and each failure written over
    /// the value already shown.
    private func deliveries<Value: Sendable, Shown: Equatable & Sendable>(
        of source: PulledValues<Value>,
        state: ReferenceWritableKeyPath<
            LibraryProjectionStore, LibraryProjectionState<Shown>
        >,
        taking: @escaping @MainActor (Value) -> Shown
    ) -> ScreenSubscription<PulledValues<Value>> {
        ScreenSubscription(
            source,
            onValue: { [weak self] value in
                guard let self else { return }
                let next = LibraryProjectionState(
                    value: taking(value),
                    delivered: true
                )
                if self[keyPath: state] != next {
                    self[keyPath: state] = next
                }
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
