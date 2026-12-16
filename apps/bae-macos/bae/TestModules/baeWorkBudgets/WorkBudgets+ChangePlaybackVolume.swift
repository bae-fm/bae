import BaeKitViews

extension WorkBudgets {
    static let changePlaybackVolumeTurns = TurnException(
        interaction: .changePlaybackVolume,
        turns: 4,
        reason:
            "The tracking loop shows the live levels, then the volume read and the completed write update the slider."
    )

    static let changePlaybackVolumeExceptions = exceptions(
        of: .changePlaybackVolume,
        [
            (
                "The slider shows live drag levels and then switches back to the volume from core.",
                [
                    "VolumeSliderTrack": [.body: 4]
                ]
            )
        ]
    )
}
