import SwiftUI

@testable import BaeKit
@testable import IosComponents
@testable import IosLibrary
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosTrackCredits` as the system's sheet presents it over the dimmed
    /// screen: with a work, musicians and production; and with no work.
    static var iosTrackCreditsScenes: [ShotScene] {
        [
            component("ios.component.track-credits.work-musicians-and-production") {
                sheet(BoardDetails.trackCredits())
            },
            component("ios.component.track-credits.no-work") {
                sheet(BoardDetails.trackCredits(works: false))
            },
        ]
    }

    /// The sheet's height in its preview row.
    private static var trackCreditsHeight: CGFloat { 640 }

    private static func sheet(_ credits: BridgeTrackCredits) -> some View {
        ZStack(alignment: .bottom) {
            Theme.scrim
            IosTrackCredits(
                title: credits.title,
                position: "4",
                sections: credits.sections.map(\.section)
            )
            .frame(height: trackCreditsHeight)
            .background(
                Theme.background,
                in: .rect(
                    topLeadingRadius: ThemeRadius.panel,
                    topTrailingRadius: ThemeRadius.panel
                )
            )
        }
    }
}
