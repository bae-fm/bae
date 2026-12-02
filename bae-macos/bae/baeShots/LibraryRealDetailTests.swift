import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The album grid while the person clicks an album whose detail is taller
/// than the grid's visible area and which core answers some time after the
/// click, as the real one does, and then closes it, over the real main window,
/// watched from outside the grid (`MotionWatch`).
///
/// At each scroll place, with a real click on a card of the top row in view:
/// - the clicked card stays where it is on every frame, and the scroll offset
///   never moves;
/// - the detail's slot grows to its height on more than one frame, and
///   shrinks again on more than one frame when the detail closes;
/// - each card below the clicked one moves on more than one frame.
@MainActor
@Suite("Library real detail", .serialized)
struct LibraryRealDetailTests {
    /// The credit rows that make the detail taller than the visible area.
    static let credits = 40
    /// How long core takes to answer the detail's read.
    static let readDelay = Duration.milliseconds(150)

    struct Scene: Sendable, CustomTestStringConvertible {
        let place: HostedMainWindow.Place
        var testDescription: String { "\(place)" }
    }

    nonisolated static let sweep: [Scene] = [
        .init(place: .top), .init(place: .share(0.4)),
    ]

    @Test(
        "a tall detail with a late read opens and closes as a row on its spring",
        arguments: sweep
    )
    func openAndClose(scene: Scene) async throws {
        let display = try await ShotDisplay.forTests()
        let hosted = try await HostedMainWindow.host(
            uiStore: UiStore(),
            openPosition: nil,
            on: try display.visibleFrame(),
            extraTracks: Self.credits,
            readDelay: Self.readDelay
        )
        defer { hosted.window.close() }
        try await hosted.place(scene.place)
        let watch = try MotionWatch(hosted: hosted, on: display.screen())
        defer { watch.stop() }
        try await watch.untilRest(afterMotion: false)

        // The third card of the top row in view.
        let start = try #require(watch.frames.last)
        let row = start.cards.filter { $0.frame.minY >= 0 }
        let top = try #require(row.first?.frame.minY)
        let clicked = try #require(
            row.filter { abs($0.frame.minY - top) < 1 }.dropFirst(2).first
        )
        watch.record()
        try watch.click(card: clicked.words, in: start)
        // The read answers late: the watch waits for the grid to change.
        try await watch.untilRest(afterMotion: true)
        let opened = Self.judge(
            "open",
            clicked.words,
            watch.frames,
            start: start
        )
        #expect(opened.isEmpty, "\(scene) \(opened.joined(separator: " / "))")

        let before = try #require(watch.frames.last)
        watch.record()
        hosted.uiStore.closeAlbumDetail()
        try await watch.untilRest(afterMotion: true)
        let closed = Self.judge(
            "close",
            clicked.words,
            watch.frames,
            start: before
        )
        #expect(closed.isEmpty, "\(scene) \(closed.joined(separator: " / "))")
    }

    /// What `frames` break of the rules for a detail that opens or closes
    /// with the card `words` clicked.
    static func judge(
        _ step: String,
        _ words: String,
        _ read: [MotionFrame],
        start: MotionFrame
    ) -> [String] {
        let frames = ([start] + read).filter { $0.failedReads == 0 }
        guard let end = frames.last else { return ["\(step): no frames"] }
        var found = MotionCheck.scroll(frames)
        found += LibraryDetailMotionTests.ownRows(frames)
        found += LibraryDetailMotionTests.steady(
            words,
            frames,
            start: start,
            end: end
        )
        let jumped = frames.filter { abs($0.offset - start.offset) > 1 }
        if !jumped.isEmpty {
            let offsets = frames.map {
                "#\($0.number) \(MotionCheck.points($0.offset))"
            }
            found.append(
                "the scroll offset left \(MotionCheck.points(start.offset)) on \(jumped.count) frames: \(offsets.joined(separator: " "))"
            )
        }
        found += grows(step, frames, start: start, end: end)
        return found.map { "\(step): \($0)" }
    }

    /// The detail's slot goes from its height before to its height after on
    /// more than one frame: the row grows or shrinks on a spring.
    static func grows(
        _ step: String,
        _ frames: [MotionFrame],
        start: MotionFrame,
        end: MotionFrame
    ) -> [String] {
        let from = start.slotHeight ?? 0
        let to = end.slotHeight ?? 0
        guard abs(to - from) > 40 else { return [] }
        let low = min(from, to)
        let high = max(from, to)
        let heights = frames.compactMap(\.slotHeight)
        let between = heights.filter { $0 > low + 2 && $0 < high - 2 }
        return between.count > 1
            ? []
            : [
                "the detail's slot goes from \(MotionCheck.points(from)) to \(MotionCheck.points(to)) with \(between.count) frames between; heights by frame: \(heights.map(MotionCheck.points).joined(separator: " "))"
            ]
    }
}
