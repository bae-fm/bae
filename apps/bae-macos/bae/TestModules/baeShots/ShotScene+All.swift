@testable import ShotsHarness

extension ShotScene {
    /// Every macOS scene, one for each board it is shot for. A scene is
    /// present only when it has a real staging; a missing scene is a
    /// deliberate omission, never a swallowed failure.
    static let all: [ShotScene] =
        welcomeScenes + componentScenes + syncSettingsScenes
        + librarySettingsScenes
        + syncSetupScenes
        + storageSettingsScenes + storageManagerScenes
        + storageManagerWindowScenes
        + saveAsSettingsScenes
        + alertScenes + activityPanelScenes + [
            importSettingsScene, importNoKeyScene, importDiscogsConnectedScene,
            importSettingsCheckingKeyScene, importSettingsKeyRejectedScene,
            importSettingsKeyUnvalidatedScene,
        ]
        + importListScenes
        + importPaneScenes + importLightboxScenes
        + adminChangeScenes + menuScenes + playlistScenes + historyScenes
        + personMenuScenes + personPageScenes + castingScenes
        + settingsPlaybackScenes + settingsAppearanceScenes
        + subsonicSettingsScenes + automationSettingsScenes
        + peopleScenes + peopleNameScenes + albumCoverScenes
        + albumLightboxScenes + playbackScenes
        + albumEditorScenes + pickedTracksScenes
        + albumRatingScenes + albumMoreDetailScenes + albumCreditsScenes
        + albumStorageScenes
        + searchScenes + trackMenuScenes
        + [
            groupedAlbumsScene, groupedScrolledAlbumsScene,
            inactiveLibraryScene,
            artistsReadingScene,
        ]
}
