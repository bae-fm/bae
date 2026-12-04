import Foundation

extension BridgeComposerSummary: Identifiable {
    public var id: String { personId }
}

public typealias ComposerList = PaginatedList<BridgeComposerSummary>
