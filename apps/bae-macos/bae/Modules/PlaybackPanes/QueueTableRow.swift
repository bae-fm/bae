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

    /// What tells that a row in the queue is one that left it, nil for an
    /// unread row.
    var name: QueueRowName? {
        switch self {
        case .header(let lane): .heading(lane)
        case .failure: .failure
        case .entry(_, _, let entry): entry.map { .entry($0.id) }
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

/// What names a row, in whichever place of the queue it is.
enum QueueRowName: Equatable {
    case heading(BridgeQueueLane)
    case failure
    case entry(String)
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

    /// The layout as the bridge takes it.
    var bridged: BridgeQueueLayout {
        BridgeQueueLayout(
            manual: BridgeQueueLaneRows(
                start: UInt32(manualStart),
                count: UInt32(manualCount)
            ),
            context: context.map {
                BridgeQueueLaneRows(
                    start: UInt32($0.start),
                    count: UInt32($0.count)
                )
            }
        )
    }
}

/// What a drag over the queue carries.
enum QueuePayload: Equatable {
    /// A row of a lane.
    case entry(lane: BridgeQueueLane, entryId: String, trackId: String)
    /// Tracks, or albums that core orders, dragged from elsewhere in bae.
    case tracks
}

extension QueuePayload {
    /// The payload as the bridge takes it.
    var bridged: BridgeQueuePayload {
        switch self {
        case .entry(let lane, _, _): .entry(lane: lane)
        case .tracks: .tracks
        }
    }
}

extension BridgeQueueDrop {
    /// Whether the table does this drop, of a drag that started in it or
    /// elsewhere. A row of another table's drag moves no row here, and the
    /// bridge does not know which table a drag started in.
    func isTaken(startedHere: Bool) -> Bool {
        switch self {
        case .reorder: startedHere
        case .insert: true
        }
    }
}
