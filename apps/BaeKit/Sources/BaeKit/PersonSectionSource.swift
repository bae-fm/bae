import Foundation

/// Which read lists the rows of a section of a person's page: the one of a
/// list the catalogs add to, or the one of the library's people alone.
public enum PersonSectionSource: Sendable, Equatable {
    case catalogued(BridgeCataloguedSection)
    case membership(BridgeMembershipSection)
}

extension BridgePersonSectionKind {
    /// The read that lists the section's rows.
    public var source: PersonSectionSource {
        switch self {
        case .albums: .catalogued(.albums)
        case .works: .catalogued(.works)
        case .role(_, let role): .catalogued(.role(role: role))
        case .members: .membership(.members)
        case .memberOf: .membership(.memberOf)
        }
    }
}
