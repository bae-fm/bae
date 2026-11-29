import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosAlbumAudio`: one release's audio line.
    static let iosAlbumAudioScenes: [ShotScene] = [
        component("ios.component.album-audio.default") {
            IosAlbumAudio(
                "FLAC · 44.1 kHz · 16-bit · Stereo",
                spoken: "FLAC, 44.1 kHz, 16-bit, Stereo"
            )
        }
    ]
}
