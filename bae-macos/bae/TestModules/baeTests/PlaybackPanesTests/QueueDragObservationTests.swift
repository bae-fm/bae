import BaeKit
import Foundation
import Observation
import Testing

@testable import MacServices
@testable import PlaybackPanes

/// A lane's body reads the coordinator to draw the drop line, the hidden row
/// and the floating copy. A move of the pointer tells that body to run again
/// only when the gap the row would drop into changes: a move inside a slot
/// changes no observed value, since the pointer's position is read where the
/// floating row is placed, in AppKit.
@MainActor
@Suite("Queue drag observation")
struct QueueDragObservationTests {
    private static let pitch = QueueSection.rowHeight
    private static let rows = CGRect(
        x: 0,
        y: 100,
        width: 420,
        height: 5 * pitch
    )

    /// Whether an observation told its reader; the observation calls back
    /// from the thread that made the change, the main one here.
    private final class Told: @unchecked Sendable {
        var value = false
    }

    /// Everything the manual and context lanes' bodies read of a drag.
    private static func readLanes(_ coordinator: QueueDragCoordinator) {
        for lane in [BridgeQueueLane.manual, .context] {
            _ = coordinator.isDragSource(lane)
            _ = coordinator.floatingEntryId(in: lane)
            _ = coordinator.floatingRow(in: lane)
            _ = coordinator.dropGap(in: lane, count: 5)
        }
        _ = coordinator.manualInsertGap(manualCount: 5)
        _ = coordinator.isCrossLaneTargeting
        _ = coordinator.isDragging
    }

    /// Moves the pointer to `location`, and whether that told what the lanes'
    /// bodies read that it changed.
    private static func movedTellingBodies(
        _ coordinator: QueueDragCoordinator,
        to location: CGPoint
    ) -> Bool {
        let told = Told()
        withObservationTracking {
            readLanes(coordinator)
        } onChange: {
            told.value = true
        }
        coordinator.update(location: location)
        return told.value
    }

    private func dragging() -> (QueueDragCoordinator, CGPoint) {
        let coordinator = QueueDragCoordinator()
        coordinator.setRowsGeometry(.manual, frame: Self.rows, rowCount: 5)
        let grab = CGPoint(x: 200, y: Self.rows.minY + 1.5 * Self.pitch)
        coordinator.begin(
            lane: .manual,
            item: PreviewData.queueEntries[1],
            startSlot: 1,
            location: grab
        )
        return (coordinator, grab)
    }

    @Test("moves inside a slot tell no lane's body")
    func movesInsideASlotTellNothing() {
        let (coordinator, grab) = dragging()
        // Twenty points stay short of half a row, so the row stays over its
        // own slot.
        for step in 1...20 {
            let told = Self.movedTellingBodies(
                coordinator,
                to: CGPoint(x: grab.x, y: grab.y + CGFloat(step))
            )
            #expect(!told, "step \(step) told a lane's body")
        }
    }

    @Test("a move into another slot tells the lanes' bodies once")
    func moveIntoAnotherSlotTellsOnce() {
        let (coordinator, grab) = dragging()
        var told = 0
        // Fifty steps of two points carry the row from its slot over the
        // next two.
        for step in 1...50
        where Self.movedTellingBodies(
            coordinator,
            to: CGPoint(x: grab.x, y: grab.y + CGFloat(2 * step))
        ) {
            told += 1
        }
        // The line appears over the gap after the next slot, then the one
        // after, then the row is over the last slot but one.
        #expect(told <= 3, "\(told) of 50 steps told a lane's body")
        #expect(told >= 1)
    }

    @Test("a move into another slot tells no reader of the drag's lane only")
    func tabReadsAreNotToldOfTheSlot() {
        let (coordinator, grab) = dragging()
        let told = Told()
        withObservationTracking {
            _ = coordinator.isDragSource(.manual)
            _ = coordinator.isDragSource(.context)
        } onChange: {
            told.value = true
        }
        coordinator.update(
            location: CGPoint(x: grab.x, y: grab.y + 2 * Self.pitch)
        )
        #expect(!told.value, "the queue tab's body would run for the drop gap")
    }
}
