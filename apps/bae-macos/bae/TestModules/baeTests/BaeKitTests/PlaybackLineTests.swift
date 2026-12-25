import BaeKit
import Foundation
import Testing

@testable import baeTestSupport

private let start = Date(timeIntervalSince1970: 1_000_000)

private func line(
    _ positionMs: Int64,
    of durationMs: UInt64? = 180_000,
    moving: Bool = true,
    seeks: UInt64 = 0
) -> PlaybackLine {
    PlaybackLine(
        subject: .track("track"),
        positionMs: positionMs,
        durationMs: durationMs,
        moving: moving,
        at: start,
        seeks: seeks
    )
}

@Suite("Playback line")
struct PlaybackLineTests {
    @Test("a moving line moves on from its moment and stops at the end")
    func moves() {
        let playing = line(179_000)
        #expect(playing.positionMs(at: start) == 179_000)
        #expect(playing.positionMs(at: start + 0.5) == 179_500)
        #expect(playing.positionMs(at: start + 5) == 180_000)
        #expect(
            line(179_000, moving: false).positionMs(at: start + 5) == 179_000
        )
    }

    @Test("a moving line fills the bar from where it is now to the end")
    func fills() {
        #expect(
            line(45_000).fill(now: start + 1, mediaTime: 10)
                == .runs(from: 46.0 / 180, begins: 10, duration: 134)
        )
        #expect(
            line(45_000, moving: false).fill(now: start + 1, mediaTime: 10)
                == .stands(0.25)
        )
        #expect(
            line(-2_000).fill(now: start, mediaTime: 10) == .stands(0)
        )
        #expect(
            line(45_000, of: nil).fill(now: start, mediaTime: 10) == .stands(0)
        )
    }

    @Test("a drop holds until a line counts its seek")
    func drop() throws {
        let first = try #require(
            SeekDrop(share: 0.5, on: line(45_000, seeks: 3), after: nil)
        )
        #expect(first.positionMs == 90_000)
        #expect(first.holds(over: line(46_000, seeks: 3)))
        #expect(!first.holds(over: line(90_000, seeks: 4)))

        let second = try #require(
            SeekDrop(share: 0.25, on: line(46_000, seeks: 3), after: first)
        )
        #expect(second.holds(over: line(90_000, seeks: 4)))
        #expect(!second.holds(over: line(45_000, seeks: 5)))
    }

    @MainActor
    @Test("the clock of a playing line wakes once, when its next second starts")
    func clockWakesOnceAtItsNextSecond() {
        let clock = ManualLineClock()
        let ticker = LineTicker(clock: clock)
        defer { ticker.stop() }
        let ticks = Counter()

        ticker.schedule(line(45_250), faces: .elapsed) { ticks.increment() }
        #expect(clock.wakes == [start + 0.75])
        clock.advance(by: 0.5)
        #expect(ticks.count == 0)
        clock.advance(by: 0.25)
        #expect(ticks.count == 1)
        clock.advance(by: 2)
        #expect(ticks.count == 1)
    }

    @Test("a track of unknown length takes no drop")
    func noDropWithoutALength() {
        #expect(
            SeekDrop(share: 0.5, on: line(45_000, of: nil), after: nil) == nil
        )
    }
}
