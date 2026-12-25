import Foundation

extension BridgeCatalogSays {
    /// What the catalog says of the artist in words, on one line:
    /// MusicBrainz's disambiguation, country and life span; Discogs says
    /// nothing in words.
    public var line: String? {
        line(locale: .autoupdatingCurrent)
    }

    /// `line`, joined with the words of `locale`'s language.
    public func line(locale: Locale) -> String? {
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
                        localized: LocalizedStringResource(
                            "\(begin) to \(end)",
                            table: "Person",
                            locale: locale,
                            bundle: .atURL(Bundle.baeKit.bundleURL)
                        )
                    )
                }
                else {
                    begin ?? end
                }
            let facts = [disambiguation, country, years].compactMap { $0 }
            return facts.isEmpty ? nil : facts.commaLine(locale: locale)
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
