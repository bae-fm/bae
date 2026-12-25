import BaeKit
import Foundation

public struct SearchResults: Equatable, Sendable {
    public let query: String
    public let albums: [AlbumSearchResult]
    public let artists: [BridgeArtistSummary]
    public let tracks: [BridgeTrackRow]
    public let composers: [BridgeComposerSummary]
    public let works: [BridgeWorkSummary]
    /// Whether the search found anything of any kind.
    public let found: Bool
    /// How many rows each section lists; a section with none shows nothing.
    public let sectionCounts: BridgeSearchSectionCounts

    public init(bridge: BridgeSearchResults, query: String) {
        self.query = query
        albums = bridge.albums.map(AlbumSearchResult.init(bridge:))
        artists = bridge.artists
        tracks = bridge.tracks
        composers = bridge.composers
        works = bridge.works
        found = bridge.found
        sectionCounts = bridge.sectionCounts
    }
}

public struct AlbumSearchResult: Equatable, Identifiable, Sendable {
    public let id: String
    public let title: String
    public let year: Int32?
    public let artistLine: BridgeCreditLine
    public let cover: BridgeImageRef?

    public init(bridge: BridgeAlbumSearchResult) {
        id = bridge.id
        title = bridge.title
        year = bridge.year
        artistLine = bridge.artistLine
        cover = bridge.cover
    }
}

extension BridgeListedTrack: Identifiable {
    public var id: String { trackId }

    public var durationLabel: String { DurationClock.label(durationClock) }

    // periphery:ignore - iOS reads it, which the Mac's scan does not see.
    /// The words under the track's title in every list but the album page.
    public var creditAndAlbumLine: String? { display.creditAndAlbumLine }
}

extension BridgeTrackDisplay {
    // periphery:ignore - iOS reads it, which the Mac's scan does not see.
    /// The track's credit line and its album, joined by the list separator;
    /// nil when it has neither.
    public var creditAndAlbumLine: String? {
        let words = [artistLine?.text, albumTitle]
            .compactMap { $0 }
            .filter { !$0.isEmpty }
        guard !words.isEmpty else { return nil }
        return words.joined(
            separator: localizedCoreString("core.label.list_separator")
        )
    }
}

extension BridgeTrackRow: Identifiable {
    public var id: String { track.trackId }
}

extension BridgeWorkSummary: Identifiable {
    public var id: String { workId }
}
