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
    /// lane; `id` is the entry's, nil while the list has not read it. The row
    /// of a held reorder keeps the `source` it was dragged from.
    case entry(BridgeQueueLane, source: Int, id: String?)
    /// The notice under the context lane that its read stopped.
    case failure

    /// The id of the row's entry, nil for other rows and unread ones.
    var entryId: String? {
        if case .entry(_, _, let id) = self {
            id
        }
        else {
            nil
        }
    }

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

/// What the person's drag over the queue would do if dropped at a row.
enum QueueDrop: Equatable {
    /// Move the dragged row of `lane` to index `to` among its rows.
    case reorder(lane: BridgeQueueLane, to: Int)
    /// Put tracks in the manual lane before its row `gap`.
    case insert(gap: Int)
    /// The row would stay where it is.
    case stay
}

/// Where the row that this table's drag moves is among its lane's rows.
enum QueueDraggedRow: Equatable {
    case at(Int)
    /// The table removed the row under the drag.
    case removed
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

    /// Where `lane`'s entry rows start, and how many there are; nil without
    /// the lane.
    func entries(of lane: BridgeQueueLane) -> (start: Int, count: Int)? {
        switch lane {
        case .manual: (manualStart, manualCount)
        case .context: context
        }
    }

    /// What `payload` dropped over the gap before table row `proposed` does,
    /// and the table row the drop line is drawn before; nil when the drop
    /// goes nowhere. `from` is where the dragged row is, nil for a drag that
    /// did not start in this table, which moves no row.
    func drop(
        _ payload: QueuePayload,
        from: QueueDraggedRow?,
        before proposed: Int
    ) -> (drop: QueueDrop, line: Int)? {
        let manualGap = min(max(proposed - manualStart, 0), manualCount)
        switch payload {
        case .tracks:
            guard proposed <= manualStart + manualCount else { return nil }
            return (.insert(gap: manualGap), manualStart + manualGap)
        case .entry(let lane, _, _):
            if lane == .context, proposed <= manualStart + manualCount {
                return (.insert(gap: manualGap), manualStart + manualGap)
            }
            guard let (start, count) = entries(of: lane) else { return nil }
            guard let from else { return nil }
            let gap = min(max(proposed - start, 0), count)
            let line = start + gap
            switch from {
            case .at(let index):
                guard gap != index, gap != index + 1 else {
                    return (.stay, line)
                }
                let to = gap > index ? gap - 1 : gap
                return (.reorder(lane: lane, to: to), line)
            case .removed:
                // No row's place shifts for a row that is not among them.
                return (.reorder(lane: lane, to: gap), line)
            }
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
