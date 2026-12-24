import BaeKit
import Testing

@testable import PlaybackPanes

@Suite("What a drag over the queue does")
struct QueueDropTests {
    /// A heading, three manual rows, a heading, four context rows.
    private static let layout = QueueTableLayout(
        manualStart: 1,
        manualCount: 3,
        context: (start: 5, count: 4)
    )

    /// What the drag of `lane`'s row at index `from` does when dropped
    /// before table row `proposed`.
    private static func drop(
        _ lane: BridgeQueueLane,
        from: Int,
        before proposed: Int
    ) -> (drop: QueueDrop, line: Int)? {
        layout.drop(
            .entry(lane: lane, entryId: "e\(from)", trackId: "t\(from)"),
            from: from,
            before: proposed
        )
    }

    @Test("a manual row dropped below another moves to the slot above the gap")
    func manualReorder() throws {
        let result = try #require(
            Self.drop(.manual, from: 0, before: 3)
        )
        #expect(
            result.drop
                == .reorder(
                    lane: .manual,
                    entryId: "e0",
                    move: QueueRowMove(from: 0, to: 1, count: 3)
                )
        )
        // The line is over the gap before the third row.
        #expect(result.line == 3)
    }

    @Test("a row dropped at its own place stays")
    func stays() throws {
        let above = try #require(
            Self.drop(.manual, from: 1, before: 2)
        )
        let below = try #require(
            Self.drop(.manual, from: 1, before: 3)
        )
        #expect(above.drop == .stay)
        #expect(below.drop == .stay)
    }

    @Test("a drop below a lane's rows lands at its end")
    func clampsToTheLane() throws {
        let result = try #require(
            Self.drop(.context, from: 0, before: 100)
        )
        #expect(
            result.drop
                == .reorder(
                    lane: .context,
                    entryId: "e0",
                    move: QueueRowMove(from: 0, to: 3, count: 4)
                )
        )
        #expect(result.line == 9)
    }

    @Test("a context row over the manual lane inserts its track there")
    func contextRowIntoManual() throws {
        let result = try #require(
            Self.drop(.context, from: 2, before: 3)
        )
        #expect(result.drop == .insert(gap: 2))
        // Past the manual rows, over the context heading, it goes last.
        let end = try #require(
            Self.drop(.context, from: 2, before: 4)
        )
        #expect(end.drop == .insert(gap: 3))
    }

    @Test("a manual row never goes into the context lane")
    func manualRowStaysInItsLane() throws {
        let result = try #require(
            Self.drop(.manual, from: 0, before: 7)
        )
        #expect(
            result.drop
                == .reorder(
                    lane: .manual,
                    entryId: "e0",
                    move: QueueRowMove(from: 0, to: 2, count: 3)
                )
        )
    }

    @Test("a queue row dragged from another table moves no row")
    func anotherTablesRow() {
        let row = QueuePayload.entry(
            lane: .manual,
            entryId: "e0",
            trackId: "t0"
        )
        #expect(Self.layout.drop(row, from: nil, before: 3) == nil)
    }

    @Test("tracks from elsewhere go into the manual lane only")
    func externalTracks() throws {
        let inManual = try #require(
            Self.layout.drop(.tracks, from: nil, before: 2)
        )
        #expect(inManual.drop == .insert(gap: 1))
        #expect(Self.layout.drop(.tracks, from: nil, before: 6) == nil)
    }

    @Test("a lane of rows read in another order shows each slot's source")
    func moveReadsEachSlot() {
        let down = QueueRowMove(from: 1, to: 3, count: 5)
        #expect((0..<5).map(down.source(at:)) == [0, 2, 3, 1, 4])
        let up = QueueRowMove(from: 3, to: 1, count: 5)
        #expect((0..<5).map(up.source(at:)) == [0, 3, 1, 2, 4])
    }
}
