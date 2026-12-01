import SwiftUI

@testable import BaeKit
@testable import baeViews

extension ShotScene {
    /// `IosReleaseDetails` with the sections it states left out. The preview's
    /// other rows, a release with every kind of credit and one with none, are
    /// taller than the screen, so the album boards (`ios.album.credits`) show
    /// them.
    static let iosReleaseDetailsScenes: [ShotScene] = [
        // The board draws the page as the screen under the back bar, over
        // the bar playing the boards' track.
        ShotScene(id: "ios.component.release-details.sections-left-out", frame: .component) {
            let images = BoardArtwork.store()
            return try ShotStage(
                asScreen: IosDetailScreen(back: Text("Low Tide Hours")) {
                } content: {
                    details(releaseStatingLittle)
                } nowPlaying: {
                    nowPlayingBar(.boardTrack())
                }
                .environment(images),
                isReady: { images.unansweredImages == 0 }
            )
        }
    ]

    /// A release that states only its year, medium, length and audio, one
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
            title: release.title,
            artist: release.artistLine.text,
            sections: release.sections
        )
    }
}
