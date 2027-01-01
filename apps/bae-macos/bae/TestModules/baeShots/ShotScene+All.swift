@testable import ShotsHarness

extension ShotScene {
    /// Every macOS scene, one for each board it is shot for. A scene is
    /// present only when it has a real staging; a missing scene is a
    /// deliberate omission, never a swallowed failure.
    static let all: [ShotScene] =
        welcomeScenes + keptLibraryWelcomeScenes
        + componentScenes + syncSettingsScenes
        + keptLibrarySettingsScenes
        + librarySettingsScenes
        + syncSetupScenes
        + storageSettingsScenes + storageManagerScenes
        + storageManagerWindowScenes
        + storageManagerStateScenes + storageManagerTransferScenes
        + storageManagerMenuScenes + keptLibraryStorageScenes
        + saveAsSettingsScenes
        + alertScenes + activityPanelScenes + [
            importSettingsScene, importSettingsKeptHereScene,
            importNoKeyScene, importDiscogsConnectedScene,
            importSettingsCheckingKeyScene, importSettingsKeyRejectedScene,
            importSettingsKeyUnvalidatedScene,
            importSettingsKeyUnreadableScene, importSettingsBaeiumScene,
        ]
        + importListScenes + importListMenuScenes
        + importPaneScenes + importLightboxScenes
        + adminChangeScenes + menuScenes + playlistScenes + historyScenes
        + personMenuScenes + personPageScenes + personLightboxScenes
        + personStateScenes
        + lackedAlbumScenes
        + lackedWorkScenes
        + castingScenes
        + settingsPlaybackScenes + settingsAppearanceScenes
        + subsonicSettingsScenes + automationSettingsScenes
        + peopleScenes + peopleNameScenes + keptLibraryPeopleScenes
        + albumLightboxScenes + playbackScenes
        + albumEditorScenes + pickedTracksScenes
        + albumRatingScenes + albumMoreDetailScenes + albumCreditsScenes
        + albumStorageScenes
        + searchScenes + trackMenuScenes + libraryViewScenes
}
