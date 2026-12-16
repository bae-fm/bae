import SwiftUI

extension EnvironmentValues {
    /// The moment the views that word a time against now read, in place of
    /// the clock. A shot sets it, so a countdown or an "ago" draws the same
    /// words whenever the shot is taken, and a view that moves by itself,
    /// such as the logo or a moving progress bar, holds still.
    @Entry
    public var clockNow: Date?

    /// The moment a view words a time against: `clockNow` when a shot sets
    /// it, else the clock.
    public var currentMoment: Date {
        CurrentMoment.resolve(clockNow)
    }
}

public enum CurrentMoment {
    /// Use the supplied moment when present, or read the system clock.
    public static func resolve(_ fixed: Date?) -> Date {
        fixed ?? .now
    }
}
