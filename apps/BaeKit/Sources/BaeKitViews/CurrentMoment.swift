import SwiftUI

extension EnvironmentValues {
    /// The moment a shot sets for the views that word a time against now, so
    /// a countdown or an "ago" draws the same words whenever the shot is
    /// taken, and a view that moves by itself, such as the logo or a moving
    /// progress bar, holds still. A view reads this value and resolves it in
    /// its body (`CurrentMoment.resolve`): an environment value that read
    /// the clock would differ each time SwiftUI compares it, and run the
    /// view's body again on each change to its environment.
    @Entry
    public var clockNow: Date?
}

public enum CurrentMoment {
    /// Use the supplied moment when present, or read the system clock.
    public static func resolve(_ fixed: Date?) -> Date {
        fixed ?? .now
    }
}
