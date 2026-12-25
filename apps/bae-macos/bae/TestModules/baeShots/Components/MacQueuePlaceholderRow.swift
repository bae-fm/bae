import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import AlbumTracks
@testable import PlaybackPanes
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacQueuePlaceholderRow`, the skeleton of an entry that is loading.
    public static var macQueuePlaceholderRowScenes: [ShotScene] {
        [
            component(
                "mac.component.queue-placeholder-row.not-loaded",
                height: 80
            ) {
                MacQueuePlaceholderRow()
                    .frame(width: 380, alignment: .leading)
            },
            component(
                "mac.component.queue-placeholder-row.beside-a-loaded-row",
                width: 842,
                height: 120,
                images: coverStore()
            ) {
                VStack(alignment: .leading, spacing: 0) {
                    MacTrackRow(
                        listed: BridgeListedTrack(
                            trackId: "track-margins",
                            display: BridgeTrackDisplay(
                                title: "Margins",
                                artistLine: .named("Mara Quill"),
                                albumId: "album-northbound",
                                releaseId: "release-northbound",
                                albumTitle: "Northbound",
                                coverImage: cover("Northbound")
                            ),
                            durationClock: BridgeDurationClock.length(
                                ms: 295_000
                            ),
                            durationMs: 295_000,
                            rating: .stars(mine: nil)
                        ),
                        lead: .none,
                        current: nil,
                        hover: false,
                        who: nil,
                        lift: .resting,
                        bleed: false,
                        onRemove: nil
                    )
                    .frame(height: MacTrackRow.listedHeight)
                    MacQueuePlaceholderRow()
                }
                .frame(width: 842, alignment: .leading)
            },
        ]
    }
}
