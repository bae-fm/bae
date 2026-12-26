import BaeKit
import Testing

@testable import PlaybackPanes

@Suite("What a drag over the queue does")
struct QueueDropTests {
    @Test("a queue row dragged from another table moves no row")
    func anotherTablesRow() {
        let move = BridgeQueueDrop.reorder(lane: .manual, gap: 2, line: 3)
        #expect(!move.isTaken(startedHere: false))
    }
}
