import AppKit
import XCTest

/// The person clicks one card again and again, as fast as a hand does, in
/// the running app on a library core built, with real clicks, read from the
/// app's own recording of its grid (`MotionRecording`): each click opens or
/// closes its detail, and the next one lands while the last change is still
/// on its spring.
///
/// After the sequence the grid rests where the same clicks, a second apart,
/// leave it: the same scroll offset, the same detail height, the same cards
/// in the same places. On every pass no two cards overlap, the scroll stays
/// inside the content and the clicked card stays where it was on screen.
final class LibraryClickSequenceUITests: GridTestCase {
    private static let albums = LibraryDetailSwitchUITests.albums(
        count: 40,
        tracks: 20
    )

    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testClicksAsFastAsAHandWithRecordedGaps() throws {
        try play(gaps: [0.70, 0.66])
    }

    @MainActor
    func testClicksAsFastAsAHandWithMoreRecordedGaps() throws {
        try play(gaps: [0.72, 0.40])
    }

    @MainActor
    func testTwoQuickClicksAfterTheFirst() throws {
        try play(gaps: [0.10, 0.10], comparingWithSlowClicks: false)
    }

    @MainActor
    func testTwoVeryQuickClicksAfterTheFirst() throws {
        try play(gaps: [0.03, 0.03], comparingWithSlowClicks: false)
    }

    /// A second click on the card beside the first, while the first click's
    /// spring runs: no pass draws two cards over each other, the scroll
    /// stays inside the content, the second card stands where it stood
    /// before the first click, and the detail ends open under it.
    @MainActor
    func testClickOnTheCardBesideWhileTheFirstSpringRuns() throws {
        let run = try GridApp(self, albums: Self.albums)
        let cards = try XCTUnwrap(run.recording.cardRows().first)
        let before = try XCTUnwrap(run.recording.passes().last)
        let key = try XCTUnwrap(
            run.recording.key(of: cards[1].title, in: before)
        )
        let mark = run.recording.mark()
        let time = CACurrentMediaTime()
        try run.click(card: cards[0].title)
        Thread.sleep(forTimeInterval: 0.15)
        try run.click(card: cards[1].title)
        let recording = run.recording
        let title = cards[1].title
        XCTAssertTrue(
            recording.wait {
                (recording.has(.detailOpened(title), since: mark)
                    || recording.has(.detailSwitched(title), since: mark))
                    && recording.passes().last?.motion == false
            },
            "the detail did not open under the second card"
        )
        let passes = recording.passes().filter { $0.time >= time }
        let found =
            GridMotionChecks.scroll(passes) + GridMotionChecks.ownRows(passes)
            + GridMotionChecks.steady(
                key,
                passes,
                before: before,
                after: before
            )
        XCTAssertTrue(
            found.isEmpty,
            "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
        )
    }

    /// Clicks the first card in the top row, then once more after each of
    /// `gaps` seconds. With `comparingWithSlowClicks` it then clicks the card
    /// twice more with the grid at rest and compares the rest after the quick
    /// clicks with the rest after the slow ones; the quick-gap tests leave
    /// that to the tests with recorded gaps, to fit 10 s. `gaps` has an even count, so that the detail ends open.
    @MainActor
    private func play(
        gaps: [Double],
        comparingWithSlowClicks: Bool = true
    ) throws {
        let run = try GridApp(self, albums: Self.albums)
        let first = try XCTUnwrap(run.recording.cardRows().first?.first)
        let before = try XCTUnwrap(run.recording.passes().last)
        let key = try XCTUnwrap(run.recording.key(of: first.title, in: before))
        let mark = run.recording.mark()
        let time = CACurrentMediaTime()
        try run.click(card: first.title)
        for gap in gaps {
            Thread.sleep(forTimeInterval: gap)
            try run.click(card: first.title)
        }
        let recording = run.recording
        XCTAssertTrue(
            recording.wait {
                recording.events().dropFirst(mark).last?["event"] as? String
                    == "detail_opened"
                    && recording.passes().last?.motion == false
            },
            "the detail did not open after the clicks"
        )
        let passes = recording.passes().filter { $0.time >= time }
        let fast = try XCTUnwrap(passes.last)
        var found =
            GridMotionChecks.scroll(passes) + GridMotionChecks.ownRows(passes)
            + GridMotionChecks.steady(
                key,
                passes,
                before: before,
                after: before
            )

        guard comparingWithSlowClicks else {
            XCTAssertTrue(
                found.isEmpty,
                "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
            return
        }

        // The same clicks a second apart: close, then open. A click inside
        // the system's double-click interval of the last one is a double
        // click, which is not the click the sequence makes.
        Thread.sleep(forTimeInterval: NSEvent.doubleClickInterval)
        _ = try run.click(
            card: first.title,
            expecting: .detailClosed(first.title)
        )
        _ = try run.click(
            card: first.title,
            expecting: .detailOpened(first.title)
        )
        let slow = try XCTUnwrap(recording.passes().last)
        found += Self.differences(fast, from: slow)
        XCTAssertTrue(
            found.isEmpty,
            "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
        )
    }

    /// What `fast` shows that `slow` does not.
    private static func differences(
        _ fast: MotionRecording.Pass,
        from slow: MotionRecording.Pass
    ) -> [String] {
        var found: [String] = []
        if abs(fast.offset - slow.offset) > 1 {
            found.append(
                "rests at offset \(Int(fast.offset)), not \(Int(slow.offset))"
            )
        }
        if abs((fast.detail?.height ?? 0) - (slow.detail?.height ?? 0)) > 1 {
            found.append(
                "the detail is \(Int(fast.detail?.height ?? 0)) high, not \(Int(slow.detail?.height ?? 0))"
            )
        }
        let moved = GridMotionChecks.cards(fast)
            .filter { key, frame in
                slow.slots[key].map { GridMotionChecks.distance($0, frame) > 1 }
                    ?? true
            }
        if !moved.isEmpty {
            found.append(
                "cards differ: \(moved.keys.sorted().prefix(4).joined(separator: ", "))"
            )
        }
        return found
    }
}
