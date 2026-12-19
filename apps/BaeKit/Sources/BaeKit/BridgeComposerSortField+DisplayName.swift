import Foundation

extension BridgeComposerSortField {
    public var displayName: LocalizedStringResource {
        switch self {
        case .name: "Name"
        case .workCount: "Works"
        case .linkedReleaseCount: "Releases"
        }
    }
}
