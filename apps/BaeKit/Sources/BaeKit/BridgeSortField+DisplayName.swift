import Foundation

extension BridgeSortField {
    public var displayName: LocalizedStringResource {
        switch self {
        case .title: "Title"
        case .artist: "Artist"
        case .year: "Year"
        case .dateAdded: "Date added"
        }
    }
}
