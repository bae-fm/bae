import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The album grid while the person opens an album's detail and closes it
/// again over the real main window, watched from outside the grid as the
/// side pane's motion test watches it (`MotionWatch`).
///
/// At each scroll place, for an album in the list's last row, one in the row
/// above it and one near the top:
/// - the scroll stays inside the content;
/// - every frame draws each card in its own row: no two cards overlap;
/// - the open album's card keeps its height on screen on every frame, or,
///   when the content's new height moves the scroll, moves between where it
///   stood before and where it stands after, and never past either.
@MainActor
@Suite("Library detail motion", .serialized)
struct LibraryDetailMotionTests {
    struct Scene: Sendable, CustomTestStringConvertible {
        let place: HostedMainWindow.Place
        let open: Int

        var name: String { "\(place)-open\(open)" }
        var testDescription: String { name }
    }

    nonisolated static let sweep: [Scene] =
        [HostedMainWindow.Place.top, .share(0.4), .beforeEnd(150), .end]
        .flatMap { place in
            [
                LibrarySidePaneMotionTests.lastAlbum,
                LibrarySidePaneMotionTests.lastAlbum - 4,
                7,
            ]
            .map { Scene(place: place, open: $0) }
        }

    @Test("the grid holds still as a detail opens and closes", arguments: sweep)
    func openAndClose(scene: Scene) async throws {
        let display = try await ShotDisplay.forTests()
        // The host serves the detail of the album it opens; the test closes
        // it before it scrolls, and opens it again under the watch.
        let hosted = try await HostedMainWindow.host(
            uiStore: UiStore(),
            openPosition: scene.open,
            on: try display.visibleFrame()
        )
        defer { hosted.window.close() }
        let albumId = "grid-\(scene.open)"
        let title = "Album Title \(scene.open)"
        hosted.uiStore.selectAlbum(nil)
        try await hosted.settle()
        try await hosted.place(scene.place)
        let watch = try MotionWatch(hosted: hosted, on: display.screen())
        defer { watch.stop() }
        try await watch.untilRest(afterMotion: false)

        for opens in [true, false] {
            let change = "\(scene.name) \(opens ? "open" : "close")"
            let start = try #require(
                watch.frames.last,
                "\(change): no frame before the change"
            )
            watch.record()
            // The detail can open or close out of view, so the watch waits
            // for the content's new height rather than for a motion.
            try await hosted.resizing {
                hosted.uiStore.selectAlbum(opens ? albumId : nil)
            }
            try await watch.untilRest(afterMotion: false)
            let read = [start] + watch.frames
            let frames = read.filter { $0.failedReads == 0 }
            let end = try #require(frames.last)
            let found =
                MotionCheck.scroll(frames)
                + Self.ownRows(frames)
                + Self.steady(title, frames, start: start, end: end)
            #expect(
                found.isEmpty,
                "\(change): \(found.count) problems over \(frames.count) frames: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// No frame draws two cards over each other. Each overlap names where
    /// the two cards stand on every frame, and the offset.
    static func ownRows(_ frames: [MotionFrame]) -> [String] {
        frames.compactMap { frame in
            for (index, card) in frame.cards.enumerated() {
                for other in frame.cards[(index + 1)...]
                where card.frame.insetBy(dx: 1, dy: 1)
                    .intersects(other.frame.insetBy(dx: 1, dy: 1))
                {
                    let path = frames.map { each in
                        let tops = [card.words, other.words]
                            .map { words in
                                each.card(words)
                                    .map {
                                        MotionCheck.points($0.frame.minY)
                                    } ?? "-"
                            }
                        return
                            "#\(each.number) \(MotionCheck.points(each.offset)): \(tops.joined(separator: ","))"
                    }
                    return
                        "#\(frame.number): \(other.words) at \(MotionCheck.rect(other.frame)) over \(card.words) at \(MotionCheck.rect(card.frame)); offset: tops of both by frame: \(path.joined(separator: " "))"
                }
            }
            return nil
        }
    }

    /// The card titled `title`, in view in `start` and `end`, stands on
    /// every frame between its height in `start` and its height in `end`,
    /// and in view.
    static func steady(
        _ title: String,
        _ frames: [MotionFrame],
        start: MotionFrame,
        end: MotionFrame
    ) -> [String] {
        guard let before = start.card(title)?.frame.minY,
            let after = end.card(title)?.frame.minY
        else { return [] }
        let low = min(before, after) - 1
        let high = max(before, after) + 1
        return frames.compactMap { frame in
            guard let card = frame.card(title) else {
                return
                    "#\(frame.number): \(title) out of view at offset \(MotionCheck.points(frame.offset)) of \(MotionCheck.points(frame.end))"
            }
            let top = card.frame.minY
            if top >= low, top <= high {
                return nil
            }
            return
                "#\(frame.number): \(title) at \(MotionCheck.points(top)), outside \(MotionCheck.points(before))...\(MotionCheck.points(after)), offset \(MotionCheck.points(frame.offset)) of \(MotionCheck.points(frame.end))"
        }
    }
}
