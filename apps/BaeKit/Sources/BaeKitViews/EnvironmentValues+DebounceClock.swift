import BaeKit
import SwiftUI

/// The clock that pauses in input, such as typing or panning, are measured
/// on. Two values are equal when they hold the same clock, so a change to another value of the environment, such
/// as whether a form is enabled, runs no body that reads this one.
public struct DebounceClock: Equatable, Sendable {
    public let clock: any Clock<Duration>
    /// The clock's object, for a clock that is one, such as a clock a test
    /// moves by hand; the clock's type, for a clock that holds no state.
    private let identity: ObjectIdentifier

    public init(_ clock: any Clock<Duration>) {
        self.clock = clock
        identity =
            type(of: clock) is AnyClass
            ? ObjectIdentifier(clock as AnyObject)
            : ObjectIdentifier(type(of: clock))
    }

    public static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.identity == rhs.identity
    }

    /// Wait `duration` on the clock.
    public func sleep(for duration: Duration) async throws {
        try await clock.sleep(for: duration)
    }
}

extension EnvironmentValues {
    /// The clock that pauses in input are measured on; a test sets one it
    /// moves by hand.
    @Entry
    public var debounceClock = DebounceClock(ContinuousClock())
}
