import BaeKit
import Foundation

extension BridgeReleaseDetails {
    /// The release lines the album page shows under its last track: the
    /// edition line (each label followed by its catalog numbers, then the
    /// country), the copy line (the medium and its length) and the audio line,
    /// each left out when the release states none of its values.
    var lines: [String] {
        var label: String?
        var catalogNumber: String?
        var country: String?
        var medium: String?
        var length: String?
        var audio: String?
        for case .release(let facts) in releaseSections {
            for fact in facts {
                switch fact {
                case .label(let line): label = line.text
                case .catalogNumber(let line): catalogNumber = line.text
                case .country(let line): country = line.text
                case .medium(let line): medium = line.text
                case .length(let duration): length = duration.text
                case .audio(let summary): audio = summary.text
                case .released: break
                }
            }
        }
        let edition = [label, catalogNumber].compactMap { $0 }.joined(separator: " ")
        return [
            FactList.joined([edition, country].compactMap { $0 }.filter { !$0.isEmpty }),
            FactList.joined([medium, length].compactMap { $0 }),
            audio ?? "",
        ]
        .filter { !$0.isEmpty }
    }

    /// The credits under the lines, each section with the rows it has, as
    /// core ordered them.
    var creditsPage: [IosReleaseCreditsSection] {
        creditSections.map(\.page)
    }

    /// One link for each catalog that describes the release.
    var links: [IosReleaseLink] {
        releaseSections.flatMap { section -> [IosReleaseLink] in
            guard case .catalogs(let records) = section else { return [] }
            return records.map {
                IosReleaseLink(
                    name: bridgeCatalogName(catalog: $0.catalog),
                    site: $0.catalog.site,
                    url: $0.url
                )
            }
        }
    }
}

extension BridgeCatalog {
    /// The mark a link to the catalog draws: the catalog's own where the link
    /// marks have one, else the Website's globe.
    fileprivate var site: BridgeLinkSite {
        switch self {
        case .musicBrainz: .musicBrainz
        case .discogs: .discogs
        case .allMusic: .allMusic
        case .bandcamp: .bandcamp
        case .wikidata: .wikidata
        case .appleMusic, .deezer, .genius, .musikSammler, .rateYourMusic, .spotify: .website
        }
    }
}

extension BridgeCreditsSection {
    fileprivate var page: IosReleaseCreditsSection {
        switch self {
        case .musicians(let credits):
            IosReleaseCreditsSection(
                title: String(localized: "Musicians"),
                // One row for each person, since each has their own picture
                // and page.
                rows: credits.flatMap { credit in
                    credit.people.map {
                        .musician(
                            name: $0.line,
                            instrument: credit.role.text,
                            tracks: credit.tracks?.text
                        )
                    }
                }
            )
        case .works(let heading, let works):
            IosReleaseCreditsSection(
                title: heading == .work ? String(localized: "Work") : String(localized: "Works"),
                rows: works.map {
                    .work(
                        title: IosDetailsLine($0.title, link: .work(id: $0.workId)),
                        writers: $0.composers?.people ?? [],
                        tracks: $0.tracks?.text,
                        depth: Int($0.depth)
                    )
                }
            )
        case .production(let credits):
            IosReleaseCreditsSection(
                title: String(localized: "Production"),
                rows: credits.flatMap(\.roleRows)
            )
        case .other(let credits):
            IosReleaseCreditsSection(
                title: String(localized: "Other"),
                rows: credits.flatMap(\.roleRows)
            )
        }
    }
}

extension BridgeDetailsCredit {
    /// A row for each person who shares the role.
    fileprivate var roleRows: [IosReleaseCredit] {
        people.map { .role(role: role.text, name: $0.line, tracks: tracks?.text) }
    }
}
