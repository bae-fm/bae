import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import Observation

/// The tracks picked on an album's page: which rows are picked and the row a
/// shift-click extends from. This class holds only logic and uses neither
/// SwiftUI nor the bridge. Cmd-click picks or unpicks a row, shift-click
/// picks the range from the anchor, and a plain click clears the picks. Core
/// decides what the picked set plays, queues or adds, and in what order: the
/// ids go to core in no order. A view observes the pick of the track it asks
/// for and of no other, and a view's body reads the picks through `contains`.
@MainActor
@Observable
public final class PickedTracks {
    public nonisolated init() {}

    @ObservationIgnored
    private(set) var ids: Set<String> = []
    private(set) var anchorId: String?
    /// The read of the range a shift-click picks, while core reads it. Any
    /// later change to the picks cancels the read, so the picks never take
    /// in a range that core returns after they changed.
    let rangeRead = CancellableTaskSlot()

    public func contains(_ id: String) -> Bool {
        self[picked: id]
    }

    /// Whether the track `id` is picked. Observation tracks each id's key
    /// path apart, so `replace` tells a view of its own track's pick alone.
    private subscript(picked id: String) -> Bool {
        access(keyPath: \.[picked: id])
        return ids.contains(id)
    }

    /// Pick the row if it is not picked and unpick it if it is, and make it
    /// the anchor.
    public func toggle(_ id: String) {
        set(id, picked: !ids.contains(id))
    }

    /// Set the row's membership and make it the anchor.
    public func set(_ id: String, picked: Bool) {
        rangeRead.cancel()
        replace(with: picked ? ids.union([id]) : ids.subtracting([id]))
        anchorId = id
    }

    /// Pick the tracks from the anchor to `targetId`, which `readRange`
    /// reads, and keep the anchor. With no anchor, pick `targetId` alone and
    /// make it the anchor. When `readRange` fails, pick nothing and pass the
    /// error to `onFailure`.
    public func extend(
        to targetId: String,
        readRange:
            @escaping @Sendable (_ anchorId: String, _ targetId: String)
            async throws -> [String],
        counting commandCount: UnansweredCount?,
        onFailure: @escaping @MainActor (any Error) -> Void
    ) {
        guard let anchorId else {
            set(targetId, picked: true)
            return
        }
        rangeRead.replace(counting: commandCount) { [self] in
            do {
                let range = try await readRange(anchorId, targetId)
                guard !Task.isCancelled else { return }
                replace(with: ids.union(range))
            }
            catch {
                guard !Task.isCancelled else { return }
                onFailure(error)
            }
        }
    }

    public func clear() {
        rangeRead.cancel()
        replace(with: [])
        anchorId = nil
    }

    /// What a row's menu acts on: the whole set when the row is among
    /// several picked, otherwise the row alone. Opening a menu leaves the
    /// picks as they are. Menus and drags call this as they start, and it is
    /// not observed.
    public func targets(for clickedId: String) -> [String] {
        guard ids.contains(clickedId), ids.count > 1 else {
            return [clickedId]
        }
        return Array(ids)
    }

    /// Set the picks to `next`, and say that each track whose pick differs
    /// changed.
    private func replace(with next: Set<String>) {
        let changed = ids.symmetricDifference(next)
        ids = next
        for id in changed {
            withMutation(keyPath: \.[picked: id]) {}
        }
    }
}

/// What a track list does with picked tracks: what a shift-click on a row
/// picks, and what a menu on several picked tracks does, each action taking
/// the picked ids in no order. The picks themselves are the page's, in
/// `UiStore`.
public struct TrackPicking {
    /// Pick the rows from the anchor to the row `targetId`, as core reads
    /// them.
    public let onExtend: (_ targetId: String) -> Void
    public let actions: PickedTrackActions

    public init(
        onExtend: @escaping (_ targetId: String) -> Void,
        actions: PickedTrackActions
    ) {
        self.onExtend = onExtend
        self.actions = actions
    }
}

/// What a track menu does with several picked tracks, which it sends to core
/// in no order.
public struct PickedTrackActions {
    public let onPlay: ([String]) -> Void
    public let onAddNext: ([String]) -> Void
    public let onAddToQueue: ([String]) -> Void

    public init(
        onPlay: @escaping ([String]) -> Void,
        onAddNext: @escaping ([String]) -> Void,
        onAddToQueue: @escaping ([String]) -> Void
    ) {
        self.onPlay = onPlay
        self.onAddNext = onAddNext
        self.onAddToQueue = onAddToQueue
    }
}
