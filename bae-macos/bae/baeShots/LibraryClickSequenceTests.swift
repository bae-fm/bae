import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The album grid while the person clicks one card again and again, as fast
/// as a hand does: each click opens or closes its detail, and the next one
/// lands while the last change is still on its spring. The detail is taller
/// than the grid and core answers its read some time after the click.
///
/// After every sequence the grid rests where the same clicks, a second
/// apart, leave it: the same scroll offset, the same cards in the same
/// places, the same detail. On every frame no two cards overlap, the scroll
/// stays inside the content and the clicked card stays where it was on
/// screen.
@MainActor
@Suite("Library click sequences", .serialized)
struct LibraryClickSequenceTests {
    /// The gaps between the clicks of one recorded sequence, in seconds.
    nonisolated static let recordedGaps: [Double] = [0.70, 0.66, 0.72, 0.40]
    /// How long the grid takes to settle between clicks of a slow sequence.
    static let slow = 1.5
    /// How long core takes to answer the detail's read.
    static let readDelay = Duration.milliseconds(35)
    static let credits = 40

    struct Scene: Sendable, CustomTestStringConvertible {
        let place: HostedMainWindow.Place
        let gaps: [Double]
        var testDescription: String {
            "\(place) \(gaps.map { String(Int($0 * 1000)) }.joined(separator: ","))"
        }
    }

    /// The row's top is cut by this much at the cut place.
    nonisolated static let cut = HostedMainWindow.Place.offset(100)

    nonisolated static let sweep: [Scene] = {
        let recorded = Scene(place: cut, gaps: recordedGaps)
        let swept = [HostedMainWindow.Place.offset(100), .top]
            .flatMap { place in
                [0.03, 0.06, 0.10, 0.15, 0.25, 0.40]
                    .map {
                        Scene(place: place, gaps: [$0, $0])
                    }
            }
        return [recorded] + swept
    }()

    @Test(
        "clicks that land mid-spring leave the grid as slow clicks do",
        arguments: sweep
    )
    func clicks(scene: Scene) async throws {
        let fast = try await play(scene.place, gaps: scene.gaps)
        let slow = try await play(
            scene.place,
            gaps: scene.gaps.map { _ in Self.slow }
        )
        var found = fast.problems
        found += Self.differences(fast.end, from: slow.end)
        #expect(
            found.isEmpty,
            "\(scene.testDescription): \(found.count) problems: \(found.prefix(8).joined(separator: " / ")); fast clicks: \(fast.clicks.joined(separator: "; ")); slow clicks: \(slow.clicks.joined(separator: "; ")); fast end: \(Self.summary(fast.end)); slow end: \(Self.summary(slow.end))"
        )
    }

    struct Played {
        let frames: [MotionFrame]
        let end: MotionFrame
        let problems: [String]
        /// What the grid showed as each click landed.
        let clicks: [String]
    }

    /// Clicks the first card in the top row in view once, then once more
    /// after each of `gaps` seconds, and returns what the grid drew.
    private func play(
        _ place: HostedMainWindow.Place,
        gaps: [Double]
    ) async throws -> Played {
        let display = try await ShotDisplay.forTests()
        let hosted = try await HostedMainWindow.host(
            uiStore: UiStore(),
            openPosition: nil,
            on: try display.visibleFrame(),
            extraTracks: Self.credits,
            readDelay: Self.readDelay
        )
        defer { hosted.window.close() }
        try await hosted.place(place)
        let watch = try MotionWatch(hosted: hosted, on: display.screen())
        defer { watch.stop() }
        try await watch.untilRest(afterMotion: false)
        let start = try #require(watch.frames.last)
        let first = try #require(
            start.cards.min {
                ($0.frame.minY, $0.frame.minX) < ($1.frame.minY, $1.frame.minX)
            }
        )
        watch.record()
        let reachedFirst = try watch.click(card: first.words, in: start)
        var clicks = ["click 1 on a grid at rest reached \(reachedFirst)"]
        for (index, gap) in gaps.enumerated() {
            try await Task.sleep(for: .seconds(gap))
            let now = watch.frames.last ?? start
            let reached = try watch.click(card: first.words, in: now)
            clicks.append(
                "click \(index + 2) at #\(now.number) on a grid with the detail \(now.slotHeight.map(MotionCheck.points) ?? "none") high, offset \(MotionCheck.points(now.offset)), reached \(reached)"
            )
        }
        try await watch.untilRest(afterMotion: true)
        let frames = ([start] + watch.frames).filter { $0.failedReads == 0 }
        let end = try #require(frames.last)
        var problems = MotionCheck.scroll(frames)
        problems += LibraryDetailMotionTests.ownRows(frames)
        problems += Self.holds(first.words, frames, start: start)
        return Played(
            frames: frames,
            end: end,
            problems: problems,
            clicks: clicks
        )
    }

    static func summary(_ frame: MotionFrame) -> String {
        "offset \(MotionCheck.points(frame.offset)) of \(MotionCheck.points(frame.end)), slot \(frame.slotHeight.map(MotionCheck.points) ?? "none"), title \(frame.detailTitle ?? "none"), \(frame.cards.count) cards"
    }

    /// The clicked card stays where it stood on every frame it is in view.
    static func holds(
        _ words: String,
        _ frames: [MotionFrame],
        start: MotionFrame
    ) -> [String] {
        guard let before = start.card(words)?.frame.minY else { return [] }
        return frames.compactMap { frame in
            guard let card = frame.card(words) else { return nil }
            return abs(card.frame.minY - before) > 1
                ? "#\(frame.number): \(words) at \(MotionCheck.points(card.frame.minY)), not \(MotionCheck.points(before)), offset \(MotionCheck.points(frame.offset))"
                : nil
        }
    }

    /// What `end` shows that `slow` does not.
    static func differences(_ end: MotionFrame, from slow: MotionFrame)
        -> [String]
    {
        var found: [String] = []
        if abs(end.offset - slow.offset) > 1 {
            found.append(
                "rests at offset \(MotionCheck.points(end.offset)), not \(MotionCheck.points(slow.offset))"
            )
        }
        if abs((end.slotHeight ?? 0) - (slow.slotHeight ?? 0)) > 1 {
            found.append(
                "the detail's slot is \(MotionCheck.points(end.slotHeight ?? 0)) high, not \(MotionCheck.points(slow.slotHeight ?? 0))"
            )
        }
        if end.detailTitle != slow.detailTitle {
            found.append(
                "the detail shows \(end.detailTitle ?? "nothing"), not \(slow.detailTitle ?? "nothing")"
            )
        }
        let moved = end.cards.filter { card in
            slow.card(card.words)
                .map {
                    MotionCheck.distance($0.frame, card.frame) > 1
                } ?? true
        }
        if !moved.isEmpty || end.cards.count != slow.cards.count {
            found.append(
                "cards differ: \(moved.prefix(4).map { "\($0.words) at \(MotionCheck.rect($0.frame))" }.joined(separator: ", ")); \(end.cards.count) cards, not \(slow.cards.count)"
            )
        }
        return found
    }
}
