import Foundation

extension BridgeCatalogSays {
    /// What the catalog says of the artist in words, on one line:
    /// MusicBrainz's disambiguation, country and life span; Discogs says
    /// nothing in words.
    public var line: String? {
        switch self {
        case .musicBrainz(
            let disambiguation,
            _,
            let country,
            let begin,
            let end
        ):
            let years =
                if let begin, let end {
                    String(
                        localized: "\(begin) to \(end)",
                        table: "Person",
                        bundle: .baeKit
                    )
                }
                else {
                    begin ?? end
                }
            return [disambiguation, country, years].compactMap { $0 }
                .commaJoined
        case .discogs:
            return nil
        }
    }

    /// The address of the catalog's thumbnail of the artist: Discogs' only.
    public var thumbnail: String? {
        switch self {
        case .musicBrainz: nil
        case .discogs(let thumbnail): thumbnail
        }
    }
}
