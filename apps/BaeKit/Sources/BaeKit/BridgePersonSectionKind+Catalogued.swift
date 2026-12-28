import Foundation

extension BridgePersonSectionKind {
    /// The section as the reads of its list with the catalogs' items name it;
    /// nil for Members and Member of, which list the library's people alone.
    public var catalogued: BridgeCataloguedSection? {
        switch self {
        case .albums: .albums
        case .works: .works
        case .role(_, let role): .role(role: role)
        case .members, .memberOf: nil
        }
    }
}
