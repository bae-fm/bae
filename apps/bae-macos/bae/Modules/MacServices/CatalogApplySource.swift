import BaeKit
import BaeKitStore

/// One apply of a catalog release as the app follows it: the bridge's apply
/// that core writes the apply's steps to, and the step the apply waits on,
/// which the step line reads. Shots and tests use a fixed source, which has
/// no bridge apply.
public protocol CatalogApplySource: AnyObject, Sendable {
    /// The apply that core writes the steps to; `nil` in shots and tests,
    /// which run without the bridge.
    var bridgeApply: BridgeCatalogApply? { get }

    /// The step the apply waits on, now and as it changes; `nil` while it
    /// waits on none.
    func stepValues() -> PulledValues<BridgeCatalogApplyStep?>
}

/// The bridge's apply, and the call that reads its step from the object that
/// made the apply.
public final class BridgedCatalogApply: CatalogApplySource {
    private let apply: BridgeCatalogApply
    private let unanswered: UnansweredCount?
    private let subscribe:
        @Sendable (BridgeCatalogApply) -> CatalogApplyStepSubscription

    public init(
        _ apply: BridgeCatalogApply,
        unanswered: UnansweredCount?,
        subscribe:
            @escaping @Sendable (BridgeCatalogApply) ->
            CatalogApplyStepSubscription
    ) {
        self.apply = apply
        self.unanswered = unanswered
        self.subscribe = subscribe
    }

    public var bridgeApply: BridgeCatalogApply? { apply }

    public func stepValues() -> PulledValues<BridgeCatalogApplyStep?> {
        PulledValues(subscribe(apply), unanswered: unanswered)
    }
}
