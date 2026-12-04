import Foundation

extension BridgeLookupCatalog {
    /// The catalog's brand name, which no language translates.
    public var name: String {
        switch self {
        case .musicBrainz: "MusicBrainz"
        case .discogs: "Discogs"
        }
    }
}
