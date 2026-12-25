import BaeKit
import BaeKitServices
import Foundation
import IosComponents

extension BridgeReleaseDetails {
    /// The release lines the album page shows under its last track: the
    /// edition line (each label followed by its catalog numbers, then the
    /// country), the copy line (the medium and its length) and the audio line,
    /// each left out when the release states none of its values.
    func lines(
        reportingTo bugReporter: any BridgeBugReporter
    ) -> [String] {
        [
            head.phoneEdition?.text(reportingTo: bugReporter),
            head.copy.map {
                FactList.joined([
                    $0.medium?.text(reportingTo: bugReporter),
                    $0.length?.text,
                ])
            },
            head.audio?.text,
        ]
        .compactMap { $0 }
    }

    /// The credits under the lines, each section with the rows it has, as
    /// core ordered them.
    var creditsPage: [IosReleaseCreditsSection] {
        creditSections.map(\.page)
    }

    /// One link for each catalog that describes the release.
    var links: [IosReleaseLink] {
        (head.catalogs ?? [])
            .map {
                IosReleaseLink(
                    name: bridgeCatalogName(catalog: $0.catalog),
                    site: bridgeCatalogSite(catalog: $0.catalog),
                    url: $0.url
                )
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
                            picture: $0.picture.map(ImageContent.libraryImage),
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
                        title: IosDetailsLine($0.title, link: .work(id: $0.pageWorkId)),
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
