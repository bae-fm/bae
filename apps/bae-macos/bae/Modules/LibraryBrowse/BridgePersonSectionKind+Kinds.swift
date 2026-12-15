import BaeKit
import Foundation

extension BridgePersonSectionKind {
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
