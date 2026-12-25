import AppKit
import BaeKit
import BaeKitServices
import SwiftUI

@testable import LibraryBrowse
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacWorkDetail`: a work with one release and one recording.
    public static var macWorkDetailScenes: [ShotScene] {
        [
            component(
                "mac.component.work-detail.default",
                page: true,
                width: 968,
                height: 260,
                images: coverStore()
            ) {
                let media = bridgeMediaTerms(media: PreviewData.media(.cd))
                MacWorkDetail(
                    detail: WorkPageValue(
                        work: BridgeWorkSummary(
                            workId: "work-suite",
                            title: "Low Tide Suite",
                            composerNames: nil,
                            representativeCover: nil
                        ),
                        parts: [],
                        releases: [
                            BridgeWorkReleaseSummary(
                                releaseId: "rel-blue-room",
                                albumId: "album-blue-room",
                                albumTitle: "Blue Room Sessions",
                                name: .described(year: nil, media: media),
                                media: media,
                                cover: cover("Blue Room Sessions")
                            )
                        ],
                        tracks: [
                            BridgeTrackRow(
                                track: BridgeListedTrack(
                                    trackId: "track-ebb",
                                    display: BridgeTrackDisplay(
                                        title: "Low Tide Suite: I. Ebb",
                                        artistLine: .named(
                                            "Northlight String Quartet"
                                        ),
                                        albumId: "album-blue-room",
                                        releaseId: "rel-blue-room",
                                        albumTitle: "Blue Room Sessions",
                                        coverImage: cover("Blue Room Sessions")
                                    ),
                                    durationClock: BridgeDurationClock.length(
                                        ms: 432_000
                                    ),
                                    durationMs: 432_000,
                                    rating: .stars(mine: nil)
                                ),
                                current: nil
                            )
                        ],
                        sections: BridgeWorkSections(
                            childWorkCount: 0,
                            releaseCount: 1,
                            trackCount: 1
                        )
                    ),
                    openWork: { _ in },
                    openAlbum: { _, _ in }
                )
                .frame(width: 968, alignment: .leading)
            }
        ]
    }
}
