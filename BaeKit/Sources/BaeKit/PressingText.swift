import Foundation

/// What a pressing is, worded for the current locale. Core decides which
/// parts a line has and in what order, and a record carries them as terms;
/// this words each part and joins them, so a MusicBrainz row and a Discogs
/// row read the same shape: "Japan · 2×CD" over "Promo · Reissue".
public enum PressingText {
    /// The parts, worded and joined with the catalog's list separator.
    public static func line(_ terms: [BridgeFactTerm]) -> String {
        FactList.joined(terms.map(\.text))
    }

    /// A year in the current locale's digits, without a thousands separator
    /// ("1973", never "1,973").
    public static func year(
        _ year: some BinaryInteger,
        locale: Locale = .autoupdatingCurrent
    ) -> String {
        Int(year).formatted(.number.grouping(.never).locale(locale))
    }

    /// A country's name in the current locale, from its ISO 3166-1 code.
    public static func countryName(_ code: String) -> String {
        Locale.current.localizedString(forRegionCode: code) ?? code
    }

    /// The copy line: what the person has. The media and details, then the
    /// play time in the words core chose for it, as in "2×LP · Remastered ·
    /// 52 min".
    public static func copyLine(
        media: [BridgeFactTerm],
        details: [BridgeFactTerm],
        length: BridgeDurationUnits?
    ) -> String {
        FactList.joined([line(media), line(details), length?.text])
    }
}
