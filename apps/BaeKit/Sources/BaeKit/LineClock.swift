import QuartzCore
import SwiftUI

/// The clocks a view moving along a `PlaybackLine` reads and waits on.
@MainActor
public protocol LineClock: AnyObject, Sendable {
    /// The wall clock, which a line's moment is on.
    var now: Date { get }
    /// The compositor's clock.
    var mediaTime: CFTimeInterval { get }
    /// Run `action` once, when the wall clock reads `date`, unless the
    /// returned wake is dropped first.
    func wake(
        at date: Date,
        _ action: @escaping @MainActor () -> Void
    ) -> LineWake
}

/// One scheduled wake, cancelled when dropped.
public final class LineWake {
    private let cancel: @Sendable () -> Void

    public init(cancel: @escaping @Sendable () -> Void) {
        self.cancel = cancel
    }

    deinit {
        cancel()
    }
}

/// The device's clocks, waking with a one-shot timer on the main queue.
public final class DeviceLineClock: LineClock {
    nonisolated public init() {}

    public var now: Date { Date() }

    public var mediaTime: CFTimeInterval { CACurrentMediaTime() }

    public func wake(
        at date: Date,
        _ action: @escaping @MainActor () -> Void
    ) -> LineWake {
        let timer = DispatchSource.makeTimerSource(queue: .main)
        timer.schedule(
            wallDeadline: .now() + max(0, date.timeIntervalSinceNow),
            leeway: .milliseconds(5)
        )
        timer.setEventHandler {
            MainActor.assumeIsolated { action() }
        }
        timer.resume()
        return LineWake { timer.cancel() }
    }
}

extension EnvironmentValues {
    /// The clocks the playback bars move by.
    @Entry
    public var lineClock: any LineClock = DeviceLineClock()
}

/// Wakes a view's clock labels at the moment the second they show changes,
/// with one timer set for that moment, and none while nothing moves.
@MainActor
public final class LineTicker {
    private let clock: any LineClock
    private var wake: LineWake?

    public init(clock: any LineClock) {
        self.clock = clock
    }

    /// Drop the wake that is set.
    public func stop() {
        wake = nil
    }

    /// Call `tick` when a clock of `faces` next reads another second along
    /// `line`; `nil`, or a line that stands, sets no timer.
    public func schedule(
        _ line: PlaybackLine?,
        faces: BridgeClockFaces,
        tick: @escaping @MainActor () -> Void
    ) {
        wake = nil
        guard let line, line.moving else { return }
        let positionMs = line.positionMs(at: clock.now)
        guard
            let change = bridgeNextClockChange(
                positionMs: positionMs,
                durationMs: line.durationMs,
                faces: faces
            )
        else {
            return
        }
        let date = line.at.addingTimeInterval(
            Double(change - line.positionMs) / 1000
        )
        wake = clock.wake(at: date, tick)
    }
}
