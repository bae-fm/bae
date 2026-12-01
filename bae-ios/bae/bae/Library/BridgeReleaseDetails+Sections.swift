import BaeKit
import Foundation

extension BridgeReleaseDetails {
    /// The release's sections, then its credits and works, as core ordered
    /// them.
    var sections: [IosDetailsSection] {
        releaseSections.map(\.section) + creditSections.map(\.section)
    }
}

extension BridgeReleaseSection {
    var section: IosDetailsSection {
        switch self {
        case .release(let facts):
            IosDetailsSection(title: String(localized: "Release"), rows: facts.map(\.row))
        case .catalogs(let records):
            IosDetailsSection(
                title: String(localized: "Catalogs"),
                rows: records.map {
                    .link(
                        title: String(
                            localized: "Open on \(bridgeCatalogName(catalog: $0.catalog))"
                        ),
                        url: $0.url
                    )
                }
            )
        case .files(let files):
            IosDetailsSection(
                title: String(localized: "Files"),
                rows: files.map {
                    .entry(
                        lines: [
                            IosDetailsLine($0.name), IosDetailsLine($0.kind.text, secondary: true),
                        ],
                        trailing: $0.fileSize.fileSizeText,
                        indent: 0
                    )
                }
            )
        }
    }
}

extension BridgeReleaseFact {
    var row: IosDetailsRow {
        switch self {
        case .label(let line): .fact(label: String(localized: "Label"), value: line.text)
        case .catalogNumber(let line):
            .fact(label: String(localized: "Catalog number"), value: line.text)
        case .country(let line): .fact(label: String(localized: "Country"), value: line.text)
        case .released(let year):
            .fact(label: String(localized: "Released"), value: PressingText.year(year))
        case .medium(let line): .fact(label: String(localized: "Medium"), value: line.text)
        case .length(let duration):
            .fact(label: String(localized: "Length"), value: duration.text)
        case .audio(let audio): .fact(label: String(localized: "Audio"), value: audio.text)
        }
    }
}

extension BridgeFactLine {
    /// The terms, worded and joined with the line's separator.
    var text: String {
        terms.map(\.text).joined(separator: separator.text)
    }
}
