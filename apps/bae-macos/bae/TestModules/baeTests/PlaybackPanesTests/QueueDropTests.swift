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

    private static func entry(
        _ lane: BridgeQueueLane,
        from: Int
    ) -> QueuePayload {
        .entry(lane: lane, entryId: "e\(from)", trackId: "t\(from)", from: from)
    }

    @Test("a manual row dropped below another moves to the slot above the gap")
    func manualReorder() throws {
        let result = try #require(
            Self.layout.drop(Self.entry(.manual, from: 0), before: 3)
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
            Self.layout.drop(Self.entry(.manual, from: 1), before: 2)
        )
        let below = try #require(
            Self.layout.drop(Self.entry(.manual, from: 1), before: 3)
        )
        #expect(above.drop == .stay)
        #expect(below.drop == .stay)
    }

    @Test("a drop below a lane's rows lands at its end")
    func clampsToTheLane() throws {
        let result = try #require(
            Self.layout.drop(Self.entry(.context, from: 0), before: 100)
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
            Self.layout.drop(Self.entry(.context, from: 2), before: 3)
        )
        #expect(result.drop == .insert(gap: 2))
        // Past the manual rows, over the context heading, it goes last.
        let end = try #require(
            Self.layout.drop(Self.entry(.context, from: 2), before: 4)
        )
        #expect(end.drop == .insert(gap: 3))
    }

    @Test("a manual row never goes into the context lane")
    func manualRowStaysInItsLane() throws {
        let result = try #require(
            Self.layout.drop(Self.entry(.manual, from: 0), before: 7)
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

    @Test("tracks from elsewhere go into the manual lane only")
    func externalTracks() throws {
        let inManual = try #require(Self.layout.drop(.tracks, before: 2))
        #expect(inManual.drop == .insert(gap: 1))
        #expect(Self.layout.drop(.tracks, before: 6) == nil)
    }

    @Test("a lane of rows read in another order shows each slot's source")
    func moveReadsEachSlot() {
        let down = QueueRowMove(from: 1, to: 3, count: 5)
        #expect((0..<5).map(down.source(at:)) == [0, 2, 3, 1, 4])
        let up = QueueRowMove(from: 3, to: 1, count: 5)
        #expect((0..<5).map(up.source(at:)) == [0, 3, 1, 2, 4])
    }
}
