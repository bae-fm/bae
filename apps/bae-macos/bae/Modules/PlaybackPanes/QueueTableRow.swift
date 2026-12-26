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
    /// The row of a lane's list at `source`, its place when the table read it
    /// in the order core stores the lane, with the entry the row shows, nil
    /// while the list has not read it.
    /// The row that a held reorder moves keeps the `source` it was dragged
    /// from, and the one it adds has the index it was added at.
    case entry(BridgeQueueLane, source: Int, entry: BridgeQueueEntry?)
    /// The notice under the context lane that its read stopped.
    case failure

    /// The id of the row's entry, nil for other rows and unread ones.
    var entryId: String? {
        if case .entry(_, _, let entry) = self {
            entry?.id
        }
        else {
            nil
        }
    }

    /// The `source` of a row of what's playing from, nil for other rows.
    var contextSource: Int? {
        if case .entry(.context, let source, _) = self {
            source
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
            return a == b && (x == nil || y == nil || x?.id == y?.id)
        default:
            return false
        }
    }

    /// Whether the table asks the row's content for its height.
    var hasMeasuredHeight: Bool {
        switch self {
        case .entry: false
        case .header, .failure: true
        }
    }
}

/// What the person's drag over the queue would do if dropped at a row.
enum QueueDrop: Equatable {
    /// Move the dragged row of `lane` to the gap before the lane's row `gap`.
    case reorder(lane: BridgeQueueLane, gap: Int)
    /// Put tracks in the manual lane before its row `gap`.
    case insert(gap: Int)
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
    /// goes nowhere. A row of a drag that did not start in this table moves
    /// no row.
    func drop(
        _ payload: QueuePayload,
        startedHere: Bool,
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
            guard startedHere, let (start, count) = entries(of: lane) else {
                return nil
            }
            let gap = min(max(proposed - start, 0), count)
            return (.reorder(lane: lane, gap: gap), start + gap)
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
