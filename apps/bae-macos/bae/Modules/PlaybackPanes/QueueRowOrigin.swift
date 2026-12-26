import BaeKit
import BaeKitServices

/// The list that the table's rows of what's playing from were read from.
struct DrawnContext: Equatable {
    /// Names the list; nil while none is open.
    let epoch: LoadEpoch?
    /// The list's `topRowMovedBy` as the rows were read, when each row's
    /// source was its place in the list.
    let movedSince: Int
}

/// What the table tells the upcoming list about the track it can keep in place.
enum QueueTopTrack: Equatable {
    /// The first one on screen, nil while none shows, and whether the table
    /// keeps it.
    case onScreen(DrawnListPlace?, kept: Bool)
    /// The one kept at a drop whose write has not returned, which the person
    /// scrolled off screen.
    case offScreen(DrawnListPlace)
}

/// What the table's rows were made from, besides the lanes' entries.
struct QueueRowOrigin {
    /// Nil without a lane of what's playing from.
    var context: DrawnContext?
    /// The ids of the entries that drops moved.
    var dragged: Set<String>

    /// Whether `row` shows an entry that a drop moved.
    func isDragged(_ row: QueueTableRow) -> Bool {
        row.entryId.map { dragged.contains($0) } ?? false
    }

    /// The source of the row of what's playing from that the table keeps from
    /// a drop: the first one from index `top` of `rows` down that no drop
    /// moved, else the last one above it.
    func sourceKept(of rows: [QueueTableRow], from top: Int) -> Int? {
        let unmoved = { (row: QueueTableRow) in
            isDragged(row) ? nil : row.contextSource
        }
        return rows[top...].lazy.compactMap(unmoved).first
            ?? rows[..<top].reversed().lazy.compactMap(unmoved).first
    }

    /// The index in `rows` of the row kept from a drop at `source`, or of the
    /// one that took its place when the person removed it. The rows that no
    /// drop moved are in the order of their sources.
    func index(keptAt source: Int, in rows: [QueueTableRow]) -> Int? {
        rows.indices.first { index in
            !isDragged(rows[index])
                && rows[index].contextSource.map { $0 >= source } == true
        }
    }
}

/// A lane's rows while a reorder's write is out: as the drop left them.
struct HeldRows {
    var rows: [QueueTableRow]
    /// The id of the entry that the drop moved.
    let dragged: String
    /// What the table's rows of what's playing from were read from when it
    /// took the drop.
    let context: DrawnContext?
    /// The source of the row that the table keeps until the write returns,
    /// which core follows from the drop on. Nil for Up Next's rows, and with no
    /// row of what's playing from that no drop moved.
    var kept: Int?
}
