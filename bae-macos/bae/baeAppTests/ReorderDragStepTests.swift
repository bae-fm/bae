import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The person drags a row to reorder it, in the queue or in a playlist. The
/// floating copy of the row moves in AppKit from the pointer: a step of the
/// drag that leaves the drop gap where it is runs no body of the lane or the
/// list.
@MainActor
@Suite("A reorder drag's steps")
struct ReorderDragStepTests {
    private static let size = NSSize(width: 420, height: 565)
    private static let steps = 20

    /// The window's point for `y` points down the hosted view.
    private func point(_ y: CGFloat, in host: NSView) -> NSPoint {
        host.convert(NSPoint(x: 200, y: y), to: nil)
    }

    /// Views up to the scroll view's clip, none of which may cut the
    /// floating copy off where it leaves the rows.
    private func expectNoClipping(above view: NSView) {
        var ancestor = view.superview
        while let current = ancestor, !(current is NSClipView) {
            #expect(
                current.layer?.masksToBounds != true,
                "\(type(of: current)) clips the floating copy"
            )
            ancestor = current.superview
        }
    }

    /// A manual lane of `items` that `coordinator` drags.
    private static func lane(
        _ items: [BridgeQueueEntry],
        _ coordinator: QueueDragCoordinator
    ) -> QueueSection {
        QueueSection(
            title: nil,
            shuffled: false,
            count: items.count,
            itemAt: { items[$0] },
            loadEpoch: nil,
            holdRow: nil,
            acceptsExternalDrops: true,
            laneId: .manual,
            rowHover: QueueRowHover(),
            coordinator: coordinator,
            onClear: {},
            onSkipTo: { _ in },
            onRemove: { _ in },
            onReorder: { _, _, _ in true },
            onReorderFailed: { _ in },
            onInsertTracks: { _, _ in },
            onDropFailed: { _ in },
            onSetShuffle: nil,
        )
    }

    /// Presses `y` points down the hosted view and moves the pointer ten
    /// points further down. The press and each move come in turns of their
    /// own, as the window server gives them: the gesture recognizes a drag
    /// from the moves that follow the press.
    private func startDrag(
        at y: CGFloat,
        in window: NSWindow,
        host: NSView
    ) async throws {
        try HostedInput.pressed(at: point(y, in: host), in: window)
        for moved in [CGFloat(5), 10] {
            try await HostedResize.rest(window)
            try HostedInput.dragged(
                to: point(y + moved, in: host),
                in: window
            )
        }
    }

    @Test("the queue's floating row follows the pointer with no body run")
    func queueFloatingRowFollowsInAppKit() async throws {
        let items = Array(PreviewData.queueEntries.prefix(5))
        let coordinator = QueueDragCoordinator()
        let recorder = try HostedResize.counter()
        try await AppHostedView.open(
            ScrollView {
                Self.lane(items, coordinator)
            }
            .coordinateSpace(name: "queuePane")
            .environment(\.motionRecorder, recorder),
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            // Grab the second row at a point of the pane's space, as the
            // gesture does: only the distance the pointer moves from here
            // counts.
            let grab = CGPoint(x: 200, y: 300)
            coordinator.begin(
                lane: .manual,
                item: items[1],
                startSlot: 1,
                location: grab
            )
            try await SnapshotTestSupport.settle(host)
            let before = recorder.count(of: .queueSectionBody)
            // Twenty points down keep the row over its own slot, so the drop
            // gap stays where it is.
            for step in 1...Self.steps {
                coordinator.update(
                    location: CGPoint(x: grab.x, y: grab.y + CGFloat(step))
                )
                try await HostedResize.rest(window)
            }
            let reruns = recorder.count(of: .queueSectionBody) - before
            #expect(
                reruns == 0,
                "the lane's body ran \(reruns) times for \(Self.steps) steps"
            )
            // The copy moved with the pointer, in AppKit: it started at the
            // grabbed row's top, the second slot's.
            let floating = try #require(
                host.firstDescendant(ofType: FloatingRowNSView.self)
            )
            let copy = try #require(floating.subviews.first)
            expectNoClipping(above: floating)
            #expect(
                abs(
                    copy.frame.minY
                        - (QueueSection.rowHeight + CGFloat(Self.steps))
                ) < 0.5,
                "the copy stands at \(copy.frame.minY)"
            )
        }
    }

    @Test("a playlist's floating row follows the pointer with no body run")
    func playlistFloatingRowFollowsInAppKit() async throws {
        let recorder = try HostedResize.counter()
        try await HostedInApp.hosting(
            ScrollView {
                PlaylistEntryList(
                    head: PlaylistEntryListResizeTests.head(),
                    entries: PlaylistEntryListResizeTests.entries(),
                    play: { _ in },
                    remove: { _ in },
                    move: { _, _ in },
                    insert: { _, _ in }
                )
            }
            .environment(\.motionRecorder, recorder)
            .frame(maxWidth: .infinity, maxHeight: .infinity),
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            // The middle of the second row, then thirty points down: the
            // drag begins, and the row stays over its own place, so the
            // drop gap stays where it is.
            let grab = MacTrackRow.listedHeight * 1.5
            let atRest = recorder.count(of: .playlistListBody)
            try await startDrag(at: grab, in: window, host: host)
            try await Wait.until("the list to take the drag") {
                recorder.count(of: .playlistListBody) > atRest
            }
            try await SnapshotTestSupport.settle(host)
            let before = recorder.count(of: .playlistListBody)
            for step in 1...Self.steps {
                try HostedInput.dragged(
                    to: point(grab + 10 + CGFloat(step), in: host),
                    in: window
                )
                try await HostedResize.rest(window)
            }
            let reruns = recorder.count(of: .playlistListBody) - before
            #expect(
                reruns == 0,
                "the list's body ran \(reruns) times for \(Self.steps) steps"
            )
            // The copy is 30 points below where it started, the second row.
            let floating = try #require(
                host.firstDescendant(ofType: FloatingRowNSView.self)
            )
            let copy = try #require(floating.subviews.first)
            expectNoClipping(above: floating)
            #expect(
                abs(
                    copy.frame.minY
                        - (MacTrackRow.listedHeight + 10 + CGFloat(Self.steps))
                ) < 1,
                "the copy stands at \(copy.frame.minY)"
            )
            try HostedInput.released(
                at: point(grab + 10 + CGFloat(Self.steps), in: host),
                in: window
            )
        }
    }
}
