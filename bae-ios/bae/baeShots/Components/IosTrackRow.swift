import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosTrackRow`: two in a run, the hairline between them; the current
    /// track playing and paused; and with its artist.
    static let iosTrackRowScenes: [ShotScene] = [
        component("ios.component.track-row.default") {
            VStack(spacing: 0) {
                row(first: true)
                row(first: false)
            }
        },
        component("ios.component.track-row.playing") {
            row(current: true, playing: true)
        },
        component("ios.component.track-row.paused") {
            row(current: true)
        },
        component("ios.component.track-row.artist") {
            row(artist: "Mara Quill")
        },
    ]

    private static func row(
        artist: String? = nil,
        current: Bool = false,
        playing: Bool = false,
        first: Bool = true
    ) -> IosTrackRow {
        IosTrackRow(
            position: "4",
            title: "Low Tide Hours",
            artist: artist,
            work: nil,
            duration: "5:03",
            current: current,
            playing: playing,
            first: first,
            actions: IosTrackRowActions(play: {}, playNext: {}, addToQueue: {})
        )
    }
}
