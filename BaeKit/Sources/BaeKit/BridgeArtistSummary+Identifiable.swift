import Foundation

extension BridgeArtistSummary: Identifiable {
    public var id: String { personId }
}

public typealias ArtistList = PaginatedList<BridgeArtistSummary>
