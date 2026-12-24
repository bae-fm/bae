import AlbumTracks
import BaeKit
import Foundation

/// The sizes of a queue lane's rows.
@MainActor
enum QueueRowMetrics {
    /// A row's inset from the lane's edges, and the gap under it.
    static let inset = ThemeSpace.related
    static let gap = ThemeSpace.hairline
    /// Every row's height, declared rather than measured: the table asks for
    /// the height of each of up to thousands of rows, and the upcoming list
    /// sizes its window by it.
    static let height = MacTrackRow.listedHeight + gap
}

/// One row of the queue's table.
enum QueueTableRow: Hashable {
    /// A lane's heading.
    case header(BridgeQueueLane)
    /// The row of a lane's list at `source`, in the order core stores the
    /// lane; `id` is the entry's, nil while the list has not read it.
    case entry(BridgeQueueLane, source: Int, id: String?)
    /// The notice under the context lane that its read stopped.
    case failure

    /// Whether the table keeps the same row for `other`: the same heading, the
    /// same entry, or a row that loads where it stands.
    func stands(for other: QueueTableRow) -> Bool {
        switch (self, other) {
        case (.header(let a), .header(let b)):
            return a == b
        case (.failure, .failure):
            return true
        case (.entry(let a, _, let x), .entry(let b, _, let y)):
            return a == b && (x == nil || y == nil || x == y)
        default:
            return false
        }
    }
}

/// One row of a lane moved from index `from` to slot `to`, the rest keeping
/// their order around it: the only reorder a drag makes. A lane's order while a
/// reorder's write is held is this move, read one slot at a time, so it costs
/// the same however many rows the lane has.
struct QueueRowMove: Equatable {
    let from: Int
    let to: Int
    /// The lane's row count the move was made over; a lane of another
    /// length no longer has these slots.
    let count: Int

    /// The index of the row shown at `slot`.
    func source(at slot: Int) -> Int {
        if slot == to {
            return from
        }
        if from < to, (from..<to).contains(slot) {
            return slot + 1
        }
        if to < from, ((to + 1)...from).contains(slot) {
            return slot - 1
        }
        return slot
    }
}

/// What the person's drag over the queue would do if dropped at a row.
enum QueueDrop: Equatable {
    /// Move a row of its lane to `move.to`.
    case reorder(lane: BridgeQueueLane, entryId: String, move: QueueRowMove)
    /// Put tracks in the manual lane before its row `gap`.
    case insert(gap: Int)
    /// The row would stay where it is.
    case stay
}

/// What the table's rows are made of: where each lane's entries start.
struct QueueTableLayout: Equatable {
    /// The first manual row, and how many there are.
    var manualStart: Int
    var manualCount: Int
    /// The first context row, and how many there are; nil without a context
    /// lane.
    var context: (start: Int, count: Int)?

    static func == (a: Self, b: Self) -> Bool {
        a.manualStart == b.manualStart && a.manualCount == b.manualCount
            && a.context?.start == b.context?.start
            && a.context?.count == b.context?.count
    }

    /// What `payload` dropped over the gap before table row `proposed` does,
    /// and the table row the drop line is drawn before; nil when the drop
    /// goes nowhere. `from` is the dragged row's index in its lane, nil for
    /// a drag that did not start in this table, which moves no row.
    func drop(
        _ payload: QueuePayload,
        from: Int?,
        before proposed: Int
    ) -> (drop: QueueDrop, line: Int)? {
        let manualGap = min(max(proposed - manualStart, 0), manualCount)
        switch payload {
        case .tracks:
            guard proposed <= manualStart + manualCount else { return nil }
            return (.insert(gap: manualGap), manualStart + manualGap)
        case .entry(let lane, let entryId, _):
            if lane == .context, proposed <= manualStart + manualCount {
                return (.insert(gap: manualGap), manualStart + manualGap)
            }
            let start: Int
            let count: Int
            switch lane {
            case .manual:
                (start, count) = (manualStart, manualCount)
            case .context:
                guard let context else { return nil }
                (start, count) = context
            }
            guard let from else { return nil }
            let gap = min(max(proposed - start, 0), count)
            let line = start + gap
            guard gap != from, gap != from + 1 else { return (.stay, line) }
            return (
                .reorder(
                    lane: lane,
                    entryId: entryId,
                    move: QueueRowMove(
                        from: from,
                        to: gap > from ? gap - 1 : gap,
                        count: count
                    )
                ), line
            )
        }
    }
}

/// What a drag over the queue carries.
enum QueuePayload: Equatable {
    /// A row of a lane.
    case entry(lane: BridgeQueueLane, entryId: String, trackId: String)
    /// Tracks, or albums that core orders, dragged from elsewhere in bae.
    case tracks
}
