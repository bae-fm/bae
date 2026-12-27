import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import NowPlaying
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The now playing bar's seek bar: the parts of its track that are here, its
/// first time's two choices and what a screen reader does with it.
@MainActor
@Suite("Seek bar", .serialized)
struct SeekBarTests {
    private typealias Fixture = PlaybackInteractionWindow

    @Test("The parts of another track change nothing in the bar")
    func aPartOfAnotherTrackChangesNoPart() async throws {
        let clock = ManualLineClock()
        let store = PlaybackStore()
        store.applyTimeline(timeline(45_000, on: clock))
        let buffered = LatestStream<BridgeTrackBuffered>.written()
        let here = [BridgeTrackSpan(start: 0, end: 0.4)]
        buffered.set(BridgeTrackBuffered(ranges: here), for: "track")
        try await SnapshotTestSupport.withHostedWindow(
            StoreProgressView(
                store: store,
                buffered: buffered.stream.source(for: "track")
            )
            .environment(\.lineClock, clock),
            size: NSSize(width: 460, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let hosted = try HostedBar(in: host)

            buffered.set(
                BridgeTrackBuffered(ranges: [
                    BridgeTrackSpan(start: 0, end: 0.9)
                ]),
                for: "another"
            )
            try await SnapshotTestSupport.settle(host)
            #expect(hosted.slider.bar.spans == here)
            #expect(hosted.clocks == ["0:45", "3:00"])
        }
    }

    @Test("A click on the first time asks for the time left, and back")
    func clickOnTheFirstClockSendsTheOtherChoice() async throws {
        try await Fixture.open(positionMs: 45_000) { _, run, line in
            /// Clicks the first time, which reads `shown`: core takes
            /// `choice`, and the time reads `next`.
            @MainActor
            func click(_ shown: String, choice: Bool, next: String)
                async throws
            {
                let clock = try #require(
                    try run.texts().first { $0.text == shown }
                )
                try await run.checkPlaybackInteraction(
                    .playback(.toggleRemainingTime),
                    on: line,
                    call: RecordedCall("setShowRemainingTime", "\(choice)"),
                    perform: {
                        try await run.pressAndRelease(at: clock.frame.center)
                    },
                    shows: { () throws in
                        #expect(try run.lists(next))
                        #expect(try !run.lists(shown))
                    }
                )
            }
            try await click("0:45", choice: true, next: "-2:15")
            try await click("-2:15", choice: false, next: "0:45")
        }
    }

    @Test("A screen reader reads the position and steps it")
    func screenReaderReadsAndStepsTheBar() async throws {
        try await Fixture.open(positionMs: 45_000) { playback, run, line in
            let control = try #require(
                run.window.contentView?.firstDescendant(ofType: SeekSlider.self)
            )
            let words =
                try AccessibilityTree.read(
                    of: run.window,
                    subject: "the now playing bar"
                )
                .nodes
                .flatMap { $0.names + [$0.textWords].compactMap { $0 } }
            let elapsed = try #require(words.firstIndex(of: "0:45"), "\(words)")
            let position = try #require(
                words.firstIndex(of: "Position"),
                "\(words)"
            )
            let duration = try #require(
                words.firstIndex(of: "3:00"),
                "\(words)"
            )
            #expect(elapsed < position && position < duration, "\(words)")
            #expect(control.accessibilityValue() as? Int == 25)

            // Each step is five percent of the track's three minutes.
            let bar = SteppedBar(playback: playback, run: run, line: line)
            try await bar.check(
                control.accessibilityPerformIncrement,
                seeks: 1,
                ratio: "0.3",
                positionMs: 54_000,
                time: "0:54"
            )
            try await bar.check(
                control.accessibilityPerformDecrement,
                seeks: 2,
                ratio: "0.25",
                positionMs: 45_000,
                time: "0:45"
            )
        }
    }
}

/// The bar whose position a screen reader steps.
@MainActor
private struct SteppedBar {
    let playback: FakePlayback
    let run: HarnessWindow
    let line: OwedAnswers

    /// Steps the position with `step`: core takes a seek to `ratio`, which
    /// is `positionMs` into the track and reads `time`.
    func check(
        _ step: () -> Bool,
        seeks: UInt64,
        ratio: String,
        positionMs: Int64,
        time: String
    ) async throws {
        try await run.checkPlaybackInteraction(
            .playback(.seekNowPlaying),
            on: line,
            call: RecordedCall("seekByRatio", ratio)
        ) {
            playback.timeline.owe(
                PlaybackInteractionWindow.line(
                    for: PlaybackInteractionWindow.current,
                    at: positionMs,
                    seeks: seeks
                )
            )
        } perform: {
            #expect(step())
        } shows: { () throws in
            #expect(try run.lists(time))
        }
    }
}
