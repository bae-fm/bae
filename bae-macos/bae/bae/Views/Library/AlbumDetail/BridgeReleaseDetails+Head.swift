import BaeKit
import SwiftUI

extension BridgeReleaseDetails {
    /// The facts the release states, in the order core gave them.
    private var facts: [BridgeReleaseFact] {
        releaseSections.flatMap { section -> [BridgeReleaseFact] in
            if case .release(let facts) = section {
                facts
            }
            else {
                []
            }
        }
    }

    /// The year the sheet's head shows: the release's own, else the album's.
    var releasedYear: Int32? {
        facts.lazy
            .compactMap { fact -> Int32? in
                if case .released(let year) = fact {
                    year
                }
                else {
                    nil
                }
            }
            .first
    }

    /// One link for each catalog that describes the release.
    var catalogLinks: [MacSiteLink] {
        releaseSections.flatMap { section -> [MacSiteLink] in
            guard case .catalogs(let records) = section else { return [] }
            return records.map { record in
                MacSiteLink(
                    mark: SiteMarkKind(catalog: record.catalog),
                    name: bridgeCatalogName(catalog: record.catalog),
                    url: record.url
                )
            }
        }
    }

    /// The head's release lines, each left out when the release states none
    /// of its values: the edition (label and catalog number, then country),
    /// the copy (medium and length) and the audio.
    var headLines: [String] {
        func text(_ pick: (BridgeReleaseFact) -> String?) -> String? {
            facts.lazy.compactMap(pick).first
        }
        let label = text {
            if case .label(let line) = $0 {
                line.text
            }
            else {
                nil
            }
        }
        let number = text {
            if case .catalogNumber(let line) = $0 {
                line.text
            }
            else {
                nil
            }
        }
        let country = text {
            if case .country(let line) = $0 {
                line.text
            }
            else {
                nil
            }
        }
        let medium = text {
            if case .medium(let line) = $0 {
                line.text
            }
            else {
                nil
            }
        }
        let length = text {
            if case .length(let duration) = $0 {
                duration.text
            }
            else {
                nil
            }
        }
        let audio = text {
            if case .audio(let audio) = $0 {
                audio.text
            }
            else {
                nil
            }
        }
        return [
            FactList.joined([
                [label, number].compactMap { $0 }.joined(separator: " "),
                country,
            ]),
            FactList.joined([medium, length]),
            FactList.joined([audio]),
        ]
        .filter { !$0.isEmpty }
    }
}
