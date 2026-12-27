import BaeKit
import BaeKitServices

/// The list that the table's rows of what's playing from were read from.
struct DrawnContext: Equatable {
    /// Names the list; nil while none is open.
    let epoch: LoadEpoch?
    /// The list's `topRowMovedBy` as the rows were read, when each row's
    /// source was its place in the list.
    let movedSince: Int
    /// The play that filled the rows, nil until a window of the list answers.
    let play: Int64?
}

/// What the table tells the upcoming list about the track it can keep in place.
enum QueueTopTrack: Equatable {
    /// The first one on screen, nil while none shows, and whether the table
    /// keeps it.
    case onScreen(DrawnListPlace?, kept: Bool)
    /// The one kept at a drop whose write has not returned, which the person
    /// scrolled off screen.
    case offScreen(DrawnListPlace)

    /// What `answer` says to report, with `drawn` giving a place of the lane
    /// as a place in its list.
    init(_ answer: BridgeQueueTopRow?, drawn: (UInt32) -> DrawnListPlace?) {
        switch answer {
        case .keptOnScreen(let place, _):
            self = .onScreen(drawn(place), kept: true)
        case .keptOffScreen(let place):
            self =
                drawn(place).map(Self.offScreen)
                ?? .onScreen(nil, kept: false)
        case .other(let place, let tableKeeps):
            self = .onScreen(drawn(place), kept: tableKeeps)
        case nil:
            self = .onScreen(nil, kept: false)
        }
    }
}

/// What the table's rows were made from, besides the lanes' entries.
struct QueueRowOrigin {
    /// Nil without a lane of what's playing from.
    var context: DrawnContext?
    /// The ids of the entries that drops moved.
    private(set) var dragged: Set<String>
    /// What's playing from as the rows show it, which while a move of it is
    /// out is as it was at the drop: a place with no row that no drop moved is
    /// taken. It ends at the last place with such a row.
    private(set) var lane = BridgeQueueLaneAtDrop(count: 0, taken: [])

    init(
        context: DrawnContext?,
        dragged: Set<String>,
        rows: [QueueTableRow]
    ) {
        self.context = context
        self.dragged = dragged
        lane = lane(of: rows)
    }

    /// A drop moved the entry `id`, and `rows` show it where it was dropped.
    mutating func drag(_ id: String, to rows: [QueueTableRow]) {
        dragged.insert(id)
        lane = lane(of: rows)
    }

    /// Whether `row` shows an entry that a drop moved.
    func isDragged(_ row: QueueTableRow) -> Bool {
        row.entryId.map { dragged.contains($0) } ?? false
    }

    /// The place of a row of what's playing from that no drop moved, nil for
    /// other rows.
    func place(of row: QueueTableRow) -> Int? {
        isDragged(row) ? nil : row.contextSource
    }

    /// The place to keep as a move of what's playing from goes out, which
    /// [`bridgeQueueRowToKeep`] picks from the place at the top of the screen:
    /// that of the row at index `top` of `rows`, or of the first one under it.
    func rowToKeep(of rows: [QueueTableRow], from top: Int) -> UInt32? {
        let place = rows[top...].lazy
            .compactMap { self.place(of: $0) }
            .first
        // With no such row, the top of the screen is past the lane's places.
        return bridgeQueueRowToKeep(
            lane: lane,
            top: place.map(UInt32.init) ?? lane.count
        )
    }

    /// The index in `rows` of the row of what's playing from at `place` that
    /// no drop moved.
    func index(at place: Int, in rows: [QueueTableRow]) -> Int? {
        rows.firstIndex { self.place(of: $0) == place }
    }

    /// The rows that no drop moved are in the order of their places.
    private func lane(of rows: [QueueTableRow]) -> BridgeQueueLaneAtDrop {
        var count = 0
        var taken: [UInt32] = []
        for row in rows {
            guard let place = place(of: row) else { continue }
            taken.append(contentsOf: (count..<place).lazy.map(UInt32.init))
            count = place + 1
        }
        return BridgeQueueLaneAtDrop(count: UInt32(count), taken: taken)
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
    /// The place at the drop of the row that the table keeps until the write
    /// returns, which core follows from the drop on. Nil for Up Next's rows,
    /// and with no row of what's playing from that no drop moved.
    var kept: UInt32?
}
