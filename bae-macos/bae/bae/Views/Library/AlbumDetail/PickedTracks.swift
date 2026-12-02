import Observation

/// The tracks picked on an album's page: which rows are picked and the row a
/// shift-click extends from. This class holds only logic and uses neither
/// SwiftUI nor the bridge. Cmd-click picks or unpicks a row, shift-click
/// picks the range from the anchor, and a plain click clears the picks. Core
/// decides what the picked set plays, queues or adds, and in what order: the
/// ids go to core in no order.
@Observable
final class PickedTracks {
    private(set) var ids: Set<String> = []
    private(set) var anchorId: String?
    /// The read of the range a shift-click picks, while core reads it. Any
    /// later change to the picks cancels the read, so the picks never take
    /// in a range that core returns after they changed.
    @ObservationIgnored
    private(set) var rangeRead: Task<Void, Never>?

    func contains(_ id: String) -> Bool {
        ids.contains(id)
    }

    /// Set the row's membership and make it the anchor.
    func set(_ id: String, picked: Bool) {
        rangeRead?.cancel()
        if picked {
            ids.insert(id)
        }
        else {
            ids.remove(id)
        }
        anchorId = id
    }

    /// Pick the tracks from the anchor to `targetId`, which `readRange`
    /// reads, and keep the anchor. With no anchor, pick `targetId` alone and
    /// make it the anchor. When `readRange` fails, pick nothing and pass the
    /// error to `onFailure`.
    @MainActor
    func extend(
        to targetId: String,
        readRange:
            @escaping @Sendable (_ anchorId: String, _ targetId: String)
            async throws -> [String],
        onFailure: @escaping @MainActor (any Error) -> Void
    ) {
        guard let anchorId else {
            set(targetId, picked: true)
            return
        }
        rangeRead?.cancel()
        rangeRead = Task { @MainActor in
            do {
                let range = try await readRange(anchorId, targetId)
                guard !Task.isCancelled else { return }
                ids.formUnion(range)
            }
            catch {
                guard !Task.isCancelled else { return }
                onFailure(error)
            }
        }
    }

    /// Pick the rows from the anchor to `targetId` among `order`, the ids of
    /// the list's rows in the order it shows them, and keep the anchor. With
    /// no anchor among them, pick `targetId` alone and make it the anchor.
    func extend(to targetId: String, in order: [String]) {
        guard let anchorId, let from = order.firstIndex(of: anchorId),
            let to = order.firstIndex(of: targetId)
        else {
            set(targetId, picked: true)
            return
        }
        rangeRead?.cancel()
        ids.formUnion(order[min(from, to)...max(from, to)])
    }

    func clear() {
        rangeRead?.cancel()
        ids = []
        anchorId = nil
    }

    /// What a row's menu acts on: the whole set when the row is among
    /// several picked, otherwise the row alone. Opening a menu leaves the
    /// picks as they are.
    func targets(for clickedId: String) -> [String] {
        guard ids.contains(clickedId), ids.count > 1 else {
            return [clickedId]
        }
        return Array(ids)
    }
}

extension PickedTracks {
    /// What a menu on the row `clickedId` acts on in a list that shows its rows
    /// in `order`: the picked tracks in that order when the row is among
    /// several, otherwise the row alone.
    func targets(for clickedId: String, in order: [String]) -> [String] {
        guard ids.contains(clickedId), ids.count > 1 else {
            return [clickedId]
        }
        var seen = Set<String>()
        return order.filter { ids.contains($0) && seen.insert($0).inserted }
    }
}

/// What a track list does with picked tracks: what a shift-click on a row
/// picks, and what a menu on several picked tracks does, each action taking
/// the picked ids in no order. The picks themselves are the page's, in
/// `UiStore`.
struct TrackPicking {
    /// Pick the rows from the anchor to the row `targetId`, as core reads
    /// them.
    let onExtend: (_ targetId: String) -> Void
    let onPlay: ([String]) -> Void
    let onAddNext: ([String]) -> Void
    let onAddToQueue: ([String]) -> Void
}
