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
    public static var macTrackColumnsScenes: [ShotScene] {
        [
            component(
                "mac.component.track-columns.default",
                width: 580,
                height: 100
            ) {
                columns(heading: nil)
            },
            component(
                "mac.component.track-columns.side-heading",
                width: 580,
                height: 100
            ) {
                columns(heading: .sided(sideLetter: "A"))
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
    }

    /// The two columns of `twoColumnGroups(heading:)`.
    private static func columns(heading: BridgeSideHeading?) -> some View {
        columns(groups: twoColumnGroups(heading: heading))
    }

    private static func columns(groups: [TrackGroup]) -> some View {
        MacTrackColumns(
            groups: groups,
            revealedPlace: nil,
            isCompilation: false,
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

    /// The tracks `MacTrackColumns` lists, one in each column, under `heading`.
    private static func twoColumnGroups(heading: BridgeSideHeading?)
        -> [TrackGroup]
    {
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
                    heading: heading,
                    tracks: tracks,
                    totalDuration: nil,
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
                    heading: nil,
                    tracks: tracks,
                    totalDuration: nil,
                    secondColumnStart: secondColumnStart
                )
            )
        ]
    }
}
