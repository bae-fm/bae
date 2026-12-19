import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

@testable import AlbumTracks
@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacTrackCredits`, one shot for each row of its preview.
    public static let macTrackCreditsScenes: [ShotScene] = [
        trackCredits(
            "mac.component.track-credits.work-musicians-and-production",
            boardTrackCredits()
        ),
        trackCredits(
            "mac.component.track-credits.no-work",
            boardTrackCredits(work: false)
        ),
        trackCredits(
            "mac.component.track-credits.a-link-under-the-pointer",
            boardTrackCredits(),
            pointerOver: "Ada Lindqvist"
        ),
    ]

    /// The popover as its preview row draws it: its body 10 points from the
    /// row's top and flush with its right edge.
    private static func trackCredits(
        _ id: String,
        _ credits: BridgeTrackCredits,
        pointerOver: String? = nil
    ) -> ShotScene {
        let arrowFromTrailing: CGFloat = 40
        let answered = AlbumDetailAnswered()
        let reads = AlbumDetailsReads(trackCredits: {
            .fixed(answers: UnansweredCount()) { _ in
                Task { @MainActor in answered.answered = true }
                return credits
            }
        })
        let isReady: @MainActor () -> Bool = { answered.answered }
        return component(
            id,
            width: 842,
            height: 520,
            isReady: isReady
        ) {
            ZStack(alignment: .topTrailing) {
                Color.clear
                MacPopoverInPlace(
                    arrowSide: .top,
                    arrowOffset: MacTrackCredits.width
                        + 2 * MacTrackCredits.sidePadding - arrowFromTrailing
                ) {
                    MacTrackCredits(
                        reads: reads,
                        trackId: credits.trackId,
                        pointerOver: pointerOver,
                        onOpen: { _ in },
                        onOpenWork: { _ in },
                        onClose: {}
                    )
                }
                .padding(
                    .top,
                    10 - MacPopoverMetrics.arrowLength
                        - MacPopoverMetrics.shadowRoom
                )
                .padding(.trailing, -MacPopoverMetrics.shadowRoom)
            }
        }
    }
}
