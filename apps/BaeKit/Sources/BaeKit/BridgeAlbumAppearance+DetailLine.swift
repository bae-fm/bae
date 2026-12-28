import Foundation

// The line under an album's title where a person's page lists it: the year,
// after the artists when core gives an artist line; nil where it has neither.

extension BridgeAlbumAppearance {
    /// The line of an album the library holds.
    public func detailLine(locale: Locale = .autoupdatingCurrent) -> String? {
        albumDetailLine(
            artists: displayArtistLine?.text,
            year: album.year,
            locale: locale
        )
    }
}

extension BridgeLackedItem {
    /// The line of an album the library lacks, whose artists are its credit.
    public func detailLine(locale: Locale = .autoupdatingCurrent) -> String? {
        albumDetailLine(artists: credit, year: year, locale: locale)
    }
}

private func albumDetailLine(
    artists: String?,
    year: (some BinaryInteger)?,
    locale: Locale
) -> String? {
    [artists, year.map { PressingText.year($0, locale: locale) }]
        .compactMap { $0 }
        .commaJoined(locale: locale)
}
