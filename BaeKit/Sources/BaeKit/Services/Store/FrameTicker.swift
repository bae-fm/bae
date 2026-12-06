import Foundation
import QuartzCore

/// The display link's target, which a generic class can't be: it runs `tick`
/// with the frame's time, on `CACurrentMediaTime`'s clock.
public final class FrameTicker: NSObject {
    private let tick: @MainActor (CFTimeInterval) -> Void

    public init(tick: @escaping @MainActor (CFTimeInterval) -> Void) {
        self.tick = tick
    }

    @MainActor
    @objc
    public func frame(_ link: CADisplayLink) {
        tick(link.timestamp)
    }
}
