import Foundation

extension BridgeFetchedSource {
    /// The source's name on a pictures section's heading.
    public var name: String {
        switch self {
        case .musicBrainz: "MusicBrainz"
        case .discogs: "Discogs"
        case .wikipedia: "Wikipedia"
        case .commons:
            String(
                localized: "Wikimedia Commons",
                table: "Person",
                bundle: .baeKit
            )
        }
    }
}
