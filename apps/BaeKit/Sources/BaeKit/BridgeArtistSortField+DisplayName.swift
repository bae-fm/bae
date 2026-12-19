import Foundation

extension BridgeArtistSortField {
    public var displayName: LocalizedStringResource {
        switch self {
        case .name: "Name"
        case .albumCount: "Albums"
        }
    }
}
