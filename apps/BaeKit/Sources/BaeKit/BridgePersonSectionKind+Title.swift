import Foundation

extension BridgePersonSectionKind {
    /// The words a person page's section heading and its Back button use.
    public var title: String {
        switch self {
        case .albums:
            String(localized: "Albums", table: "Person", bundle: .baeKit)
        case .works:
            String(localized: "Works", table: "Person", bundle: .baeKit)
        case .members:
            String(localized: "Members", table: "Person", bundle: .baeKit)
        case .memberOf:
            String(localized: "Member of", table: "Person", bundle: .baeKit)
        case .role(let heading, _): heading.text
        }
    }
}
