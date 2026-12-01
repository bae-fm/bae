import SwiftUI

@testable import BaeKit
@testable import baeViews

extension ShotScene {
    /// `IosReleaseDetails` with the sections it states left out. The preview's
    /// other rows, a release with every kind of credit and one with none, are
    /// taller than the screen, so the album boards (`ios.album.credits`) show
    /// them.
    static let iosReleaseDetailsScenes: [ShotScene] = [
        component("ios.component.release-details.sections-left-out") {
            details(releaseStatingLittle)
        }
    ]

    /// A release that states only its year, medium, length and audio, one
    /// musician and one producer.
    private static var releaseStatingLittle: BridgeReleaseDetails {
        var release = BoardDetails.releaseDetails()
        release.releaseSections = [
            .release(
                facts: [.released(year: 1992), .length(duration: .minutesOnly(minutes: 52))]
            )
        ]
        release.creditSections = [
            .musicians(credits: [BoardDetails.credit("Juno Vale", "Piano")]),
            .production(credits: [BoardDetails.credit("Ines Varga", "Producer")]),
        ]
        return release
    }

    private static func details(_ release: BridgeReleaseDetails) -> some View {
        IosReleaseDetails(
            title: release.title,
            artist: release.artistLine.text,
            sections: release.sections
        )
    }
}
