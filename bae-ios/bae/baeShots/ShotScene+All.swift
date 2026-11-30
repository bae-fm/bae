extension ShotScene {
    /// Every iOS scene, one for each board it is shot for.
    static let all: [ShotScene] =
        componentScenes + libraryScenes + libraryPageScenes + settingsScenes + welcomeScenes
        + albumScenes + playlistsScenes + searchScenes + syncScenes + playbackScenes
        + historyScenes + peopleScenes
}
