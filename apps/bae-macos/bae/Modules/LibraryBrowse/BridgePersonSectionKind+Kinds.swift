import BaeKit
import Foundation

extension BridgePersonSectionKind {
    /// The albums of others on which the person has one role.
    var isRole: Bool {
        if case .role = self {
            true
        }
        else {
            false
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
