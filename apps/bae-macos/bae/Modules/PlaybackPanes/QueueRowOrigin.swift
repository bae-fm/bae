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
}

/// A lane's rows while a reorder's write is out: as the drop left them.
struct HeldRows {
    var rows: [QueueTableRow]
    /// The id of the entry that the drop moved.
    let dragged: String
    /// What the table's rows of what's playing from were read from when it
    /// took the drop.
    let context: DrawnContext?
}
