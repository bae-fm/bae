import BaeKit
import BaeKitServices
import SwiftUI

@testable import NowPlaying
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacVolumeSlider` at several levels, muted, and on a receiver that
    /// sets its own volume.
    public static let macVolumeSliderScenes: [ShotScene] = [
        volumeSlider("mac.component.volume-slider.resting", volume(0.7)),
        volumeSlider("mac.component.volume-slider.silent", volume(0)),
        volumeSlider("mac.component.volume-slider.low", volume(0.55)),
        volumeSlider(
            "mac.component.volume-slider.muted",
            volume(0.7, muted: true)
        ),
        volumeSlider("mac.component.volume-slider.full", volume(1)),
        volumeSlider(
            "mac.component.volume-slider.no-volume",
            .setOnReceiver("Living Room")
        ),
    ]

    private static func volumeSlider(
        _ id: String,
        _ controls: MacVolumeSlider.Controls
    ) -> ShotScene {
        component(id, width: 184, height: 60) {
            MacVolumeSlider(
                controls: controls,
                onDrag: { _ in },
                onDragCancelled: {},
                onChange: { _ in },
                onSetMuted: { _ in }
            )
        }
    }

    private static func volume(
        _ level: Float,
        muted: Bool = false
    ) -> MacVolumeSlider.Controls {
        .controls(
            PlaybackSettings(volume: level, isMuted: muted, repeatMode: .off)
        )
    }
}
