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

/// The person drags a row to reorder it in a playlist. The floating copy of
/// the row moves in AppKit from the pointer: a step of the drag that leaves the
/// drop gap where it is runs no body of the list.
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

    @Test("a playlist's floating row follows the pointer with no body run")
    func playlistFloatingRowFollowsInAppKit() async throws {
        let reorder = PlaylistReorderDrag()
        let entries = PlaylistEntryListResizeTests.entries()
        let recorder = try HostedResize.counter()
        try await HostedInApp.hosting(
            ScrollView {
                PlaylistEntryList(
                    playlistId: PlaylistEntryListResizeTests.playlistId,
                    yours: true,
                    empty: false,
                    entries: entries,
                    play: { _ in },
                    remove: { _ in },
                    move: { _, _ in true },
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
