import SwiftUI

@testable import BaeKit
@testable import IosComponents
@testable import IosLibrary
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosReleaseDetails`, the block under the album page's last track, as
    /// wide as the screen: one that states only some of its sections, and one
    /// with no credits. The preview's row of a release with every kind of
    /// credit is taller than the screen, so the album boards
    /// (`ios.album.credits`) show it.
    static let iosReleaseDetailsScenes: [ShotScene] = [
        pictured("ios.component.release-details.sections-left-out") {
            details(releaseStatingLittle)
        },
        pictured("ios.component.release-details.no-credits") {
            details(BoardDetails.releaseDetails(credits: false))
        },
    ]

    /// A release that states only its medium, length and audio, one
    /// musician and one producer.
    private static var releaseStatingLittle: BridgeReleaseDetails {
        var release = BoardDetails.releaseDetails()
        release.releaseSections = release.releaseSections.compactMap { section in
            guard case .release(let facts) = section else { return nil }
            return .release(
                facts: facts.filter {
                    switch $0 {
                    case .released, .medium, .length, .audio: true
                    default: false
                    }
                }
            )
        }
        release.creditSections = [
            .musicians(credits: [BoardDetails.credit("Juno Vale", "Piano")]),
            .production(credits: [BoardDetails.credit("Ines Varga", "Producer")]),
        ]
        return release
    }

    private static func details(_ release: BridgeReleaseDetails) -> some View {
        IosReleaseDetails(
            lines: release.lines,
            sections: release.creditsPage,
            links: release.links
        )
    }
}
