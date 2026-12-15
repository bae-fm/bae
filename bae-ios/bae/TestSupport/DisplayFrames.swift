import UIKit

/// Waits for display frames, with one display link that resumes one
/// continuation after the count of frames it was given.
@MainActor
final class DisplayFrames {
    private var left: Int
    private var pending: (link: CADisplayLink, continuation: CheckedContinuation<Void, Never>)?

    private init(_ frames: Int) {
        left = frames
    }

    /// Returns after `frames` display frames.
    static func wait(_ frames: Int = 1) async {
        let ticks = DisplayFrames(frames)
        await withCheckedContinuation { continuation in
            ticks.start(continuation)
        }
    }

    private func start(_ continuation: CheckedContinuation<Void, Never>) {
        let link = CADisplayLink(target: self, selector: #selector(frame))
        link.add(to: .main, forMode: .common)
        pending = (link, continuation)
    }

    @objc
    private func frame() {
        left -= 1
        guard left <= 0, let (link, continuation) = pending else { return }
        link.invalidate()
        pending = nil
        continuation.resume()
    }
}
