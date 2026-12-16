import Foundation
import QuartzCore
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The person clicks one card again and again, as fast as a hand does, in a
/// window of the running app, with events sent to the window, read from the
/// app's own recording of its grid (`MotionRecording`): each click opens or
/// closes its detail, and the next one lands while the last change is still
/// on its spring.
///
/// After the sequence the grid rests where the same clicks, a second apart,
/// leave it: the same scroll offset, the same detail height, the same cards
/// in the same places. On every frame no two cards overlap, the scroll stays
/// inside the content and the clicked card stays where it was on screen.
///
/// Spec, §2.1, *How the album grid moves*: "A click during a motion starts the
/// next change from where every card and detail stands, at the speed the
/// motion gives them, and the clicked card stays where it stands on screen."
/// and "Clicks on one card that come faster than the spring leave the grid as
/// the same clicks a second apart leave it: the same scroll offset, the same
/// detail and every card in the same place."
@MainActor
@Suite("Clicks in quick sequence")
struct LibraryClickSequenceTests {
    @Test(
        "Clicks as fast as a hand, with recorded gaps",
        arguments: GridWindowSize.allCases
    )
    func clicksAsFastAsAHandWithRecordedGaps(size: GridWindowSize) async throws
    {
        try await play(gaps: [0.70, 0.66], in: size)
    }

    @Test(
        "Clicks as fast as a hand, with more recorded gaps",
        arguments: GridWindowSize.allCases
    )
    func clicksAsFastAsAHandWithMoreRecordedGaps(size: GridWindowSize)
        async throws
    {
        try await play(gaps: [0.72, 0.40], in: size)
    }

    @Test(
        "Two quick clicks after the first",
        arguments: GridWindowSize.allCases
    )
    func twoQuickClicksAfterTheFirst(size: GridWindowSize) async throws {
        try await play(
            gaps: [0.10, 0.10],
            comparingWithSlowClicks: false,
            in: size
        )
    }

    @Test(
        "Two very quick clicks after the first",
        arguments: GridWindowSize.allCases
    )
    func twoVeryQuickClicksAfterTheFirst(size: GridWindowSize) async throws {
        try await play(
            gaps: [0.03, 0.03],
            comparingWithSlowClicks: false,
            in: size
        )
    }

    /// A second click on the card beside the first, while the first click's
    /// spring runs: no frame draws two cards over each other, the scroll
    /// stays inside the content, the second card stands where it stood
    /// before the first click, and the detail ends open under it. Spec: "A
    /// click during a motion starts the next change from where every card and
    /// detail stands, at the speed the motion gives them, and the clicked
    /// card stays where it stands on screen."
    @Test(
        "A click on the card beside, while the first spring runs",
        arguments: GridWindowSize.allCases
    )
    func clickOnTheCardBesideWhileTheFirstSpringRuns(size: GridWindowSize)
        async throws
    {
        try await GridWindow.openFake(size) { run in
            let recording = run.recording
            let cards = try #require(recording.cardRows().first)
            let before = try #require(recording.passes().last)
            let key = try #require(
                recording.key(of: cards[1].title, in: before)
            )
            let time = CACurrentMediaTime()
            try await playClicks(in: run, endingOn: cards[1].title) {
                try await run.click(card: cards[0].title)
                try await Wait.until("the first detail's spring to start") {
                    recording.passes().last?.motion == true
                }
                try await run.click(card: cards[1].title)
            }
            try await recording.samplesCatchUp()
            let samples = recording.samples().filter { $0.time >= time }
            let found =
                GridMotionChecks.scroll(samples)
                + GridMotionChecks.ownRows(samples)
                + GridMotionChecks.steady(
                    key,
                    samples,
                    before: before,
                    after: before
                )
            #expect(
                found.isEmpty,
                "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// Clicks the first card in the top row, then once more after each of
    /// `gaps` seconds. With `comparingWithSlowClicks` it then clicks the card
    /// twice more with the grid at rest and compares the rest after the quick
    /// clicks with the rest after the slow ones; the quick-gap tests leave
    /// that to the tests with recorded gaps. `gaps` has an even count, so that
    /// the detail ends open.
    private func play(
        gaps: [Double],
        comparingWithSlowClicks: Bool = true,
        in size: GridWindowSize
    ) async throws {
        try await GridWindow.openFake(size) { run in
            let recording = run.recording
            let first = try #require(recording.cardRows().first?.first)
            let before = try #require(recording.passes().last)
            let key = try #require(recording.key(of: first.title, in: before))
            let time = CACurrentMediaTime()
            try await playClicks(in: run, endingOn: first.title) {
                try await run.click(card: first.title)
                for gap in gaps {
                    // Replay the input at the corresponding interval.
                    try await Task.sleep(for: .seconds(gap))
                    try await run.click(card: first.title)
                }
            }
            try await recording.samplesCatchUp()
            let samples = recording.samples().filter { $0.time >= time }
            let fast = try #require(recording.passes().last)
            var found =
                GridMotionChecks.scroll(samples)
                + GridMotionChecks.ownRows(samples)
                + GridMotionChecks.steady(
                    key,
                    samples,
                    before: before,
                    after: before
                )

            guard comparingWithSlowClicks else {
                #expect(
                    found.isEmpty,
                    "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
                )
                return
            }

            // The same clicks a second apart: close, then open.
            _ = try await run.click(
                card: first.title,
                then: .closed
            )
            _ = try await run.click(
                card: first.title,
                then: .open
            )
            let slow = try #require(recording.passes().last)
            found += Self.differences(fast, from: slow)
            #expect(
                found.isEmpty,
                "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// Hands on the fake's answers while the input sequence is still running.
    private func playClicks(
        in run: GridWindow,
        endingOn title: String,
        input: @escaping @MainActor () async throws -> Void
    ) async throws {
        let id = try run.albumId(of: title)
        var sent: Result<Void, any Error>?
        let sending = Task { @MainActor in
            do {
                try await input()
                sent = .success(())
            }
            catch {
                sent = .failure(error)
            }
        }
        do {
            try await run.settled(
                "the detail of \(title) to open after the clicks"
            ) {
                guard let sent else { return false }
                try sent.get()
                return run.showsDetail(of: id)
            }
        }
        catch {
            let completed = sent
            sending.cancel()
            await sending.value
            try completed?.get()
            throw error
        }
    }

    /// What `fast` shows that `slow` does not. Spec: "Clicks on one card
    /// that come faster than the spring leave the grid as the same clicks a
    /// second apart leave it".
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
