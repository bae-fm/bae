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
        reportingTo bugReporter: BugReports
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
        (head.catalogs ?? []).map(\.link)
    }
}
