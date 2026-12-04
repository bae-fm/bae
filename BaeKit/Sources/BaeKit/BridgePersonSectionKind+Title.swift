import Foundation

extension BridgePersonSectionKind {
    /// The words a person page's section heading and its Back button use.
    public var title: String {
        switch self {
        case .albums:
            String(localized: "Albums", table: "Person", bundle: .module)
        case .works:
            String(localized: "Works", table: "Person", bundle: .module)
        case .members:
            String(localized: "Members", table: "Person", bundle: .module)
        case .memberOf:
            String(localized: "Member of", table: "Person", bundle: .module)
        case .role(let heading, _): heading.text
        }
    }
}
