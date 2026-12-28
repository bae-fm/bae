import Foundation

extension BridgeFetchedSource {
    /// The source's name on a pictures section's heading.
    public var name: String {
        switch self {
        case .musicBrainz: BridgePersonSource.musicBrainz.name
        case .discogs: BridgePersonSource.discogs.name
        case .wikipedia: BridgePersonSource.wikipedia.name
        case .commons:
            String(
                localized: "Wikimedia Commons",
                table: "Person",
                bundle: .baeKit
            )
        }
    }
}
