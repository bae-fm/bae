import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import AlbumTracks
@testable import MacComponents
@testable import MacServices
@testable import PlaybackPanes
@testable import Playlists
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The person drags a row to reorder it, in the queue or in a playlist. The
/// floating copy of the row moves in AppKit from the pointer: a step of the
/// drag that leaves the drop gap where it is runs no body of the lane or the
/// list.
@MainActor
@Suite("A reorder drag's steps")
struct ReorderDragStepTests {
    private static let size = NSSize(width: 420, height: 565)
    private static let steps = 20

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

    @Test("the queue's floating row follows the pointer with no body run")
    func queueFloatingRowFollowsInAppKit() async throws {
        let items = Array(PreviewData.queueEntries.prefix(5))
        let coordinator = QueueDragCoordinator()
        let recorder = try HostedResize.counter()
        try await AppHostedWindow.with(
            ScrollView {
                Self.lane(items, coordinator)
            }
            .coordinateSpace(name: "queuePane")
            .motionRecorder(recorder),
            in: .stores,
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
            let before = try recorder.viewWork.bodies(of: "QueueSection")
            // Twenty points down keep the row over its own slot, so the drop
            // gap stays where it is.
            for step in 1...Self.steps {
                coordinator.update(
                    location: CGPoint(x: grab.x, y: grab.y + CGFloat(step))
                )
                try await HostedResize.rest(window)
            }
            let reruns =
                try recorder.viewWork.bodies(of: "QueueSection") - before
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
        let reorder = PlaylistReorderDrag()
        let entries = PlaylistEntryListResizeTests.entries()
        let recorder = try HostedResize.counter()
        try await HostedInApp.hosting(
            ScrollView {
                PlaylistEntryList(
                    head: PlaylistEntryListResizeTests.head(),
                    entries: entries,
                    play: { _ in },
                    remove: { _ in },
                    move: { _, _ in },
                    insert: { _, _ in },
                    reorder: reorder
                )
            }
            .motionRecorder(recorder)
            .frame(maxWidth: .infinity, maxHeight: .infinity),
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            // Take hold of the middle of the second row and move ten points
            // down, then ten more in steps of half a point, as the gesture
            // does: the row's middle stays over its own place, so the drop
            // gap stays where it is.
            let grab = MacTrackRow.listedHeight * 1.5
            reorder.move(entries[1], from: grab, to: grab + 10)
            try await SnapshotTestSupport.settle(host)
            let before = try recorder.viewWork.bodies(of: "PlaylistEntryList")
            for step in 1...Self.steps {
                reorder.move(
                    entries[1],
                    from: grab,
                    to: grab + 10 + CGFloat(step) / 2
                )
                try await HostedResize.rest(window)
            }
            let reruns =
                try recorder.viewWork.bodies(of: "PlaylistEntryList") - before
            #expect(
                reruns == 0,
                "the list's body ran \(reruns) times for \(Self.steps) steps"
            )
            // The copy is 20 points below where it started, the second row.
            let floating = try #require(
                host.firstDescendant(ofType: FloatingRowNSView.self)
            )
            let copy = try #require(floating.subviews.first)
            expectNoClipping(above: floating)
            #expect(
                abs(
                    copy.frame.minY
                        - (MacTrackRow.listedHeight + 10
                            + CGFloat(Self.steps) / 2)
                ) < 1,
                "the copy stands at \(copy.frame.minY)"
            )
        }
    }
}
