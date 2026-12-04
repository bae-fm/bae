import AppKit
import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    /// `MacTrackColumns`, one shot for each row of its preview: two tracks,
    /// one in each column, then the same under its side's heading, then a
    /// side of nine tracks split five over four and one of eight kept whole.
    static let macTrackColumnsScenes: [ShotScene] = [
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
            columns(release: sideOfTracks(count: 9, secondColumnStart: 5))
        },
        component(
            "mac.component.track-columns.eight-tracks",
            width: 580,
            height: 320
        ) {
            columns(release: sideOfTracks(count: 8, secondColumnStart: nil))
        },
    ]

    /// The two columns of `twoColumnRelease(side:)`.
    private static func columns(side: BridgeTrackSide) -> some View {
        columns(release: twoColumnRelease(side: side))
    }

    private static func columns(release: ReleaseDetail) -> some View {
        MacTrackColumns(
            release: release,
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

    /// The release `MacTrackColumns` lists: two tracks on `side`, one in
    /// each column.
    private static func twoColumnRelease(side: BridgeTrackSide) -> ReleaseDetail
    {
        var release = PreviewData.boardAlbumDetail().releases[0]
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
        release.tracks = tracks
        release.trackGroups = [
            BridgeTrackGroup(
                side: side,
                tracks: tracks,
                totalDuration: nil,
                showsTime: false,
                secondColumnStart: 1
            )
        ]
        return ReleaseDetail(bridge: release)
    }

    /// One flat side of `count` tracks, split into a second column from
    /// the track at `secondColumnStart`, or kept in one column.
    private static func sideOfTracks(
        count: Int,
        secondColumnStart: UInt32?
    ) -> ReleaseDetail {
        let titles = [
            "Harbor Lights", "The Long Way Home", "Second Floor",
            "Low Tide Hours", "Tin Roof", "Margins", "Weather Report Card",
            "Old Dog", "Night Ferry",
        ]
        var release = PreviewData.boardAlbumDetail().releases[0]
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
        release.tracks = tracks
        release.trackGroups = [
            BridgeTrackGroup(
                side: .flat,
                tracks: tracks,
                totalDuration: nil,
                showsTime: false,
                secondColumnStart: secondColumnStart
            )
        ]
        return ReleaseDetail(bridge: release)
    }
}
