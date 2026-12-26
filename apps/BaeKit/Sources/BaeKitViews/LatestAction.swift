/// The closure that a view's latest run made. SwiftUI can't compare closures,
/// so it counts a view that takes one as changed on each run of its parent's
/// body. A view that takes this object instead gets the same one on each run,
/// and calls the `run` it has then.
@MainActor
public final class LatestAction<Action> {
    public fileprivate(set) var run: Action

    public init(_ run: Action) {
        self.run = run
    }
}

/// What a view keeps in its state to hand a child the same `LatestAction` on
/// each run of its body.
@MainActor
public final class LatestActionSlot<Action> {
    private var kept: LatestAction<Action>?

    public init() {}

    /// The view's `LatestAction`, which runs `run` from now on.
    public func keep(_ run: Action) -> LatestAction<Action> {
        if let kept {
            kept.run = run
            return kept
        }
        let made = LatestAction(run)
        kept = made
        return made
    }
}
