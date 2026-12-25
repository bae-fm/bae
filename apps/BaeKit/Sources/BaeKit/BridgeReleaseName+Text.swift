import Foundation

extension BridgeReleaseName {
    /// What a list of an album's releases calls this one, in the current
    /// locale.
    public func text(reportingTo bugReporter: any BridgeBugReporter) -> String {
        switch self {
        case .named(let name):
            name
        case .described(let year, let media):
            Self.described(
                year: year.map { PressingText.year($0) },
                media: PressingText.line(media, reportingTo: bugReporter)
            )
        case .numbered(let number):
            String.localizedStringWithFormat(
                localizedCoreString("core.release.numbered"),
                Int(number)
            )
        }
    }

    /// The year and the media, in the order the locale writes them; either
    /// alone when the other is missing.
    private static func described(year: String?, media: String) -> String {
        switch (year, media.isEmpty) {
        case (let year?, false): String(localized: "\(year) \(media)")
        case (let year?, true): year
        case (nil, _): media
        }
    }
}
