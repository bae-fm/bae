import Observation

/// Whether the Activity panel is open, as its button keeps it.
///
/// An `@Observable` object and not a `@State` value: SwiftUI draws a view again
/// on each change of a `@State` value the view has read in any draw, and on a
/// change of an observed property the view read in its last draw. The button
/// reads this only where its mark depends on it, and the modifier that
/// presents the panel makes the binding to it.
@MainActor
@Observable
public final class ActivityPanelState {
    public var isOpen = false

    public init() {}
}
