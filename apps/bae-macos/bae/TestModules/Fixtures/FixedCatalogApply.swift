import BaeKit
import BaeKitStore
import FakeCore
import Foundation

@testable import MacServices

/// An apply of a catalog release that waits on `step` while a line reads
/// it, for shots and tests, which run without the bridge.
final class FixedCatalogApply: CatalogApplySource {
    let step: BridgeCatalogApplyStep?

    init(step: BridgeCatalogApplyStep?) { self.step = step }

    var bridgeApply: BridgeCatalogApply? { nil }

    func stepValues() -> PulledValues<BridgeCatalogApplyStep?> {
        PulledValues(FixedSubscription(value: step), unanswered: nil)
    }
}
