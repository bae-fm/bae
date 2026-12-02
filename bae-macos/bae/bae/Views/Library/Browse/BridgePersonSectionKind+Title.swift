import BaeKit
import Foundation

extension BridgePersonSectionKind {
    /// The words a person page's section heading and its Back button use.
    var title: String {
        switch self {
        case .albums: String(localized: "Albums")
        case .works: String(localized: "Works")
        case .members: String(localized: "Members")
        case .memberOf: String(localized: "Member of")
        case .role(let heading, _): heading.text
        }
    }

    /// Whether the section lists people as rows, not albums as tiles.
    var isMembers: Bool {
        switch self {
        case .members, .memberOf: true
        default: false
        }
    }

    /// Whether the section lists works as rows, not albums as tiles.
    var isWorks: Bool {
        if case .works = self {
            true
        }
        else {
            false
        }
    }
}
