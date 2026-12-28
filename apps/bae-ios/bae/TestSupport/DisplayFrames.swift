import UIKit

/// Waits for display frames, with one display link that reports once, after
/// the count of frames it was given.
@MainActor
final class DisplayFrames {
    private var left: Int
    private var pending: (link: CADisplayLink, reached: () -> Void)?

    private init(_ frames: Int) {
        left = frames
    }

    /// Returns after `frames` display frames.
    static func wait(_ frames: Int = 1) async {
        let ticks = DisplayFrames(frames)
        await withCheckedContinuation { continuation in
            ticks.start { continuation.resume() }
        }
    }

    /// Returns at the next display frame, or throws `Wait.TimedOut` when
    /// `end` comes first.
    static func wait(
        before end: ContinuousClock.Instant,
        file: StaticString,
        line: UInt
    ) async throws {
        let ticks = DisplayFrames(1)
        let wake = Wake()
        ticks.start { wake.fire() }
        defer { ticks.stop() }
        try await wake.fired(before: end, file: file, line: line)
    }

    private func start(_ reached: @escaping () -> Void) {
        let link = CADisplayLink(target: self, selector: #selector(frame))
        link.add(to: .main, forMode: .common)
        pending = (link, reached)
    }

    private func stop() {
        pending?.link.invalidate()
        pending = nil
    }

    @objc
    private func frame() {
        left -= 1
        guard left <= 0, let reached = pending?.reached else { return }
        stop()
        reached()
    }
}
