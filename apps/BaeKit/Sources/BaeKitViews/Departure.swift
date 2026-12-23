import Observation
import SwiftUI

/// Whether a view is on its way off the screen. The app draws a leaving view
/// until its motion ends, and meanwhile turns its controls off, so they take no
/// click and no keyboard focus, while they draw as they did.
@MainActor
@Observable
public final class Departure {
    public private(set) var isLeaving = false

    public init() {}

    /// A leaving view can come back before its motion ends.
    public func setLeaving(_ leaving: Bool) {
        if isLeaving != leaving { isLeaving = leaving }
    }
}

extension EnvironmentValues {
    /// Whether the view is leaving the screen.
    @Entry
    fileprivate var isLeaving = false

    /// Whether a control draws its turned-off look: when it is turned off for
    /// another reason than its view leaving.
    public var drawsOff: Bool { !isEnabled && !isLeaving }
}

extension View {
    /// Turns this view's controls off while `departure` says it is leaving. A
    /// view hosted apart from this one reads `departure` from the environment.
    public func turnedOffWhileLeaving(_ departure: Departure) -> some View {
        modifier(TurnedOffWhileLeaving(departure: departure))
    }
}

private struct TurnedOffWhileLeaving: ViewModifier {
    let departure: Departure

    func body(content: Content) -> some View {
        content
            .disabled(departure.isLeaving)
            .environment(\.isLeaving, departure.isLeaving)
            .environment(departure)
    }
}
