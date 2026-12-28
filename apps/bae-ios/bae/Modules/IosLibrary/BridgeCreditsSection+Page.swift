import BaeKit
import BaeKitServices
import Foundation
import IosComponents

extension BridgeCreditsSection {
    /// The section as the iPhone draws it under an album's tracks.
    var page: IosReleaseCreditsSection {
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
                        title: IosDetailsLine($0.title, link: $0.page.route),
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
