import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import AlbumPage
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacTrackColumns`, one shot for each row of its preview: two tracks,
    /// one in each column, then the same under its side's heading, then a
    /// side of nine tracks split five over four and one of eight kept whole.
    public static let macTrackColumnsScenes: [ShotScene] = [
        component(
            "mac.component.track-columns.default",
            width: 580,
            height: 100
        ) {
            columns(side: .flat)
        },
        component(
            "mac.component.track-columns.side-heading",
            width: 580,
            height: 100
        ) {
            columns(side: .sided(sideLetter: "A"))
        },
        component(
            "mac.component.track-columns.nine-tracks",
            width: 580,
            height: 230
        ) {
            columns(groups: sideOfTracks(count: 9, secondColumnStart: 5))
        },
        component(
            "mac.component.track-columns.eight-tracks",
            width: 580,
            height: 320
        ) {
            columns(groups: sideOfTracks(count: 8, secondColumnStart: nil))
        },
    ]

    /// The two columns of `twoColumnGroups(side:)`.
    private static func columns(side: BridgeTrackSide) -> some View {
        columns(groups: twoColumnGroups(side: side))
    }

    private static func columns(groups: [TrackGroup]) -> some View {
        MacTrackColumns(
            groups: groups,
            isCompilation: false,
            currentTrackId: nil,
            isPlaying: false,
            onPlayFromTrack: { _ in },
            onTogglePlayPause: {},
            onAddNext: { _ in },
            onAddToQueue: { _ in },
            onExportTrack: { _ in },
            onRateTrack: { _, _ in },
            onSetTrackHearted: { _, _ in }
        )
        .frame(width: 580, alignment: .leading)
        .environment(UiStore())
        .environment(AlbumDetailsReads())
    }

    /// The tracks `MacTrackColumns` lists: two tracks on `side`, one in
    /// each column.
    private static func twoColumnGroups(side: BridgeTrackSide) -> [TrackGroup] {
        let tracks = [
            browseTrack(
                "t1",
                "Harbor Lights",
                position: "1",
                minutes: 4,
                seconds: 32
            ),
            browseTrack(
                "t6",
                "Low Tide Hours",
                position: "6",
                minutes: 5,
                seconds: 3
            ),
        ]
        return [
            TrackGroup(
                from: BridgeTrackGroup(
                    side: side,
                    tracks: tracks,
                    totalDuration: nil,
                    showsTime: false,
                    secondColumnStart: 1
                )
            )
        ]
    }

    /// One flat side of `count` tracks, split into a second column from
    /// the track at `secondColumnStart`, or kept in one column.
    private static func sideOfTracks(
        count: Int,
        secondColumnStart: UInt32?
    ) -> [TrackGroup] {
        let titles = [
            "Harbor Lights", "The Long Way Home", "Second Floor",
            "Low Tide Hours", "Tin Roof", "Margins", "Weather Report Card",
            "Old Dog", "Night Ferry",
        ]
        let tracks = (0..<count)
            .map { index in
                browseTrack(
                    "t\(index + 1)",
                    titles[index],
                    position: String(index + 1),
                    minutes: 4,
                    seconds: 32
                )
            }
        return [
            TrackGroup(
                from: BridgeTrackGroup(
                    side: .flat,
                    tracks: tracks,
                    totalDuration: nil,
                    showsTime: false,
                    secondColumnStart: secondColumnStart
                )
            )
        ]
    }
}
