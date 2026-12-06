import BaeKit
import Foundation
import Testing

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

    /// A position, the clocks shown there and the position at which they
    /// next read another second.
    struct ClockCase: CustomTestStringConvertible {
        let positionMs: Int64
        let durationMs: UInt64
        let faces: ClockFaces
        let change: Int64?

        init(
            _ positionMs: Int64,
            of durationMs: UInt64,
            _ faces: ClockFaces,
            changesAt change: Int64?
        ) {
            self.positionMs = positionMs
            self.durationMs = durationMs
            self.faces = faces
            self.change = change
        }

        var testDescription: String {
            "\(positionMs) of \(durationMs), faces \(faces.rawValue)"
        }
    }

    @Test(
        "the clocks change as each second they show does",
        arguments: [
            ClockCase(45_000, of: 180_000, .elapsed, changesAt: 46_000),
            ClockCase(45_400, of: 180_000, .elapsed, changesAt: 46_000),
            // The time left floors, so it changes just past a whole second.
            ClockCase(45_000, of: 180_000, .remaining, changesAt: 45_001),
            ClockCase(45_400, of: 180_000, .remaining, changesAt: 46_001),
            // A view with both clocks takes the first change.
            ClockCase(
                45_000,
                of: 180_500,
                [.elapsed, .remaining],
                changesAt: 45_501
            ),
            // The pregap counts up to the start.
            ClockCase(-1_250, of: 180_000, .remaining, changesAt: -1_000),
            // Nothing changes at the end.
            ClockCase(
                180_000,
                of: 180_000,
                [.elapsed, .remaining],
                changesAt: nil
            ),
        ]
    )
    func nextChange(_ clocks: ClockCase) {
        #expect(
            line(clocks.positionMs, of: clocks.durationMs)
                .nextClockChange(
                    after: clocks.positionMs,
                    faces: clocks.faces
                ) == clocks.change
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

    @Test("a track of unknown length takes no drop")
    func noDropWithoutALength() {
        #expect(
            SeekDrop(share: 0.5, on: line(45_000, of: nil), after: nil) == nil
        )
    }
}
