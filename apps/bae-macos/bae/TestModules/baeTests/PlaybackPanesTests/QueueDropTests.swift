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

    /// What the drag of a row of `lane` that started in the table does when
    /// dropped before table row `proposed`.
    private static func drop(
        _ lane: BridgeQueueLane,
        before proposed: Int
    ) -> (drop: QueueDrop, line: Int)? {
        layout.drop(
            .entry(lane: lane, entryId: "e0", trackId: "t0"),
            startedHere: true,
            before: proposed
        )
    }

    @Test("a manual row dropped below another names the gap under the pointer")
    func manualReorder() throws {
        let result = try #require(
            Self.drop(.manual, before: 3)
        )
        #expect(
            result.drop
                == .reorder(lane: .manual, gap: 2)
        )
        // The line is over the gap before the third row.
        #expect(result.line == 3)
    }

    @Test("a drop below a lane's rows lands at its end")
    func clampsToTheLane() throws {
        let result = try #require(
            Self.drop(.context, before: 100)
        )
        #expect(
            result.drop
                == .reorder(lane: .context, gap: 4)
        )
        #expect(result.line == 9)
    }

    @Test("a context row over the manual lane inserts its track there")
    func contextRowIntoManual() throws {
        let result = try #require(
            Self.drop(.context, before: 3)
        )
        #expect(result.drop == .insert(gap: 2))
        // Past the manual rows, over the context heading, it goes last.
        let end = try #require(
            Self.drop(.context, before: 4)
        )
        #expect(end.drop == .insert(gap: 3))
    }

    @Test("a manual row never goes into the context lane")
    func manualRowStaysInItsLane() throws {
        let result = try #require(
            Self.drop(.manual, before: 7)
        )
        #expect(
            result.drop
                == .reorder(lane: .manual, gap: 3)
        )
    }

    @Test("a queue row dragged from another table moves no row")
    func anotherTablesRow() {
        let row = QueuePayload.entry(
            lane: .manual,
            entryId: "e0",
            trackId: "t0"
        )
        #expect(
            Self.layout.drop(row, startedHere: false, before: 3) == nil
        )
    }

    @Test("tracks from elsewhere go into the manual lane only")
    func externalTracks() throws {
        let inManual = try #require(
            Self.layout.drop(.tracks, startedHere: false, before: 2)
        )
        #expect(inManual.drop == .insert(gap: 1))
        #expect(
            Self.layout.drop(.tracks, startedHere: false, before: 6) == nil
        )
    }
}
