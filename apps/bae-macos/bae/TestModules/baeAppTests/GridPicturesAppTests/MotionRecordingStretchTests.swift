import Foundation
import Testing

@testable import MacComponents
@testable import baeGridTestSupport

/// Which of the window's pictures a recording keeps, on pictures made by
/// hand: the newest alone outside a stretch, and each one of a stretch.
@MainActor
@Suite("The pictures a recording keeps")
struct MotionRecordingStretchTests {
    private let recorder = MotionRecorder()
    private var recording: MotionRecording {
        MotionRecording(recorder: recorder)
    }

    @Test("Outside a stretch, the recording keeps the newest picture alone")
    func newestAlone() {
        for time in 1...3 { recorder.addFrame(picture(at: Double(time))) }
        #expect(recording.frames().map(\.time) == [3])
    }

    @Test("A stretch keeps each of its pictures, and drops them as it ends")
    func eachOfAStretch() async throws {
        recorder.addFrame(picture(at: 1))
        let kept = try await recording.stretch {
            recorder.addFrame(picture(at: 2))
            recorder.addFrame(picture(at: 3))
            return recording.frames().map(\.time)
        }
        #expect(kept == [1, 2, 3])
        #expect(recording.frames().map(\.time) == [3])
    }

    @Test("A stretch past the cap fails with the test's name and the size")
    func pastTheCap() async throws {
        let name = try #require(Test.current?.name)
        // The pictures share these bytes, which count for each of them.
        let bytes = Data(count: MotionRecorder.Pictures.cap / 2)
        let failure = try await #require(throws: StretchPastCap.self) {
            try await recording.stretch {
                for time in 1...4 {
                    recorder.addFrame(picture(at: Double(time), bytes))
                }
                #expect(recording.frames().map(\.time) == [4])
            }
        }
        #expect(failure.description.hasPrefix("\(name) records 512 MB"))
        #expect(recording.frames().map(\.time) == [4])
    }

    private func picture(at time: Double, _ lz4: Data = Data())
        -> MotionRecording.Frame
    {
        MotionRecording.Frame(
            time: time,
            lz4: lz4,
            width: 1,
            height: 1,
            stride: 4
        )
    }
}
