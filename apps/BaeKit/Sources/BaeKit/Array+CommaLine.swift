import Foundation

extension [String] {
    /// The parts on one line with the language's comma; empty when there are
    /// none.
    public var commaLine: String {
        commaLine(locale: .autoupdatingCurrent)
    }

    /// The parts on one line with the comma of `locale`'s language.
    public func commaLine(locale: Locale) -> String {
        enumerated()
            .reduce("") { line, part in
                part.offset == 0
                    ? part.element
                    : String(
                        localized: LocalizedStringResource(
                            "\(line), \(part.element)",
                            table: "Person",
                            locale: locale,
                            bundle: .atURL(Bundle.baeKit.bundleURL)
                        )
                    )
            }
    }

    /// The parts on one line, or `nil` when there are none, for a line that
    /// is left out then.
    public var commaJoined: String? {
        commaJoined(locale: .autoupdatingCurrent)
    }

    /// `commaJoined`, with the comma of `locale`'s language.
    public func commaJoined(locale: Locale) -> String? {
        isEmpty ? nil : commaLine(locale: locale)
    }
}
